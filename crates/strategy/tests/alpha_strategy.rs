//! R-817: each `alpha101-*` tool signals the demeaned, unit-gross values over stocks only (S149-D22, S149-C11, S149-I06, D-148).

use chrono::NaiveDate;
use pt_calendar::calendar::TradingCalendar;
use pt_core::types::Symbol;
use pt_core::view::{AdjBar, MemoryView};
use pt_strategy::alphas::Alpha;
use pt_strategy::error::StrategyError;
use pt_strategy::estimate::VolParams;
use pt_strategy::registry::{ToolContext, ToolParams};
use pt_strategy::strategy::Strategy;
use std::collections::BTreeSet;
use std::sync::Arc;

/// ST-28: the expected signals are 0, +-0.5 or +-1 up to one division; 1e-12 is the tightest sensible bound.
const TOL: f64 = 1e-12;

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
    let calendar = Arc::new(TradingCalendar::new(vec![d(2024, 2, 29), asof()]).expect("ascending"));
    ToolContext {
        calendar,
        risk_free: sym("BIL"),
        tsmom_lookbacks: vec![6],
        etfs: BTreeSet::new(),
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

fn alpha() -> Alpha {
    Alpha::new("alpha101-101-v1", &ctx()).expect("alpha101-101-v1 builds")
}

fn bar(date: NaiveDate, open: f64, high: f64, low: f64, close: f64) -> AdjBar {
    AdjBar {
        date,
        open,
        high,
        low,
        close,
        volume: 1.0,
    }
}

/// Pushes one bar on `date` that gives alpha 101 the value (close - open) / (range + 0.001).
fn push(v: &mut MemoryView, s: &str, date: NaiveDate, open: f64, high: f64, low: f64, close: f64) {
    v.push_adj_bar(&sym(s), bar(date, open, high, low, close));
}

fn universe(names: &[&str]) -> Vec<Symbol> {
    names.iter().map(|s| sym(s)).collect()
}

#[test]
fn id_and_params_are_the_tool_id_and_empty() {
    // R-817
    let a = alpha();
    assert_eq!(a.id(), "alpha101-101-v1");
    assert_eq!(a.params_canonical(), "");
}

#[test]
fn unknown_alpha_id_is_invalid() {
    // R-817
    let err = Alpha::new("alpha101-001-v1", &ctx()).err();
    assert!(matches!(err, Some(StrategyError::Invalid(_))), "{err:?}");
}

#[test]
fn values_a_third_zero_minus_a_third_signal_half_zero_minus_half() {
    // R-817, S149-D22, S149-C11: values 1/3.001, 0, -1/3.001
    let mut v = MemoryView::new();
    push(&mut v, "A", asof(), 10.0, 13.0, 10.0, 11.0);
    push(&mut v, "B", asof(), 10.0, 11.0, 10.0, 10.0);
    push(&mut v, "C", asof(), 11.0, 13.0, 10.0, 10.0);
    let set = alpha()
        .signals(&universe(&["A", "B", "C"]), asof(), &v)
        .expect("signals");
    assert_eq!(set.asof, asof());
    assert!(set.ineligible.is_empty(), "{:?}", set.ineligible);
    assert_eq!(set.signals.len(), 3);
    assert!((set.signals[&sym("A")] - 0.5).abs() < TOL);
    assert!(set.signals[&sym("B")].abs() < TOL);
    assert!((set.signals[&sym("C")] + 0.5).abs() < TOL);
}

#[test]
fn flat_bar_has_value_zero_and_is_ranked() {
    // R-817: high == low and close == open gives value 0, and the stock is ranked
    let mut v = MemoryView::new();
    push(&mut v, "A", asof(), 10.0, 13.0, 10.0, 11.0);
    push(&mut v, "B", asof(), 10.0, 10.0, 10.0, 10.0);
    push(&mut v, "C", asof(), 11.0, 13.0, 10.0, 10.0);
    let set = alpha()
        .signals(&universe(&["A", "B", "C"]), asof(), &v)
        .expect("signals");
    assert!(set.ineligible.is_empty(), "{:?}", set.ineligible);
    assert!((set.signals[&sym("A")] - 0.5).abs() < TOL);
    assert!(set.signals[&sym("B")].abs() < TOL);
    assert!((set.signals[&sym("C")] + 0.5).abs() < TOL);
}

#[test]
fn stock_without_a_bar_on_asof_is_insufficient_history() {
    // R-817
    let mut v = MemoryView::new();
    push(&mut v, "A", asof(), 10.0, 13.0, 10.0, 11.0);
    push(&mut v, "B", asof(), 11.0, 13.0, 10.0, 10.0);
    push(&mut v, "C", d(2024, 2, 29), 10.0, 13.0, 10.0, 11.0);
    let set = alpha()
        .signals(&universe(&["A", "B", "C"]), asof(), &v)
        .expect("signals");
    assert_eq!(
        set.ineligible.get(&sym("C")).map(String::as_str),
        Some("insufficient_history")
    );
    assert!(!set.signals.contains_key(&sym("C")));
    assert!((set.signals[&sym("A")] - 0.5).abs() < TOL);
    assert!((set.signals[&sym("B")] + 0.5).abs() < TOL);
}

#[test]
fn one_eligible_stock_signals_zero() {
    // R-817
    let mut v = MemoryView::new();
    push(&mut v, "A", asof(), 10.0, 13.0, 10.0, 11.0);
    let set = alpha()
        .signals(&universe(&["A"]), asof(), &v)
        .expect("signals");
    assert_eq!(set.signals.len(), 1);
    assert!(set.signals[&sym("A")].abs() < TOL);
}

#[test]
fn negative_thousandth_range_is_non_finite_and_not_signalled() {
    // R-817: high - low = -0.001 makes the alpha 101 divisor zero; 0 / 0 is NaN
    let mut v = MemoryView::new();
    push(&mut v, "A", asof(), 10.0, 13.0, 10.0, 11.0);
    push(&mut v, "B", asof(), 11.0, 13.0, 10.0, 10.0);
    push(&mut v, "C", asof(), 0.0, 0.0, 0.001, 0.0);
    let set = alpha()
        .signals(&universe(&["A", "B", "C"]), asof(), &v)
        .expect("signals");
    assert_eq!(
        set.ineligible.get(&sym("C")).map(String::as_str),
        Some("non_finite")
    );
    assert!(!set.signals.contains_key(&sym("C")));
    assert!((set.signals[&sym("A")] - 0.5).abs() < TOL);
    assert!((set.signals[&sym("B")] + 0.5).abs() < TOL);
}
