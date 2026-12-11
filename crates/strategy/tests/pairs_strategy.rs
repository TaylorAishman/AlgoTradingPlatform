//! R-814: `pairs-ggr-v1` forms pairs on the 12 months before the half-year of
//! the signal date and signals the open pairs at that date (S169-F02,
//! S169-C065, S169-C066, S169-C067, S169-C068, S169-R084, D-147, D-210).

use chrono::{Datelike, Duration, NaiveDate, Weekday};
use pt_calendar::calendar::TradingCalendar;
use pt_core::types::Symbol;
use pt_core::view::MemoryView;
use pt_strategy::estimate::VolParams;
use pt_strategy::pairs::{PairsGgr, ID};
use pt_strategy::registry::{ToolContext, ToolParams};
use pt_strategy::strategy::Strategy;
use std::collections::BTreeSet;
use std::sync::Arc;

/// The tolerance of signal comparisons (architecture section 10, tools).
const TOL: f64 = 1e-9;

/// Asserts that `actual` holds a value within `TOL` of `expected`.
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

/// Weekdays from 2023-01-03 to `end`, without 2024-01-01 (a holiday), so the
/// first session of 2024 is 2024-01-02.
fn sessions(end: NaiveDate) -> Vec<NaiveDate> {
    let mut out = Vec::new();
    let mut day = d(2023, 1, 3);
    while day <= end {
        let weekend = matches!(day.weekday(), Weekday::Sat | Weekday::Sun);
        if !weekend && day != d(2024, 1, 1) {
            out.push(day);
        }
        day += Duration::days(1);
    }
    out
}

fn ctx(end: NaiveDate) -> ToolContext {
    let etfs: BTreeSet<Symbol> = ["A", "B", "C", "D"].iter().map(|s| sym(s)).collect();
    ToolContext {
        calendar: Arc::new(TradingCalendar::new(sessions(end)).expect("ascending")),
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
            pairs_count: 1,
            pairs_entry_sigmas: 2.0,
            ..ToolParams::default()
        },
    }
}

/// A and B equal through the formation window except B alternating +0.1% and
/// -0.1% (starting at +0.1%); C trends away. In 2024: B flat at 100, C keeps
/// trending, A at 105 from 2024-01-03 and, when `returns`, back at 100 on
/// 2024-03-28. `with_d` adds D, equal to A, missing one formation close.
fn view(returns: bool, with_d: bool, end: NaiveDate) -> MemoryView {
    let mut v = MemoryView::new();
    for (k, day) in sessions(end).into_iter().enumerate() {
        let formation = day < d(2024, 1, 2);
        let sign = if k % 2 == 0 { 1.0 } else { -1.0 };
        let b = if formation {
            100.0 * (1.0 + 0.001 * sign)
        } else {
            100.0
        };
        let a = if formation || day == d(2024, 1, 2) || (returns && day == d(2024, 3, 28)) {
            100.0
        } else {
            105.0
        };
        v.push_adj_close(&sym("A"), day, a);
        v.push_adj_close(&sym("B"), day, b);
        v.push_adj_close(&sym("C"), day, 100.0 + 0.2 * k as f64);
        if with_d && day != d(2023, 6, 15) {
            v.push_adj_close(&sym("D"), day, a);
        }
    }
    v
}

fn universe(with_d: bool) -> Vec<Symbol> {
    let mut u = vec![sym("A"), sym("B"), sym("C")];
    if with_d {
        u.push(sym("D"));
    }
    u
}

#[test]
fn id_constant_and_canonical_parameters() {
    // R-814, D-210
    assert_eq!(ID, "pairs-ggr-v1");
    let s = PairsGgr::new(&ctx(d(2024, 3, 28)));
    assert_eq!(s.id(), "pairs-ggr-v1");
    assert_eq!(s.params_canonical(), "pairs=1;entry_sigmas=2");
}

#[test]
fn open_pair_signals_short_the_rich_leg_and_long_the_cheap_one() {
    // R-814, S169-C068: A is 5% above B at the signal date.
    let end = d(2024, 3, 28);
    let s = PairsGgr::new(&ctx(end));
    let set = s
        .signals(&universe(false), end, &view(false, false, end))
        .expect("signals");
    assert_eq!(set.asof, end);
    assert_close(set.signals.get(&sym("A")), -1.0, "A");
    assert_close(set.signals.get(&sym("B")), 1.0, "B");
    assert_close(set.signals.get(&sym("C")), 0.0, "C");
    assert!(set.ineligible.is_empty());
}

#[test]
fn pair_closed_by_return_to_the_same_level_signals_zero() {
    // R-814, S169-C067
    let end = d(2024, 3, 28);
    let s = PairsGgr::new(&ctx(end));
    let set = s
        .signals(&universe(false), end, &view(true, false, end))
        .expect("signals");
    assert_close(set.signals.get(&sym("A")), 0.0, "A");
    assert_close(set.signals.get(&sym("B")), 0.0, "B");
    assert_close(set.signals.get(&sym("C")), 0.0, "C");
    assert!(set.ineligible.is_empty());
}

