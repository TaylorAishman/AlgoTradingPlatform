//! R-936: the `Alpha` strategy reports a session without a bar before it tests the value, tests only the value for
//! `non_finite`, and makes its own session check and no kind check (S149-D22, D-227, D-222).

use chrono::{Duration, NaiveDate};
use pt_calendar::calendar::TradingCalendar;
use pt_core::signal::SignalSet;
use pt_core::types::Symbol;
use pt_core::view::{AdjBar, MemoryView};
use pt_strategy::alphas::Alpha;
use pt_strategy::error::StrategyError;
use pt_strategy::estimate::VolParams;
use pt_strategy::registry::{ToolContext, ToolParams};

use pt_strategy::strategy::Strategy;
use std::collections::BTreeSet;
use std::sync::Arc;

/// R-936: signals compare within 1e-9.
const TOL: f64 = 1e-9;

fn d(y: i32, m: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, day).expect("valid date")
}

fn sym(s: &str) -> Symbol {
    Symbol::new(s).expect("valid symbol")
}

fn asof() -> NaiveDate {
    d(2024, 3, 1)
}

fn ctx() -> ToolContext {
    let days: Vec<NaiveDate> = (0..21)
        .map(|i| d(2024, 2, 10) + Duration::days(i))
        .collect();
    ToolContext {
        calendar: Arc::new(TradingCalendar::new(days).expect("ascending")),
        risk_free: sym("BIL"),
        tsmom_lookbacks: vec![6],
        etfs: [sym("SPY")].into_iter().collect(),
        stocks: ["A", "B", "C"].iter().map(|s| sym(s)).collect(),
        financial: BTreeSet::new(),
        vol: VolParams {
            com_days: 60.0,
            annualization: 261.0,
            min_obs: 2,
            max_obs: 100,
        },
        params: ToolParams::default(),
    }
}

fn alpha(id: &str) -> Alpha {
    Alpha::new(id, &ctx()).expect("alpha builds")
}

fn universe(names: &[&str]) -> Vec<Symbol> {
    names.iter().map(|s| sym(s)).collect()
}

fn push(v: &mut MemoryView, s: &str, date: NaiveDate, ohlc: (f64, f64, f64, f64), volume: f64) {
    v.push_adj_bar(
        &sym(s),
        AdjBar {
            date,
            open: ohlc.0,
            high: ohlc.1,
            low: ohlc.2,
            close: ohlc.3,
            volume,
        },
    );
}

fn flat(v: &mut MemoryView, s: &str, date: NaiveDate, c: f64, volume: f64) {
    push(v, s, date, (c, c, c, c), volume);
}

fn run(id: &str, names: &[&str], at: NaiveDate, v: &MemoryView) -> SignalSet {
    alpha(id).signals(&universe(names), at, v).expect("signals")
}

fn reason<'a>(set: &'a SignalSet, s: &str) -> Option<&'a str> {
    set.ineligible.get(&sym(s)).map(String::as_str)
}

fn near(set: &SignalSet, s: &str, want: f64) {
    let got = set.signals[&sym(s)];
    assert!((got - want).abs() < TOL, "{s}: {got} vs {want}");
}

/// The bars of case (1) for B and C, on 2024-02-29 and 2024-03-01.
fn push_b_c_012(v: &mut MemoryView) {
    flat(v, "B", d(2024, 2, 29), 10.0, 100.0);
    flat(v, "B", asof(), 11.0, 150.0);
    flat(v, "C", d(2024, 2, 29), 10.0, 100.0);
    flat(v, "C", asof(), 9.0, 150.0);
}

/// The bars of case (3) on `date`, with `third` as the third symbol.
fn push_101(v: &mut MemoryView, date: NaiveDate, third: &str) {
    push(v, "A", date, (10.0, 13.0, 10.0, 11.0), 1.0);
    push(v, "B", date, (10.0, 11.0, 10.0, 10.0), 1.0);
    push(v, third, date, (11.0, 13.0, 10.0, 10.0), 1.0);
}

#[test]
fn stock_without_a_bar_is_only_that_stock_insufficient_history() {
    // R-936 (1)
    let mut v = MemoryView::new();
    flat(&mut v, "A", d(2024, 2, 28), 10.0, 100.0);
    flat(&mut v, "A", asof(), 11.0, 150.0);
    push_b_c_012(&mut v);
    let set = run("alpha101-012-v1", &["A", "B", "C"], asof(), &v);
    assert_eq!(reason(&set, "A"), Some("insufficient_history"));
    assert_eq!(set.ineligible.len(), 1);
    assert_eq!(set.signals.len(), 2);
    near(&set, "B", -0.5);
    near(&set, "C", 0.5);
}

