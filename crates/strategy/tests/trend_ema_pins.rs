//! R-926: `trend-ema-v1` refuses `trend_ema_months = 0` before the session check and
//! signals 0 only for a latest close equal to the reference (D-216).

use chrono::NaiveDate;
use pt_calendar::calendar::TradingCalendar;
use pt_core::signal::SignalSet;
use pt_core::types::Symbol;
use pt_core::view::MemoryView;
use pt_strategy::error::StrategyError;
use pt_strategy::estimate::VolParams;
use pt_strategy::registry::{ToolContext, ToolParams};
use pt_strategy::strategy::Strategy;
use pt_strategy::trend_ema::TrendEma;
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

fn strategy(months: u32) -> TrendEma {
    let ctx = ToolContext {
        calendar: Arc::new(
            TradingCalendar::new(vec![
                d(2024, 1, 31),
                d(2024, 2, 29),
                d(2024, 3, 28),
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
        params: ToolParams {
            trend_ema_alpha: 0.5,
            trend_ema_months: months,
            ..ToolParams::default()
        },
    };
    TrendEma::new(&ctx)
}

/// Symbol "A" with p_1 = 100, p_2 = 90, p_3 = 120 and latest close `p0`; ref = 100.
fn run(p0: f64) -> SignalSet {
    let a = sym("A");
    let mut v = MemoryView::new();
    v.push_adj_close(&a, d(2024, 4, 30), p0);
    v.push_adj_close(&a, d(2024, 3, 28), 100.0);
    v.push_adj_close(&a, d(2024, 2, 29), 90.0);
    v.push_adj_close(&a, d(2024, 1, 31), 120.0);
    strategy(3)
        .signals(&[a], d(2024, 4, 30), &v)
        .expect("signals at a session")
}

fn assert_signal(set: &SignalSet, expected: f64) {
    let got = set.signals[&sym("A")];
    assert!((got - expected).abs() <= TOL, "{got} vs {expected}");
    assert!(set.ineligible.is_empty());
}

#[test]
fn zero_months_is_invalid_at_a_session() {
    // R-926
    let r = strategy(0).signals(&[sym("A")], d(2024, 4, 30), &MemoryView::new());
    assert!(matches!(r, Err(StrategyError::Invalid(_))), "{r:?}");
}

#[test]
fn zero_months_is_invalid_before_not_a_session() {
    // R-926: 2024-04-29 is not a session
    let r = strategy(0).signals(&[sym("A")], d(2024, 4, 29), &MemoryView::new());
    assert!(matches!(r, Err(StrategyError::Invalid(_))), "{r:?}");
}

#[test]
fn latest_close_equal_to_reference_signals_zero() {
    // R-926: ref = 87.5 / 0.875 = 100
    assert_signal(&run(100.0), 0.0);
}

#[test]
fn latest_close_one_ulp_above_reference_signals_long() {
    // R-926
    assert_signal(&run(100.00000000000001), 1.0);
}

#[test]
fn latest_close_one_ulp_below_reference_signals_short() {
    // R-926
    assert_signal(&run(99.99999999999999), -1.0);
}