#[test]
fn formation_window_not_covered_makes_every_etf_insufficient_history() {
    // R-814
    let asof = d(2023, 6, 30);
    let s = PairsGgr::new(&ctx(d(2024, 3, 28)));
    let set = s
        .signals(&universe(false), asof, &view(false, false, d(2024, 3, 28)))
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

#[test]
fn symbol_without_a_formation_close_is_left_out_of_the_selection() {
    // R-814: D equals A (SSD 0 with A) but misses 2023-06-15, so the pair is A, B.
    let end = d(2024, 3, 28);
    let s = PairsGgr::new(&ctx(end));
    let set = s
        .signals(&universe(true), end, &view(false, true, end))
        .expect("signals");
    assert_close(set.signals.get(&sym("A")), -1.0, "A");
    assert_close(set.signals.get(&sym("B")), 1.0, "B");
    assert_close(set.signals.get(&sym("C")), 0.0, "C");
    assert!(!set.signals.contains_key(&sym("D")));
    assert_eq!(
        set.ineligible.get(&sym("D")).map(String::as_str),
        Some("insufficient_history")
    );
}

#[test]
fn calendar_starting_inside_the_formation_window_makes_every_etf_insufficient_history() {
    // R-814, D-219: at 2023-12-29 the window starts on 2022-07-01, but the
    // first formation session is 2023-01-03.
    let asof = d(2023, 12, 29);
    let s = PairsGgr::new(&ctx(d(2024, 3, 28)));
    let set = s
        .signals(&universe(false), asof, &view(false, false, d(2024, 3, 28)))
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

#[test]
fn bars_after_asof_change_no_signal() {
    // R-814
    let end = d(2024, 3, 28);
    let later = d(2024, 4, 30);
    let s = PairsGgr::new(&ctx(later));
    let base = view(false, false, end);
    let mut extended = view(false, false, end);
    for (k, day) in sessions(later).into_iter().enumerate() {
        if day > end {
            extended.push_adj_close(&sym("A"), day, 40.0 + k as f64);
            extended.push_adj_close(&sym("B"), day, 400.0 - k as f64);
            extended.push_adj_close(&sym("C"), day, 7.0);
        }
    }
    let without = s.signals(&universe(false), end, &base).expect("signals");
    let with = s
        .signals(&universe(false), end, &extended)
        .expect("signals");
    assert_eq!(without.asof, with.asof);
    assert_eq!(
        without.signals.keys().collect::<Vec<_>>(),
        with.signals.keys().collect::<Vec<_>>()
    );
    for (symbol, value) in &without.signals {
        assert_close(with.signals.get(symbol), *value, symbol.as_str());
    }
    assert_eq!(without.ineligible, with.ineligible);
    assert_close(with.signals.get(&sym("A")), -1.0, "A");
    assert_close(with.signals.get(&sym("B")), 1.0, "B");
}

#[test]
fn bars_after_asof_that_would_close_the_pair_change_no_signal() {
    // R-814: after 2024-03-28 A falls back to B's level (spread 0, below
    // mu), which would close the A-B pair if those closes were read.
    let end = d(2024, 3, 28);
    let later = d(2024, 4, 30);
    let s = PairsGgr::new(&ctx(later));
    let base = view(false, false, end);
    let mut extended = view(false, false, end);
    for (k, day) in sessions(later).into_iter().enumerate() {
        if day > end {
            extended.push_adj_close(&sym("A"), day, 100.0);
            extended.push_adj_close(&sym("B"), day, 100.0);
            extended.push_adj_close(&sym("C"), day, 100.0 + 0.2 * k as f64);
        }
    }
    let without = s.signals(&universe(false), end, &base).expect("signals");
    let with = s
        .signals(&universe(false), end, &extended)
        .expect("signals");
    assert_eq!(without.asof, with.asof);
    assert_eq!(
        without.signals.keys().collect::<Vec<_>>(),
        with.signals.keys().collect::<Vec<_>>()
    );
    for (symbol, value) in &without.signals {
        assert_close(with.signals.get(symbol), *value, symbol.as_str());
    }
    assert_eq!(without.ineligible, with.ineligible);
    assert_close(with.signals.get(&sym("A")), -1.0, "A");
    assert_close(with.signals.get(&sym("B")), 1.0, "B");
    assert_close(with.signals.get(&sym("C")), 0.0, "C");
}

#[test]
fn first_session_of_july_starts_a_period() {
    // R-814 boundary: 2024-06-28 is the last session of the first half-year,
    // where A is still 5% above B; 2024-07-01 is d0 of the second, whose
    // spread is 0, so every pair is flat through 2024-07-31.
    let end = d(2024, 7, 31);
    let s = PairsGgr::new(&ctx(end));
    let v = view(false, false, end);
    let june = s
        .signals(&universe(false), d(2024, 6, 28), &v)
        .expect("signals");
    assert_close(june.signals.get(&sym("A")), -1.0, "A");
    assert_close(june.signals.get(&sym("B")), 1.0, "B");
    assert_close(june.signals.get(&sym("C")), 0.0, "C");
    assert!(june.ineligible.is_empty());
    let july = s
        .signals(&universe(false), d(2024, 7, 1), &v)
        .expect("signals");
    assert_close(july.signals.get(&sym("A")), 0.0, "A");
    assert_close(july.signals.get(&sym("B")), 0.0, "B");
    assert_close(july.signals.get(&sym("C")), 0.0, "C");
    assert!(july.ineligible.is_empty());
    let late = s.signals(&universe(false), end, &v).expect("signals");
    assert_close(late.signals.get(&sym("A")), 0.0, "A");
    assert_close(late.signals.get(&sym("B")), 0.0, "B");
    assert_close(late.signals.get(&sym("C")), 0.0, "C");
    assert!(late.ineligible.is_empty());
}
