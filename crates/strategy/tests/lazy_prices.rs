//! R-819: `lazy-prices-v1` signals the quintiles of `sim_cosine` among stocks whose report was
//! released in the three months before the trade month (S165-X03, S165-X04, S165-X05,
//! S165-D11, S165-R40, D-150).

use chrono::{DateTime, NaiveDate, TimeZone, Utc};
use pt_calendar::calendar::TradingCalendar;
use pt_core::types::Symbol;
use pt_core::view::{FeatureName, FeaturePoint, MemoryView};
use pt_strategy::estimate::VolParams;
use pt_strategy::lazy::{LazyPrices, ID};
use pt_strategy::registry::{ToolContext, ToolParams};
use pt_strategy::strategy::Strategy;
use std::collections::BTreeSet;
use std::sync::Arc;

/// Tolerance for a signal: each is exactly -1, 0 or 1 (R-819, ST-28).
const TOL: f64 = 1e-12;

fn date(y: i32, m: u32, d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, d).expect("valid date")
}

fn at(y: i32, m: u32, d: u32, h: u32, min: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(y, m, d, h, min, 0)
        .single()
        .expect("valid instant")
}

fn sym(s: &str) -> Symbol {
    Symbol::new(s).expect("valid symbol")
}

fn name(i: usize) -> Symbol {
    sym(&format!("S{i:02}"))
}

fn lazy() -> LazyPrices {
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
        let month = 1 + (i as u32) % 3;
        push(
            &mut v,
            &s,
            0.90 + (i as f64) / 100.0,
            at(2024, month, 15, 12, 0),
        );
        u.push(s);
    }
    (u, v)
}

#[test]
fn id_and_params_are_lazy_prices_and_empty() {
    // R-819, D-210
    let l = lazy();
    assert_eq!(l.id(), "lazy-prices-v1");
    assert_eq!(ID, "lazy-prices-v1");
    assert_eq!(l.params_canonical(), "");
}

#[test]
fn top_two_of_ten_signal_one_and_bottom_two_signal_minus_one() {
    // R-819, S165-D11, S165-R40
    let (u, v) = ten();
    let set = lazy().signals(&u, date(2024, 3, 28), &v).expect("signals");
    assert_eq!(set.signals.len(), 10);
    assert!(set.ineligible.is_empty());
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
fn report_released_before_the_window_is_not_in_window() {
    // R-819 edge: released 2023-12-29 at asof 2024-03-28 (window January to March).
    let (mut u, mut v) = ten();
    let old = name(10);
    push(&mut v, &old, 0.999, at(2023, 12, 29, 12, 0));
    u.push(old.clone());
    let set = lazy().signals(&u, date(2024, 3, 28), &v).expect("signals");
    assert_eq!(set.ineligible[&old], "not_in_window");
    assert!(!set.signals.contains_key(&old));
    assert_eq!(set.signals.len(), 10);
    assert!((set.signals[&name(9)] - 1.0).abs() < TOL);
    assert!((set.signals[&name(8)] - 1.0).abs() < TOL);
}

#[test]
fn report_released_after_the_cut_is_no_feature() {
    // R-819 edge: released 2024-03-28 after 20:00:00Z (cut of 2024-03-28).
    let (mut u, mut v) = ten();
    let late = name(10);
    push(&mut v, &late, 0.999, at(2024, 3, 28, 20, 0));
    u.push(late.clone());
    let set = lazy().signals(&u, date(2024, 3, 28), &v).expect("signals");
    assert_eq!(set.ineligible[&late], "no_feature");
    assert!(!set.signals.contains_key(&late));
    assert_eq!(set.signals.len(), 10);
}
