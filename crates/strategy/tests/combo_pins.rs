//! R-924: `tsmom-combo-v1` marks a zero or negative close `non_finite` and tests a bad close before a missing one.

use chrono::NaiveDate;
use pt_calendar::calendar::TradingCalendar;
use pt_core::types::Symbol;
use pt_core::view::MemoryView;
use pt_strategy::combo::TsmomCombo;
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

/// BIL at `bil` on each anchor and SPY at 90, 90, 90, 100.
fn view_with_bil(bil: [f64; 4]) -> MemoryView {
    let mut v = MemoryView::new();
    for (date, close) in anchors().into_iter().zip(bil) {
        v.push_adj_close(&sym("BIL"), date, close);
    }
    for (date, close) in anchors().into_iter().zip([90.0, 90.0, 90.0, 100.0]) {
        v.push_adj_close(&sym("SPY"), date, close);
    }
    v
}

fn base_view() -> MemoryView {
    view_with_bil([100.0; 4])
}

#[test]
fn zero_or_negative_close_on_any_date_is_non_finite() {
    // R-924, D-208
    for index in 0..4 {
        for bad in [-1.0, 0.0] {
            let mut v = base_view();
            for (i, date) in anchors().into_iter().enumerate() {
                let close = if i == index { bad } else { 100.0 };
                v.push_adj_close(&sym("BAD"), date, close);
            }
            let set = combo()
                .signals(&[sym("BAD"), sym("SPY")], d(2024, 11, 29), &v)
                .expect("a bad close is not an error");
            assert_eq!(set.ineligible[&sym("BAD")], "non_finite", "{index} {bad}");
            assert!(!set.signals.contains_key(&sym("BAD")));
            assert!((set.signals[&sym("SPY")] - 1.0).abs() < TOL);
        }
    }
}

#[test]
fn bad_close_is_reported_before_a_missing_close() {
    // R-924, D-208: NaN on 2024-08-30, no close on 2023-11-30
    let mut v = base_view();
    v.push_adj_close(&sym("BAD"), d(2024, 8, 30), f64::NAN);
    v.push_adj_close(&sym("BAD"), d(2024, 10, 31), 100.0);
    v.push_adj_close(&sym("BAD"), d(2024, 11, 29), 100.0);
    let set = combo()
        .signals(&[sym("BAD")], d(2024, 11, 29), &v)
        .expect("signals");
    assert_eq!(set.ineligible[&sym("BAD")], "non_finite");
    assert!(set.signals.is_empty());
}

#[test]
fn missing_closes_without_a_bad_close_are_insufficient_history() {
    // R-924
    let mut v = base_view();
    v.push_adj_close(&sym("BAD"), d(2024, 10, 31), 100.0);
    v.push_adj_close(&sym("BAD"), d(2024, 11, 29), 100.0);
    let set = combo()
        .signals(&[sym("BAD")], d(2024, 11, 29), &v)
        .expect("signals");
    assert_eq!(set.ineligible[&sym("BAD")], "insufficient_history");
    assert!(set.signals.is_empty());
}

#[test]
fn zero_or_negative_risk_free_close_makes_the_symbol_non_finite() {
    // R-924: BIL on 2023-11-30 at -5.0, and separately at 0.0
    for bad in [-5.0, 0.0] {
        let v = view_with_bil([bad, 100.0, 100.0, 100.0]);
        let set = combo()
            .signals(&[sym("SPY")], d(2024, 11, 29), &v)
            .expect("a bad risk-free close is not an error");
        assert_eq!(set.ineligible[&sym("SPY")], "non_finite", "{bad}");
        assert!(set.signals.is_empty());
    }
}

#[test]
fn asof_that_is_not_a_session_is_refused_despite_a_nan_close() {
    // R-924
    let mut v = view_with_bil([100.0; 4]);
    v.push_adj_close(&sym("SPY"), d(2024, 11, 29), f64::NAN);
    let err = combo()
        .signals(&[sym("SPY")], d(2024, 11, 30), &v)
        .expect_err("2024-11-30 is not a session");
    assert!(matches!(err, StrategyError::NotASession(date) if date == d(2024, 11, 30)));
}
