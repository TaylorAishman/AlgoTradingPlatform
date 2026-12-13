//! R-938: pins of `lazy-prices-v1` the first tests do not reach (D-229, S165-X03, S165-X04).

use chrono::{DateTime, NaiveDate, TimeZone, Utc};
use pt_calendar::calendar::TradingCalendar;
use pt_core::types::Symbol;
use pt_core::view::{FeatureName, FeaturePoint, MemoryView};
use pt_strategy::error::StrategyError;
use pt_strategy::estimate::VolParams;
use pt_strategy::lazy::LazyPrices;
use pt_strategy::registry::{ToolContext, ToolParams};
use pt_strategy::strategy::Strategy;
use std::collections::BTreeSet;
use std::sync::Arc;

/// Tolerance for a signal: each is exactly -1, 0 or 1 (R-938).
const TOL: f64 = 1e-9;

fn date(y: i32, m: u32, d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, d).expect("valid date")
}

fn at(y: i32, m: u32, d: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(y, m, d, 12, 0, 0)
        .single()
        .expect("valid instant")
}

fn sym(s: &str) -> Symbol {
    Symbol::new(s).expect("valid symbol")
}

fn name(i: usize) -> Symbol {
    sym(&format!("S{i:02}"))
}

fn lazy(financial: &[Symbol]) -> LazyPrices {
    let calendar = Arc::new(
        TradingCalendar::new(vec![
            date(2023, 12, 29),
            date(2024, 1, 2),
            date(2024, 3, 27),
            date(2024, 3, 28),
            date(2024, 4, 1),
        ])
        .expect("ascending"),
    );
    LazyPrices::new(&ToolContext {
        calendar,
        risk_free: sym("BIL"),
        tsmom_lookbacks: vec![6],
        etfs: BTreeSet::new(),
        stocks: BTreeSet::new(),
        financial: financial.iter().cloned().collect(),
        vol: VolParams {
            com_days: 60.0,
            annualization: 261.0,
            min_obs: 2,
            max_obs: 100,
        },
        params: ToolParams::default(),
    })
}

fn push(v: &mut MemoryView, s: &Symbol, value: f64, available_at: DateTime<Utc>) {
    v.push_feature(
        s,
        &FeatureName::new("sim_cosine").expect("name"),
        FeaturePoint {
            value,
            period: "0000000000-24-000001".to_string(),
            available_at,
        },
    );
}

/// Ten stocks `S00..S09` with `sim_cosine` 0.90 to 0.99, released in January to March 2024.
fn ten() -> (Vec<Symbol>, MemoryView) {
    let mut v = MemoryView::new();
    let mut u = Vec::new();
    for i in 0..10 {
        let s = name(i);
        let month = 1 + u32::try_from(i).expect("small") % 3;
        let value = 0.90 + f64::from(u32::try_from(i).expect("small")) / 100.0;
        push(&mut v, &s, value, at(2024, month, 15));
        u.push(s);
    }
    (u, v)
}

#[test]
fn last_session_of_the_calendar_is_invalid() {
    // R-938 (1), D-229
    let (u, v) = ten();
    let r = lazy(&[]).signals(&u, date(2024, 4, 1), &v);
    assert!(matches!(r, Err(StrategyError::Invalid(_))), "{r:?}");
}

#[test]
fn asof_that_is_not_a_session_is_reported_first() {
    // R-938 (2), D-229
    let (u, v) = ten();
    for d in [date(2024, 3, 30), date(2024, 4, 2)] {
        let r = lazy(&[]).signals(&u, d, &v);
        assert!(
            matches!(r, Err(StrategyError::NotASession(x)) if x == d),
            "{r:?}"
        );
    }
}

#[test]
fn financial_stock_is_ranked() {
    // R-938 (3), D-229
    let (u, v) = ten();
    let set = lazy(&[name(9)])
        .signals(&u, date(2024, 3, 28), &v)
        .expect("signals");
    assert!(set.ineligible.is_empty());
    assert_eq!(set.signals.len(), 10);
    for (i, s) in u.iter().enumerate() {
        let want = match i {
            0 | 1 => -1.0,
            8 | 9 => 1.0,
            _ => 0.0,
        };
        assert!((set.signals[s] - want).abs() < TOL, "{s:?}");
    }
}

#[test]
fn non_finite_value_is_no_feature_before_the_window_is_tested() {
    // R-938 (4), D-229
    let (mut u, mut v) = ten();
    let pos = name(10);
    let neg = name(11);
    let nan = name(12);
    push(&mut v, &pos, f64::INFINITY, at(2024, 2, 1));
    push(&mut v, &neg, f64::NEG_INFINITY, at(2024, 2, 1));
    push(&mut v, &nan, f64::NAN, at(2023, 6, 1));
    u.extend([pos.clone(), neg.clone(), nan.clone()]);
    let set = lazy(&[])
        .signals(&u, date(2024, 3, 28), &v)
        .expect("signals");
    assert_eq!(set.ineligible.len(), 3);
    for s in [&pos, &neg, &nan] {
        assert_eq!(set.ineligible[s], "no_feature", "{s:?}");
        assert!(!set.signals.contains_key(s));
    }
    assert_eq!(set.signals.len(), 10);
}

#[test]
fn empty_universe_is_ok_and_empty() {
    // R-938 (5)
    let v = MemoryView::new();
    let set = lazy(&[])
        .signals(&[], date(2024, 3, 28), &v)
        .expect("signals");
    assert!(set.signals.is_empty());
    assert!(set.ineligible.is_empty());
}

#[test]
fn four_eligible_stocks_beside_one_no_feature_signal_zero() {
    // R-938 (6), R-819 "fewer than 5" counts eligible stocks
    let mut v = MemoryView::new();
    let mut u = Vec::new();
    for (i, value) in [0.90, 0.91, 0.92, 0.93].into_iter().enumerate() {
        let s = name(i);
        push(&mut v, &s, value, at(2024, 2, 1));
        u.push(s);
    }
    let none = name(4);
    u.push(none.clone());
    let set = lazy(&[])
        .signals(&u, date(2024, 3, 28), &v)
        .expect("signals");
    assert_eq!(set.signals.len(), 4);
    for s in &u[..4] {
        assert!(set.signals[s].abs() < TOL, "{s:?}");
    }
    assert_eq!(set.ineligible[&none], "no_feature");
    assert_eq!(set.ineligible.len(), 1);
}
