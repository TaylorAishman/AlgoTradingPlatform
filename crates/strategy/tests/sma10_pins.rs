//! R-925: `sma10-v1` uses zero and negative closes as numbers and reports a missing close before a non-finite one.

use chrono::NaiveDate;
use pt_calendar::calendar::TradingCalendar;
use pt_core::types::Symbol;
use pt_core::view::MemoryView;
use pt_strategy::error::StrategyError;
use pt_strategy::estimate::VolParams;
use pt_strategy::registry::{ToolContext, ToolParams};
use pt_strategy::sma::Sma10;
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

/// SPY at 100 on the prior month-ends from index `skip` on, except `first`
/// on 2024-02-29 when `skip` is 0, and `latest` on the signal date.
fn view_first(first: f64, latest: f64) -> MemoryView {
    let mut v = MemoryView::new();
    v.push_adj_close(&sym("SPY"), month_ends()[0], first);
    for date in &month_ends()[1..9] {
        v.push_adj_close(&sym("SPY"), *date, 100.0);
    }
    v.push_adj_close(&sym("SPY"), d(2024, 11, 29), latest);
    v
}

fn signal_for(v: &MemoryView) -> f64 {
    let set = sma()
        .signals(&[sym("SPY")], d(2024, 11, 29), v)
        .expect("signals");
    assert!(set.ineligible.is_empty());
    set.signals[&sym("SPY")]
}

#[test]
fn zero_latest_close_signals_zero_without_a_reason() {
    // R-925, D-209
    assert!(signal_for(&view(0.0, 0)).abs() < TOL);
}

#[test]
fn negative_latest_close_signals_zero() {
    // R-925
    assert!(signal_for(&view(-10.0, 0)).abs() < TOL);
}

#[test]
fn zero_prior_close_is_a_number_in_the_mean() {
    // R-925: SMA = (100 + 800 + 0) / 10 = 90, latest 100 is above
    assert!((signal_for(&view_first(0.0, 100.0)) - 1.0).abs() < TOL);
}

#[test]
fn negative_prior_close_is_a_number_in_the_mean() {
    // R-925: SMA = (100 + 800 - 50) / 10 = 85, latest 100 is above
    assert!((signal_for(&view_first(-50.0, 100.0)) - 1.0).abs() < TOL);
}

#[test]
fn missing_close_is_reported_before_a_nan_latest_close() {
    // R-925, D-209
    let set = sma()
        .signals(&[sym("SPY")], d(2024, 11, 29), &view(f64::NAN, 1))
        .expect("signals");
    assert_eq!(set.ineligible[&sym("SPY")], "insufficient_history");
    assert!(set.signals.is_empty());
}

#[test]
fn missing_close_is_reported_before_a_nan_prior_close() {
    // R-925: no close on 2024-02-29, NaN on 2024-03-29, latest 110
    let mut v = MemoryView::new();
    v.push_adj_close(&sym("SPY"), month_ends()[1], f64::NAN);
    for date in &month_ends()[2..9] {
        v.push_adj_close(&sym("SPY"), *date, 100.0);
    }
    v.push_adj_close(&sym("SPY"), d(2024, 11, 29), 110.0);
    let set = sma()
        .signals(&[sym("SPY")], d(2024, 11, 29), &v)
        .expect("signals");
    assert_eq!(set.ineligible[&sym("SPY")], "insufficient_history");
    assert!(set.signals.is_empty());
}

#[test]
fn asof_that_is_not_a_session_is_refused_despite_a_nan_close() {
    // R-925
    let err = sma()
        .signals(&[sym("SPY")], d(2024, 11, 30), &view(f64::NAN, 0))
        .expect_err("2024-11-30 is not a session");
    assert!(matches!(err, StrategyError::NotASession(date) if date == d(2024, 11, 30)));
}