#[test]
fn asof_that_is_not_a_session_is_not_a_session_error() {
    // R-936 (2)
    let mut v = MemoryView::new();
    push_101(&mut v, d(2024, 3, 2), "C");
    let empty = MemoryView::new();
    for view in [&v, &empty] {
        let err = alpha("alpha101-101-v1")
            .signals(&universe(&["A", "B", "C"]), d(2024, 3, 2), view)
            .expect_err("not a session");
        assert!(
            matches!(err, StrategyError::NotASession(x) if x == d(2024, 3, 2)),
            "{err:?}"
        );
    }
}

#[test]
fn an_etf_in_the_universe_is_signalled_with_no_kind_check() {
    // R-936 (3)
    let mut v = MemoryView::new();
    push_101(&mut v, asof(), "SPY");
    let set = run("alpha101-101-v1", &["A", "B", "SPY"], asof(), &v);
    assert!(set.ineligible.is_empty(), "{:?}", set.ineligible);
    assert_eq!(set.signals.len(), 3);
    near(&set, "A", 0.5);
    near(&set, "B", 0.0);
    near(&set, "SPY", -0.5);
}

#[test]
fn nan_close_with_one_bar_is_insufficient_history() {
    // R-936 (4)
    let mut v = MemoryView::new();
    flat(&mut v, "A", asof(), f64::NAN, 1.0);
    let set = run("alpha101-012-v1", &["A"], asof(), &v);
    assert_eq!(reason(&set, "A"), Some("insufficient_history"));
    assert!(set.signals.is_empty());
}

#[test]
fn nan_volume_is_ignored_when_not_read_and_non_finite_when_read() {
    // R-936 (5)
    let mut v = MemoryView::new();
    push(&mut v, "A", asof(), (10.0, 13.0, 10.0, 11.0), f64::NAN);
    push(&mut v, "B", asof(), (10.0, 11.0, 10.0, 10.0), 1.0);
    push(&mut v, "C", asof(), (11.0, 13.0, 10.0, 10.0), 1.0);
    let set = run("alpha101-101-v1", &["A", "B", "C"], asof(), &v);
    assert!(set.ineligible.is_empty(), "{:?}", set.ineligible);
    near(&set, "A", 0.5);
    near(&set, "B", 0.0);
    near(&set, "C", -0.5);

    let mut w = MemoryView::new();
    flat(&mut w, "A", d(2024, 2, 29), 10.0, 100.0);
    flat(&mut w, "A", asof(), 11.0, f64::NAN);
    push_b_c_012(&mut w);
    let set = run("alpha101-012-v1", &["A", "B", "C"], asof(), &w);
    assert_eq!(reason(&set, "A"), Some("non_finite"));
    assert_eq!(set.ineligible.len(), 1);
    near(&set, "B", -0.5);
    near(&set, "C", 0.5);
}

#[test]
fn undefined_correlation_of_006_is_non_finite() {
    // R-936 (6)
    let mut v = MemoryView::new();
    for i in 0..10_i64 {
        let date = d(2024, 2, 21) + Duration::days(i);
        let c = f64::from(i32::try_from(i).expect("small") + 1);
        let up = 10.0 - c + 1.0;
        flat(&mut v, "A", date, c, 100.0);
        flat(&mut v, "B", date, c, up);
        flat(&mut v, "C", date, c, c);
    }
    let set = run("alpha101-006-v1", &["A", "B", "C"], asof(), &v);
    assert_eq!(reason(&set, "A"), Some("non_finite"));
    assert_eq!(set.ineligible.len(), 1);
    near(&set, "B", 0.5);
    near(&set, "C", -0.5);
}

#[test]
fn empty_universe_and_empty_view_signal_nothing() {
    // R-936 (7)
    let v = MemoryView::new();
    let set = run("alpha101-101-v1", &[], asof(), &v);
    assert!(set.signals.is_empty());
    assert!(set.ineligible.is_empty());
    let set = run("alpha101-101-v1", &["A"], asof(), &v);
    assert_eq!(reason(&set, "A"), Some("insufficient_history"));
    assert!(set.signals.is_empty());
}

#[test]
fn malformed_ids_are_invalid() {
    // R-936 (8)
    for id in ["006", "alpha101-006", ""] {
        let err = Alpha::new(id, &ctx()).err();
        assert!(
            matches!(err, Some(StrategyError::Invalid(_))),
            "{id}: {err:?}"
        );
    }
}

#[test]
fn bars_after_asof_are_not_read() {
    // R-936 (9)
    let mut v = MemoryView::new();
    push_101(&mut v, d(2024, 2, 29), "C");
    push(&mut v, "A", asof(), (11.0, 13.0, 10.0, 10.0), 1.0);
    push(&mut v, "C", asof(), (10.0, 13.0, 10.0, 11.0), 1.0);
    let set = run("alpha101-101-v1", &["A", "B", "C"], d(2024, 2, 29), &v);
    assert!(set.ineligible.is_empty(), "{:?}", set.ineligible);
    assert_eq!(set.asof, d(2024, 2, 29));
    near(&set, "A", 0.5);
    near(&set, "B", 0.0);
    near(&set, "C", -0.5);
}
