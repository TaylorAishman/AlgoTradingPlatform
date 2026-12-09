//! R-807: `sma10-v1` signals 1 above the mean of the latest close and the nine prior month-ends.

use chrono::NaiveDate;
use pt_calendar::calendar::TradingCalendar;
use pt_core::types::Symbol;
use pt_core::view::MemoryView;
use pt_strategy::error::StrategyError;
use pt_strategy::estimate::VolParams;
use pt_strategy::registry::{ToolContext, ToolParams};
use pt_strategy::sma::{Sma10, ID};
use pt_strategy::strategy::Strategy;
use std::collections::BTreeSet;
use std::sync::Arc;

/// Tolerance for the signal: it is exactly 0 or 1 (R-807, ST-28).
const TOL: f64 = 1e-12;

fn d(y: i32, m: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, day).expect("valid date")
}

fn sym(s: &str) -> Symbol {
    Symbol::new(s).expect("valid symbol")
}

/// The ten month-end sessions, oldest first; the last is the signal date.
fn month_ends() -> [NaiveDate; 10] {
    [
        d(2024, 2, 29),
        d(2024, 3, 29),
        d(2024, 4, 30),
        d(2024, 5, 31),
        d(2024, 6, 28),
        d(2024, 7, 31),
        d(2024, 8, 30),
        d(2024, 9, 30),
        d(2024, 10, 31),
        d(2024, 11, 29),
    ]
}

fn sma() -> Sma10 {
    let calendar = Arc::new(TradingCalendar::new(month_ends().to_vec()).expect("ascending"));
    Sma10::new(&ToolContext {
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

/// A view where SPY closes at 100 on the nine prior month-ends (those
/// from `skip` on) and at `latest` on the signal date.
fn view(latest: f64, skip: usize) -> MemoryView {
    let mut v = MemoryView::new();
    for date in &month_ends()[skip..9] {
        v.push_adj_close(&sym("SPY"), *date, 100.0);
    }
    v.push_adj_close(&sym("SPY"), d(2024, 11, 29), latest);
    v
}

#[test]
fn id_and_params_are_sma10_and_ten_months() {
    // R-807
    assert_eq!(sma().id(), "sma10-v1");
    assert_eq!(ID, "sma10-v1");
    assert_eq!(sma().params_canonical(), "months=10");
}

#[test]
fn latest_close_above_the_mean_signals_one() {
    // R-807, S13-F03, D-143: nine at 100 and 110 give SMA 101.
    let set = sma()
        .signals(&[sym("SPY")], d(2024, 11, 29), &view(110.0, 0))
        .expect("signals");
    assert!((set.signals[&sym("SPY")] - 1.0).abs() < TOL);
    assert!(set.ineligible.is_empty());
}

#[test]
fn latest_close_equal_to_the_mean_signals_zero() {
    // R-807, S13-F04, D-143: equality is cash.
    let set = sma()
        .signals(&[sym("SPY")], d(2024, 11, 29), &view(100.0, 0))
        .expect("signals");
    assert!(set.signals[&sym("SPY")].abs() < TOL);
}

#[test]
fn latest_close_below_the_mean_signals_zero() {
    // R-807, S13-F04
    let set = sma()
        .signals(&[sym("SPY")], d(2024, 11, 29), &view(90.0, 0))
        .expect("signals");
    assert!(set.signals[&sym("SPY")].abs() < TOL);
}

#[test]
fn eight_prior_month_ends_is_insufficient_history() {
    // R-807
    let set = sma()
        .signals(&[sym("SPY")], d(2024, 11, 29), &view(110.0, 1))
        .expect("a missing month-end is not an error");
    assert_eq!(set.ineligible[&sym("SPY")], "insufficient_history");
    assert!(!set.signals.contains_key(&sym("SPY")));
}

#[test]
fn asof_that_is_not_a_session_is_refused() {
    // R-807
    let err = sma()
        .signals(&[sym("SPY")], d(2024, 11, 30), &view(110.0, 0))
        .expect_err("2024-11-30 is not a session");
    assert!(matches!(err, StrategyError::NotASession(date) if date == d(2024, 11, 30)));
}

#[test]
fn empty_universe_gives_empty_maps() {
    // R-807 (Edge cases R-806 to R-809)
    let set = sma()
        .signals(&[], d(2024, 11, 29), &view(110.0, 0))
        .expect("an empty universe is not an error");
    assert!(set.signals.is_empty());
    assert!(set.ineligible.is_empty());
}

#[test]
fn nan_or_infinite_latest_close_makes_the_symbol_non_finite() {
    // R-807 (Edge cases R-806 to R-809: non-finite close)
    for latest in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let set = sma()
            .signals(&[sym("SPY")], d(2024, 11, 29), &view(latest, 0))
            .expect("a non-finite close is not an error");
        assert_eq!(set.ineligible[&sym("SPY")], "non_finite");
        assert!(!set.signals.contains_key(&sym("SPY")));
    }
}

#[test]
fn nan_or_infinite_prior_month_end_close_makes_the_symbol_non_finite() {
    // R-807 (Edge cases R-806 to R-809: non-finite close)
    for close in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let mut v = view(110.0, 0);
        v.push_adj_close(&sym("SPY"), d(2024, 2, 29), close);
        v.push_adj_close(&sym("QQQ"), d(2024, 11, 29), 110.0);
        for date in &month_ends()[..9] {
            v.push_adj_close(&sym("QQQ"), *date, 100.0);
        }
        let set = sma()
            .signals(&[sym("QQQ"), sym("SPY")], d(2024, 11, 29), &v)
            .expect("a non-finite close is not an error");
        assert_eq!(set.ineligible[&sym("SPY")], "non_finite");
        assert!(!set.signals.contains_key(&sym("SPY")));
        assert!((set.signals[&sym("QQQ")] - 1.0).abs() < TOL);
    }
}

#[test]
fn unequal_prior_month_ends_weigh_the_latest_close_as_one_of_ten() {
    // R-807, D-143: priors 91 to 99 (sum 855). The SMA is (P_0 + 855) / 10, so 90 gives
    // 94.5 and signal 0 (a mean of the priors over ten, 85.5, would give 1); 95 equals
    // its SMA of 95 and gives 0; 96 gives SMA 95.1 and signal 1.
    let mut base = MemoryView::new();
    let mut close = 91.0;
    for date in &month_ends()[..9] {
        base.push_adj_close(&sym("SPY"), *date, close);
        close += 1.0;
    }
    for (latest, expected) in [(90.0, 0.0), (95.0, 0.0), (96.0, 1.0)] {
        let mut v = base.clone();
        v.push_adj_close(&sym("SPY"), d(2024, 11, 29), latest);
        let set = sma()
            .signals(&[sym("SPY")], d(2024, 11, 29), &v)
            .expect("signals");
        let signal: f64 = set.signals[&sym("SPY")];
        assert!((signal - expected).abs() < TOL, "latest {latest}");
    }
}
