//! R-806: `tsmom-combo-v1` is the mean of the 1-, 3- and 12-month excess-return signs.

use chrono::NaiveDate;
use pt_calendar::calendar::TradingCalendar;
use pt_core::types::Symbol;
use pt_core::view::MemoryView;
use pt_strategy::combo::{TsmomCombo, ID};
use pt_strategy::error::StrategyError;
use pt_strategy::estimate::VolParams;
use pt_strategy::registry::{ToolContext, ToolParams};
use pt_strategy::strategy::Strategy;
use std::collections::BTreeSet;
use std::sync::Arc;

/// Tolerance for signals: they are means of three exact signs, so only
/// the rounding of one division by three can differ (R-806, ST-28).
const TOL: f64 = 1e-12;

fn d(y: i32, m: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, day).expect("valid date")
}

fn sym(s: &str) -> Symbol {
    Symbol::new(s).expect("valid symbol")
}

/// The month-end sessions 1, 3 and 12 months before `asof`, plus `asof`.
fn anchors() -> [NaiveDate; 4] {
    [
        d(2023, 11, 30),
        d(2024, 8, 30),
        d(2024, 10, 31),
        d(2024, 11, 29),
    ]
}

fn combo() -> TsmomCombo {
    let calendar = Arc::new(TradingCalendar::new(anchors().to_vec()).expect("ascending"));
    TsmomCombo::new(&ToolContext {
        calendar,
        risk_free: sym("BIL"),
        // The combo's lookbacks are fixed at 1, 3, 12 (Arch 6.8, D-142).
        tsmom_lookbacks: vec![6],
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
    })
}

/// A view with BIL flat at 100 and `name` closing at `closes` on the
/// anchors (12, 3, 1 months back, then now).
fn view_with(name: &str, closes: [f64; 4]) -> MemoryView {
    let mut v = MemoryView::new();
    for date in anchors() {
        v.push_adj_close(&sym("BIL"), date, 100.0);
    }
    for (date, close) in anchors().into_iter().zip(closes) {
        v.push_adj_close(&sym(name), date, close);
    }
    v
}

fn signal_of(closes: [f64; 4]) -> f64 {
    combo()
        .signals(&[sym("SPY")], d(2024, 11, 29), &view_with("SPY", closes))
        .expect("signals at a session")
        .signals[&sym("SPY")]
}

#[test]
fn id_is_tsmom_combo_v1() {
    // R-806
    assert_eq!(combo().id(), "tsmom-combo-v1");
    assert_eq!(ID, "tsmom-combo-v1");
}

#[test]
fn params_canonical_names_the_three_lookbacks_and_the_risk_free_symbol() {
    // R-806
    assert_eq!(
        combo().params_canonical(),
        "lookback_months=1,3,12;risk_free=BIL"
    );
}

#[test]
fn positive_at_12_and_3_months_and_negative_at_1_month_gives_one_third() {
    // R-806, S5-F02, S5-D01
    // Anchors 12m 90 (up), 3m 90 (up), 1m 110 (down), now 100.
    assert!((signal_of([90.0, 90.0, 110.0, 100.0]) - 1.0 / 3.0).abs() < TOL);
}

#[test]
fn all_three_positive_gives_one() {
    // R-806
    assert!((signal_of([90.0, 90.0, 90.0, 100.0]) - 1.0).abs() < TOL);
}

#[test]
fn all_three_negative_gives_minus_one() {
    // R-806
    assert!((signal_of([110.0, 110.0, 110.0, 100.0]) + 1.0).abs() < TOL);
}

#[test]
fn excess_return_exactly_zero_counts_as_zero() {
    // R-806 (equality cases, Edge cases R-806 to R-809)
    assert!(signal_of([100.0, 100.0, 100.0, 100.0]).abs() < TOL);
}

#[test]
fn positive_at_12_months_only_with_one_zero_and_one_negative_gives_zero() {
    // R-806: signs +1, 0, -1 average to 0
    assert!(signal_of([90.0, 100.0, 110.0, 100.0]).abs() < TOL);
}

