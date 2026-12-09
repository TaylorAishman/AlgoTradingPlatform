//! R-808: `trend-ema-v1` is the sign of the latest close minus the exponentially
//! weighted reference of prior month-end closes, over the weighted mean absolute
//! monthly change (S132-F01, S132-D06, S132-D07, S132-X02, S132-R22, S132-C04,
//! S132-I02, D-144, D-209, D-210).

use chrono::NaiveDate;
use pt_calendar::calendar::TradingCalendar;
use pt_core::signal::SignalSet;
use pt_core::types::Symbol;
use pt_core::view::MemoryView;
use pt_strategy::error::StrategyError;
use pt_strategy::estimate::VolParams;
use pt_strategy::registry::{ToolContext, ToolParams};
use pt_strategy::strategy::Strategy;
use pt_strategy::trend_ema::{TrendEma, ID};
use std::collections::BTreeSet;
use std::sync::Arc;

/// The exact reference of the first case (R-808).
const REF: f64 = 96.42857142857143;

/// Float tolerance for the tools (ST-28, Arch 10).
const TOL: f64 = 1e-9;

fn d(y: i32, m: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, day).expect("valid date")
}

fn sym(s: &str) -> Symbol {
    Symbol::new(s).expect("valid symbol")
}

fn ctx(sessions: Vec<NaiveDate>) -> ToolContext {
    ToolContext {
        calendar: Arc::new(TradingCalendar::new(sessions).expect("ascending sessions")),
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
        params: ToolParams {
            trend_ema_alpha: 0.5,
            trend_ema_months: 3,
            ..ToolParams::default()
        },
    }
}

fn full_sessions() -> Vec<NaiveDate> {
    vec![
        d(2024, 1, 31),
        d(2024, 2, 29),
        d(2024, 3, 28),
        d(2024, 4, 30),
    ]
}

fn strategy() -> TrendEma {
    TrendEma::new(&ctx(full_sessions()))
}

const ASOF: (i32, u32, u32) = (2024, 4, 30);

fn asof() -> NaiveDate {
    d(ASOF.0, ASOF.1, ASOF.2)
}

/// Closes p_0 (asof), p_1 (March), p_2 (February), p_3 (January).
fn push(v: &mut MemoryView, s: &str, p: [f64; 4]) {
    let s = sym(s);
    v.push_adj_close(&s, d(2024, 4, 30), p[0]);
    v.push_adj_close(&s, d(2024, 3, 28), p[1]);
    v.push_adj_close(&s, d(2024, 2, 29), p[2]);
    v.push_adj_close(&s, d(2024, 1, 31), p[3]);
}

/// Symbol "A" with `p`, symbol "B" with the closes of the first case.
fn run(p: [f64; 4]) -> SignalSet {
    run_a(&[(4, 30, p[0]), (3, 28, p[1]), (2, 29, p[2]), (1, 31, p[3])])
}

/// The signal of `s` is `expected` within `TOL`.
fn assert_signal(set: &SignalSet, s: &str, expected: f64) {
    let a = set.signals[&sym(s)];
    assert!((a - expected).abs() <= TOL, "{s}: {a} vs {expected}");
}

/// Symbol "A" with the closes `a` only, as (month, day, close) in 2024, symbol "B" with
/// the closes of the first case.
fn run_a(a: &[(u32, u32, f64)]) -> SignalSet {
    let mut v = MemoryView::new();
    for &(m, day, close) in a {
        v.push_adj_close(&sym("A"), d(2024, m, day), close);
    }
    push(&mut v, "B", [110.0, 100.0, 90.0, 95.0]);
    strategy()
        .signals(&[sym("A"), sym("B")], asof(), &v)
        .expect("signals at a session")
}

fn assert_b_long(set: &SignalSet) {
    assert_signal(set, "B", 1.0);
    assert!(!set.ineligible.contains_key(&sym("B")));
}

#[test]
fn close_above_the_reference_is_long() {
    // R-808, S132-F01: ref = 96.42857142857143, sigma = 9.285714285714286
    let set = run([110.0, 100.0, 90.0, 95.0]);
    assert_eq!(set.asof, asof());
    assert_signal(&set, "A", 1.0);
    assert!(set.ineligible.is_empty());
    assert_b_long(&set);
}

#[test]
fn another_close_above_the_reference_is_still_long() {
    // R-808: changing p_0 to another value above ref leaves ref unchanged
    let set = run([120.0, 100.0, 90.0, 95.0]);
    assert_signal(&set, "A", 1.0);
}

#[test]
fn close_below_the_reference_is_short() {
    // R-808
    let set = run([90.0, 100.0, 90.0, 95.0]);
    assert_signal(&set, "A", -1.0);
    assert_b_long(&set);
}

#[test]
fn close_equal_to_the_reference_is_flat() {
    // R-808, D-144: sign(0) = 0
    let set = run([REF, 100.0, 90.0, 95.0]);
    assert_signal(&set, "A", 0.0);
    assert_b_long(&set);
}

