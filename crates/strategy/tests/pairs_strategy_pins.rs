//! R-932: `pairs-ggr-v1` marks a symbol without a close on `d0`
//! `insufficient_history`, skips a trading session on which a leg has no
//! close, signals 0 for `pairs_count = 0`, makes no session check of its own
//! and judges coverage by the calendar month of the first formation session
//! (D-219, D-220, D-222; card research-statarb-2).

use chrono::{Datelike, Duration, NaiveDate, Weekday};
use pt_calendar::calendar::TradingCalendar;
use pt_core::types::Symbol;
use pt_core::view::MemoryView;
use pt_strategy::estimate::VolParams;
use pt_strategy::pairs::PairsGgr;
use pt_strategy::registry::{ToolContext, ToolParams};
use pt_strategy::strategy::Strategy;
use std::collections::BTreeSet;
use std::sync::Arc;

/// The tolerance of signal comparisons (R-814 fixture, architecture section 10).
const TOL: f64 = 1e-9;

fn assert_close(actual: Option<&f64>, expected: f64, name: &str) {
    let value = *actual.unwrap_or_else(|| panic!("{name}: no signal"));
    assert!(
        (value - expected).abs() <= TOL,
        "{name}: {value} is not within {TOL} of {expected}"
    );
}

fn d(y: i32, m: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, day).expect("valid date")
}

fn sym(s: &str) -> Symbol {
    Symbol::new(s).expect("valid symbol")
}

/// Weekdays from `start` to 2024-03-28, without 2024-01-01.
fn sessions(start: NaiveDate) -> Vec<NaiveDate> {
    let end = d(2024, 3, 28);
    let mut out = Vec::new();
    let mut day = start;
    while day <= end {
        let weekend = matches!(day.weekday(), Weekday::Sat | Weekday::Sun);
        if !weekend && day != d(2024, 1, 1) {
            out.push(day);
        }
        day += Duration::days(1);
    }
    out
}

fn ctx(start: NaiveDate, pairs_count: usize) -> ToolContext {
    let etfs: BTreeSet<Symbol> = ["A", "B", "C", "D"].iter().map(|s| sym(s)).collect();
    ToolContext {
        calendar: Arc::new(TradingCalendar::new(sessions(start)).expect("ascending")),
        risk_free: sym("BIL"),
        tsmom_lookbacks: vec![12],
        etfs,
        stocks: BTreeSet::new(),
        financial: BTreeSet::new(),
        vol: VolParams {
            com_days: 60.0,
            annualization: 252.0,
            min_obs: 20,
            max_obs: 252,
        },
        params: ToolParams {
            pairs_count,
            pairs_entry_sigmas: 2.0,
            ..ToolParams::default()
        },
    }
}

/// The R-814 fixture from `start` (k = 0 there). `d_missing` adds D with A's
/// closes except on that date; `b_gap` removes B's close on that date.
fn view(start: NaiveDate, d_missing: Option<NaiveDate>, b_gap: Option<NaiveDate>) -> MemoryView {
    let mut v = MemoryView::new();
    for (k, day) in sessions(start).into_iter().enumerate() {
        let formation = day < d(2024, 1, 2);
        let sign = if k % 2 == 0 { 1.0 } else { -1.0 };
        let b = if formation {
            100.0 * (1.0 + 0.001 * sign)
        } else {
            100.0
        };
        let a = if formation || day == d(2024, 1, 2) || (b_gap == Some(day)) {
            100.0
        } else {
            105.0
        };
        v.push_adj_close(&sym("A"), day, a);
        if b_gap != Some(day) {
            v.push_adj_close(&sym("B"), day, b);
        }
        v.push_adj_close(
            &sym("C"),
            day,
            100.0 + 0.2 * f64::from(u32::try_from(k).expect("small")),
        );
        if let Some(missing) = d_missing {
            if day != missing {
                v.push_adj_close(&sym("D"), day, a);
            }
        }
    }
    v
}