#[test]
fn symbol_without_a_close_12_months_back_is_insufficient_history() {
    // R-806
    let mut v = view_with("SPY", [90.0, 90.0, 90.0, 100.0]);
    for date in &anchors()[1..] {
        v.push_adj_close(&sym("NEW"), *date, 100.0);
    }
    let set = combo()
        .signals(&[sym("NEW"), sym("SPY")], d(2024, 11, 29), &v)
        .expect("a missing anchor price is not an error");
    assert_eq!(set.ineligible[&sym("NEW")], "insufficient_history");
    assert!(!set.signals.contains_key(&sym("NEW")));
    assert!((set.signals[&sym("SPY")] - 1.0).abs() < TOL);
}

#[test]
fn empty_universe_gives_empty_maps() {
    // R-806 (Edge cases R-806 to R-809)
    let set = combo()
        .signals(
            &[],
            d(2024, 11, 29),
            &view_with("SPY", [90.0, 90.0, 90.0, 100.0]),
        )
        .expect("an empty universe is not an error");
    assert!(set.signals.is_empty());
    assert!(set.ineligible.is_empty());
}

#[test]
fn asof_that_is_not_a_session_is_refused() {
    // R-806 (Edge cases R-806 to R-809)
    let err = combo()
        .signals(
            &[sym("SPY")],
            d(2024, 11, 30),
            &view_with("SPY", [90.0, 90.0, 90.0, 100.0]),
        )
        .expect_err("2024-11-30 is not a session");
    assert!(matches!(err, StrategyError::NotASession(date) if date == d(2024, 11, 30)));
}

/// The set of SPY and a symbol BAD whose close on the anchor at `index`
/// is `close`; SPY is finite and rises on all three lookbacks.
fn set_with_bad_close(index: usize, close: f64) -> pt_core::signal::SignalSet {
    let mut v = view_with("SPY", [90.0, 90.0, 90.0, 100.0]);
    for (i, date) in anchors().into_iter().enumerate() {
        let value = if i == index { close } else { 100.0 };
        v.push_adj_close(&sym("BAD"), date, value);
    }
    combo()
        .signals(&[sym("BAD"), sym("SPY")], d(2024, 11, 29), &v)
        .expect("a non-finite close is not an error")
}

#[test]
fn nan_latest_close_makes_the_symbol_non_finite() {
    // R-806 (Edge cases R-806 to R-809: non-finite close)
    let set = set_with_bad_close(3, f64::NAN);
    assert_eq!(set.ineligible[&sym("BAD")], "non_finite");
    assert!(!set.signals.contains_key(&sym("BAD")));
    assert!((set.signals[&sym("SPY")] - 1.0).abs() < TOL);
}

#[test]
fn nan_or_infinite_anchor_close_makes_the_symbol_non_finite() {
    // R-806 (Edge cases R-806 to R-809: non-finite close), each anchor
    for index in 0..3 {
        for close in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            let set = set_with_bad_close(index, close);
            assert_eq!(set.ineligible[&sym("BAD")], "non_finite");
            assert!(!set.signals.contains_key(&sym("BAD")));
            assert!((set.signals[&sym("SPY")] - 1.0).abs() < TOL);
        }
    }
}

#[test]
fn infinite_latest_close_makes_the_symbol_non_finite() {
    // R-806 (Edge cases R-806 to R-809: non-finite close)
    let set = set_with_bad_close(3, f64::INFINITY);
    assert_eq!(set.ineligible[&sym("BAD")], "non_finite");
    assert!(!set.signals.contains_key(&sym("BAD")));
}

#[test]
fn zero_anchor_close_makes_the_symbol_non_finite() {
    // R-806: a zero close gives a non-finite return
    let set = set_with_bad_close(1, 0.0);
    assert_eq!(set.ineligible[&sym("BAD")], "non_finite");
    assert!(!set.signals.contains_key(&sym("BAD")));
}

#[test]
fn nan_risk_free_close_makes_every_symbol_non_finite() {
    // R-806: the excess return reads the risk-free closes
    let mut v = view_with("SPY", [90.0, 90.0, 90.0, 100.0]);
    v.push_adj_close(&sym("BIL"), d(2024, 10, 31), f64::NAN);
    let set = combo()
        .signals(&[sym("SPY")], d(2024, 11, 29), &v)
        .expect("a non-finite risk-free close is not an error");
    assert_eq!(set.ineligible[&sym("SPY")], "non_finite");
    assert!(set.signals.is_empty());
}
