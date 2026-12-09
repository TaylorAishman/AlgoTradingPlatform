//! R-809: `xsmom-v1` ranks ETFs on the return from the month-end 12 months back
//! to the month-end 1 month back and gives rank-centred signals with unit gross
//! (S134-D009, S134-R037, S134-F04, D-145, D-209, D-210).

use chrono::NaiveDate;
use pt_calendar::calendar::TradingCalendar;
use pt_core::signal::SignalSet;
use pt_core::types::Symbol;
use pt_core::view::MemoryView;
use pt_strategy::error::StrategyError;
use pt_strategy::estimate::VolParams;
use pt_strategy::registry::{ToolContext, ToolParams};
use pt_strategy::strategy::Strategy;
use pt_strategy::xsmom::{XsMom, ID};
use std::collections::BTreeSet;
use std::sync::Arc;

/// Float tolerance for the tools (ST-28, Arch 10).
const TOL: f64 = 1e-9;

fn d(y: i32, m: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, day).expect("valid date")
}

fn sym(s: &str) -> Symbol {
    Symbol::new(s).expect("valid symbol")
}

fn ctx() -> ToolContext {
    ToolContext {
        calendar: Arc::new(
            TradingCalendar::new(vec![
                d(2023, 4, 28),
                d(2023, 5, 31),
                d(2024, 3, 28),
                d(2024, 4, 15),
                d(2024, 4, 30),
            ])
            .expect("ascending sessions"),
        ),
        risk_free: sym("BIL"),
        tsmom_lookbacks: vec![1],
        etfs: BTreeSet::new(),
        stocks: BTreeSet::new(),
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

fn strategy() -> XsMom {
    XsMom::new(&ctx())
}

fn asof() -> NaiveDate {
    d(2024, 4, 30)
}

/// Closes at e_12 (2023-04-28), e_1 (2024-03-28) and asof (2024-04-30).
fn push(v: &mut MemoryView, s: &str, e12: f64, e1: f64, latest: f64) {
    let s = sym(s);
    v.push_adj_close(&s, d(2023, 4, 28), e12);
    v.push_adj_close(&s, d(2024, 3, 28), e1);
    v.push_adj_close(&s, d(2024, 4, 30), latest);
}

/// MOM 0.10, 0.05, -0.02 for A, B, C.
fn three(v: &mut MemoryView, latest: f64) {
    push(v, "A", 100.0, 110.0, latest);
    push(v, "B", 100.0, 105.0, latest);
    push(v, "C", 100.0, 98.0, latest);
}

fn run(v: &MemoryView, names: &[&str]) -> SignalSet {
    let u: Vec<Symbol> = names.iter().map(|n| sym(n)).collect();
    strategy()
        .signals(&u, asof(), v)
        .expect("signals at a session")
}

/// The signal of `s` is `expected` within `TOL`.
fn assert_signal(set: &SignalSet, s: &str, expected: f64) {
    let a = set.signals[&sym(s)];
    assert!((a - expected).abs() <= TOL, "{s}: {a} vs {expected}");
}

fn assert_three_kept(set: &SignalSet) {
    assert_signal(set, "A", 0.5);
    assert_signal(set, "B", 0.0);
    assert_signal(set, "C", -0.5);
}

#[test]
fn three_etfs_get_rank_centred_unit_gross_signals() {
    // R-809, S134-D009: MOM 0.10, 0.05, -0.02 give 0.5, 0, -0.5
    let mut v = MemoryView::new();
    three(&mut v, 100.0);
    let set = run(&v, &["A", "B", "C"]);
    assert_eq!(set.asof, asof());
    assert_three_kept(&set);
    assert_eq!(set.signals.len(), 3);
    assert!(set.ineligible.is_empty());
}

#[test]
fn latest_close_after_e1_changes_no_signal() {
    // R-809, S134-R037: the close on asof is after e_1
    let mut a = MemoryView::new();
    three(&mut a, 100.0);
    let mut b = MemoryView::new();
    three(&mut b, 500.0);
    let sa = run(&a, &["A", "B", "C"]).signals;
    let sb = run(&b, &["A", "B", "C"]).signals;
    assert!(sa.keys().eq(sb.keys()));
    for (k, x) in &sa {
        assert!((x - sb[k]).abs() <= TOL, "{k:?}: {x} vs {}", sb[k]);
    }
}

#[test]
fn nan_close_on_asof_changes_no_signal() {
    // R-809, D-209
    let mut v = MemoryView::new();
    three(&mut v, f64::NAN);
    let set = run(&v, &["A", "B", "C"]);
    assert_three_kept(&set);
    assert!(set.ineligible.is_empty());
}

#[test]
fn equal_momentum_gives_zero_signals() {
    // R-809, S134-F04: both MOM equal
    let mut v = MemoryView::new();
    push(&mut v, "A", 100.0, 110.0, 100.0);
    push(&mut v, "B", 100.0, 110.0, 100.0);
    let set = run(&v, &["A", "B"]);
    assert_signal(&set, "A", 0.0);
    assert_signal(&set, "B", 0.0);
    assert!(set.ineligible.is_empty());
}

#[test]
fn one_eligible_etf_gets_signal_zero() {
    // R-809: N < 2
    let mut v = MemoryView::new();
    push(&mut v, "A", 100.0, 110.0, 100.0);
    let set = run(&v, &["A"]);
    assert_signal(&set, "A", 0.0);
    assert!(set.ineligible.is_empty());
}

#[test]
fn missing_close_at_e12_is_insufficient_history_and_others_are_ranked() {
    // R-809: D has no close at e_12
    let mut v = MemoryView::new();
    three(&mut v, 100.0);
    let dd = sym("D");
    v.push_adj_close(&dd, d(2024, 3, 28), 101.0);
    v.push_adj_close(&dd, d(2024, 4, 30), 100.0);
    let set = run(&v, &["A", "B", "C", "D"]);
    assert_three_kept(&set);
    assert!(!set.signals.contains_key(&dd));
    assert_eq!(set.ineligible[&dd], "insufficient_history");
    assert_eq!(set.ineligible.len(), 1);
}

#[test]
fn missing_close_with_an_earlier_close_is_insufficient_history() {
    // R-809: D lacks e_1 (2023-05-31 is earlier) or e_12 (2023-04-27 is earlier); the
    // earlier close is not used
    for [first, second] in [
        [d(2023, 4, 28), d(2023, 5, 31)],
        [d(2023, 4, 27), d(2024, 3, 28)],
    ] {
        let mut v = MemoryView::new();
        three(&mut v, 100.0);
        let dd = sym("D");
        v.push_adj_close(&dd, first, 100.0);
        v.push_adj_close(&dd, second, 120.0);
        v.push_adj_close(&dd, asof(), 100.0);
        let set = run(&v, &["A", "B", "C", "D"]);
        assert!(!set.signals.contains_key(&dd), "{first} {second}");
        assert_eq!(
            set.ineligible[&dd], "insufficient_history",
            "{first} {second}"
        );
        assert_eq!(set.ineligible.len(), 1);
        assert_three_kept(&set);
    }
}

#[test]
fn empty_universe_gives_empty_maps() {
    // R-809
    let mut v = MemoryView::new();
    three(&mut v, 100.0);
    let set = run(&v, &[]);
    assert!(set.signals.is_empty());
    assert!(set.ineligible.is_empty());
}

fn non_finite_case(e12: f64, e1: f64) {
    let mut v = MemoryView::new();
    three(&mut v, 100.0);
    push(&mut v, "D", e12, e1, 100.0);
    let set = run(&v, &["A", "B", "C", "D"]);
    let dd = sym("D");
    assert!(!set.signals.contains_key(&dd), "e12={e12} e1={e1}");
    assert_eq!(set.ineligible[&dd], "non_finite", "e12={e12} e1={e1}");
    assert_eq!(set.ineligible.len(), 1);
    assert_three_kept(&set);
}

#[test]
fn bad_close_at_e1_is_non_finite_and_not_ranked() {
    // R-809, D-209: NaN, +infinity, 0, -1
    for bad in [f64::NAN, f64::INFINITY, 0.0, -1.0] {
        non_finite_case(100.0, bad);
    }
}

#[test]
fn bad_close_at_e12_is_non_finite_and_not_ranked() {
    // R-809, D-209: NaN, +infinity, 0, -1
    for bad in [f64::NAN, f64::INFINITY, 0.0, -1.0] {
        non_finite_case(bad, 110.0);
    }
}

#[test]
fn insufficient_history_is_tested_before_non_finite() {
    // R-809, D-209: no close at e_12 and NaN close at e_1
    let mut v = MemoryView::new();
    three(&mut v, 100.0);
    let dd = sym("D");
    v.push_adj_close(&dd, d(2024, 3, 28), f64::NAN);
    let set = run(&v, &["A", "B", "C", "D"]);
    assert_eq!(set.ineligible[&dd], "insufficient_history");
    assert_three_kept(&set);
}

#[test]
fn id_and_canonical_params_are_pinned() {
    // R-809, D-210
    assert_eq!(ID, "xsmom-v1");
    assert_eq!(strategy().id(), "xsmom-v1");
    assert_eq!(strategy().params_canonical(), "from_month=12;to_month=2");
}

#[test]
fn asof_that_is_not_a_session_is_an_error() {
    // R-809: 2024-04-27 is a Saturday, not in the calendar
    let mut v = MemoryView::new();
    three(&mut v, 100.0);
    let err = strategy()
        .signals(&[sym("A")], d(2024, 4, 27), &v)
        .expect_err("not a session");
    assert!(matches!(err, StrategyError::NotASession(x) if x == d(2024, 4, 27)));
}