#[test]
fn equal_closes_are_ineligible_for_zero_vol() {
    // R-808, S132-D07
    let set = run([100.0, 100.0, 100.0, 100.0]);
    assert!(!set.signals.contains_key(&sym("A")));
    assert_eq!(set.ineligible[&sym("A")], "zero_vol");
    assert_b_long(&set);
}

#[test]
fn two_prior_month_ends_are_insufficient_history() {
    // R-808: the calendar holds no January month end, so only two prior month-ends exist
    let s = TrendEma::new(&ctx(vec![d(2024, 2, 29), d(2024, 3, 28), d(2024, 4, 30)]));
    let mut v = MemoryView::new();
    for name in ["A", "B"] {
        push(&mut v, name, [110.0, 100.0, 90.0, 95.0]);
    }
    let set = s
        .signals(&[sym("A"), sym("B")], asof(), &v)
        .expect("signals at a session");
    assert!(set.signals.is_empty());
    assert_eq!(set.ineligible[&sym("A")], "insufficient_history");
    assert_eq!(set.ineligible[&sym("B")], "insufficient_history");
}

#[test]
fn nan_latest_close_is_non_finite() {
    // R-808, D-209
    let set = run([f64::NAN, 100.0, 90.0, 95.0]);
    assert!(!set.signals.contains_key(&sym("A")));
    assert_eq!(set.ineligible[&sym("A")], "non_finite");
    assert_b_long(&set);
}

#[test]
fn infinite_prior_close_is_non_finite() {
    // R-808, D-209: p_2 at +infinity
    let set = run([110.0, 100.0, f64::INFINITY, 95.0]);
    assert!(!set.signals.contains_key(&sym("A")));
    assert_eq!(set.ineligible[&sym("A")], "non_finite");
    assert_b_long(&set);
}

#[test]
fn insufficient_history_is_tested_before_non_finite() {
    // R-808, D-209: two prior month-ends with p_0 NaN
    let s = TrendEma::new(&ctx(vec![d(2024, 2, 29), d(2024, 3, 28), d(2024, 4, 30)]));
    let mut v = MemoryView::new();
    push(&mut v, "A", [f64::NAN, 100.0, 90.0, 95.0]);
    push(&mut v, "B", [110.0, 100.0, 90.0, 95.0]);
    let set = s
        .signals(&[sym("A")], asof(), &v)
        .expect("signals at a session");
    assert_eq!(set.ineligible[&sym("A")], "insufficient_history");
}

#[test]
fn volatility_includes_the_latest_change() {
    // D-144: only p_0 - p_1 is non-zero, so sigma > 0 and the signal is 1, not zero_vol
    let set = run([110.0, 100.0, 100.0, 100.0]);
    assert_signal(&set, "A", 1.0);
    assert!(set.ineligible.is_empty());
    assert_b_long(&set);
}

#[test]
fn two_prior_month_end_closes_are_insufficient_history_and_b_is_kept() {
    // R-808, D-209: the calendar covers B. A lacks January with p_0 NaN, or lacks
    // February while an older January close exists that must not be used.
    let no_january = [(4, 30, f64::NAN), (3, 28, 100.0), (2, 29, 90.0)];
    let no_february = [(4, 30, 110.0), (3, 28, 100.0), (1, 31, 95.0)];
    for a in [no_january, no_february] {
        let set = run_a(&a);
        assert!(!set.signals.contains_key(&sym("A")));
        assert_eq!(set.ineligible[&sym("A")], "insufficient_history");
        assert_b_long(&set);
    }
}

#[test]
fn empty_universe_gives_empty_maps() {
    // R-808
    let set = strategy().signals(&[], asof(), &MemoryView::new());
    let set = set.expect("signals at a session");
    assert!(set.signals.is_empty());
    assert!(set.ineligible.is_empty());
}

#[test]
fn zero_close_is_used_as_a_number() {
    // R-808, D-209: p_0 = 0 gives signal -1
    let set = run([0.0, 100.0, 90.0, 95.0]);
    assert_signal(&set, "A", -1.0);
    assert!(set.ineligible.is_empty());
    assert_b_long(&set);
}

#[test]
fn id_and_canonical_params_are_pinned() {
    // R-808, S132-C04
    assert_eq!(ID, "trend-ema-v1");
    assert_eq!(strategy().id(), "trend-ema-v1");
    assert_eq!(strategy().params_canonical(), "alpha=0.5;months=3");
}

#[test]
fn asof_that_is_not_a_session_is_an_error() {
    // R-808: 2024-04-27 is a Saturday, not in the calendar
    let mut v = MemoryView::new();
    push(&mut v, "A", [110.0, 100.0, 90.0, 95.0]);
    let err = strategy()
        .signals(&[sym("A")], d(2024, 4, 27), &v)
        .expect_err("not a session");
    assert!(matches!(err, StrategyError::NotASession(x) if x == d(2024, 4, 27)));
}