fn universe() -> Vec<Symbol> {
    vec![sym("A"), sym("B"), sym("C")]
}

fn assert_open_pair(signals: &std::collections::BTreeMap<Symbol, f64>) {
    assert_close(signals.get(&sym("A")), -1.0, "A");
    assert_close(signals.get(&sym("B")), 1.0, "B");
    assert_close(signals.get(&sym("C")), 0.0, "C");
}

#[test]
fn symbol_without_a_close_on_d0_is_insufficient_history() {
    // R-932 (1): D misses 2024-01-02, d0 of the half-year.
    let end = d(2024, 3, 28);
    let start = d(2023, 1, 3);
    let mut u = universe();
    u.push(sym("D"));
    let s = PairsGgr::new(&ctx(start, 1));
    let set = s
        .signals(&u, end, &view(start, Some(d(2024, 1, 2)), None))
        .expect("signals");
    assert_eq!(
        set.ineligible.get(&sym("D")).map(String::as_str),
        Some("insufficient_history")
    );
    assert_eq!(set.ineligible.len(), 1);
    assert!(!set.signals.contains_key(&sym("D")));
    assert_open_pair(&set.signals);
}

#[test]
fn session_on_which_a_leg_has_no_close_is_skipped() {
    // R-932 (2): A at 100 on 2024-03-28 but B has no close there; the pair
    // stays open over the skipped session.
    let end = d(2024, 3, 28);
    let start = d(2023, 1, 3);
    let s = PairsGgr::new(&ctx(start, 1));
    let set = s
        .signals(&universe(), end, &view(start, None, Some(end)))
        .expect("signals");
    assert_open_pair(&set.signals);
    assert!(set.ineligible.is_empty());
}

#[test]
fn pairs_count_zero_signals_zero_for_every_etf() {
    // R-932 (3)
    let end = d(2024, 3, 28);
    let start = d(2023, 1, 3);
    let s = PairsGgr::new(&ctx(start, 0));
    let set = s
        .signals(&universe(), end, &view(start, None, None))
        .expect("signals");
    assert_close(set.signals.get(&sym("A")), 0.0, "A");
    assert_close(set.signals.get(&sym("B")), 0.0, "B");
    assert_close(set.signals.get(&sym("C")), 0.0, "C");
    assert_eq!(set.signals.len(), 3);
    assert!(set.ineligible.is_empty());
}

#[test]
fn asof_that_is_not_a_session_is_signalled_without_error() {
    // R-932 (4), D-222: 2024-03-30 is a Saturday the calendar does not hold.
    let asof = d(2024, 3, 30);
    let start = d(2023, 1, 3);
    let s = PairsGgr::new(&ctx(start, 1));
    let set = s
        .signals(&universe(), asof, &view(start, None, None))
        .expect("Ok, no session check");
    assert_eq!(set.asof, asof);
    assert_open_pair(&set.signals);
}

#[test]
fn first_formation_session_in_the_first_month_of_the_window_is_covered() {
    // R-932 (5), D-219: first session 2023-01-31, window starts in January 2023.
    let end = d(2024, 3, 28);
    let start = d(2023, 1, 31);
    let s = PairsGgr::new(&ctx(start, 1));
    let set = s
        .signals(&universe(), end, &view(start, None, None))
        .expect("signals");
    assert_open_pair(&set.signals);
}

#[test]
fn first_formation_session_after_the_first_month_of_the_window_is_not_covered() {
    // R-932 (6), D-219: first session 2023-02-01, one month late.
    let end = d(2024, 3, 28);
    let start = d(2023, 2, 1);
    let s = PairsGgr::new(&ctx(start, 1));
    let set = s
        .signals(&universe(), end, &view(start, None, None))
        .expect("signals");
    assert!(set.signals.is_empty());
    for name in ["A", "B", "C"] {
        assert_eq!(
            set.ineligible.get(&sym(name)).map(String::as_str),
            Some("insufficient_history"),
            "{name}"
        );
    }
    assert_eq!(set.ineligible.len(), 3);
}
