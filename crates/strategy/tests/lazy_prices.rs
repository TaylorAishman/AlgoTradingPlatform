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

#[test]
fn report_released_a_minute_before_the_cut_is_eligible() {
    // R-819 edge: strict cut; 19:59:00Z is before 20:00:00Z.
    let (mut u, mut v) = ten();
    let s = name(10);
    push(&mut v, &s, 0.999, at(2024, 3, 28, 19, 59));
    u.push(s.clone());
    let set = lazy().signals(&u, date(2024, 3, 28), &v).expect("signals");
    assert!(!set.ineligible.contains_key(&s));
    assert_eq!(set.signals.len(), 11);
    assert!((set.signals[&s] - 1.0).abs() < TOL);
}

#[test]
fn trade_month_is_that_of_the_next_session() {
    // R-819 edge: asof 2024-03-27, next session 2024-03-28 is in March, so the window is
    // December 2023 to February 2024: a March report is `not_in_window`, a December one eligible.
    let mut v = MemoryView::new();
    let mut u = Vec::new();
    for i in 0..10 {
        let s = name(i);
        push(
            &mut v,
            &s,
            0.90 + (i as f64) / 100.0,
            at(2023, 12, 15, 12, 0),
        );
        u.push(s);
    }
    let march = name(10);
    push(&mut v, &march, 0.999, at(2024, 3, 10, 12, 0));
    u.push(march.clone());
    let set = lazy().signals(&u, date(2024, 3, 27), &v).expect("signals");
    assert_eq!(set.ineligible[&march], "not_in_window");
    assert_eq!(set.signals.len(), 10);
    assert!((set.signals[&name(0)] + 1.0).abs() < TOL);
    assert!((set.signals[&name(1)] + 1.0).abs() < TOL);
    assert!((set.signals[&name(8)] - 1.0).abs() < TOL);
    assert!((set.signals[&name(9)] - 1.0).abs() < TOL);
}

#[test]
fn window_wraps_the_year_when_the_trade_month_is_january() {
    // R-819 (D-150: T-1, T-2, T-3): asof 2023-12-29, next session 2024-01-02, window is
    // October to December 2023; a September report is `not_in_window`.
    let mut v = MemoryView::new();
    let mut u = Vec::new();
    for i in 0..10 {
        let s = name(i);
        let month = 10 + (i as u32) % 3;
        push(
            &mut v,
            &s,
            0.90 + (i as f64) / 100.0,
            at(2023, month, 10, 12, 0),
        );
        u.push(s);
    }
    let sep = name(10);
    push(&mut v, &sep, 0.999, at(2023, 9, 29, 12, 0));
    u.push(sep.clone());
    let set = lazy().signals(&u, date(2023, 12, 29), &v).expect("signals");
    assert_eq!(set.ineligible[&sep], "not_in_window");
    assert_eq!(set.signals.len(), 10);
    assert!((set.signals[&name(9)] - 1.0).abs() < TOL);
}

#[test]
fn month_of_release_is_the_new_york_month() {
    // R-819 edge: month window. 2024-01-01T03:00:00Z is 2023-12-31 in New York (outside the
    // window); 2024-01-01T05:00:00Z is 2024-01-01 00:00 there (inside).
    let (mut u, mut v) = ten();
    let before = name(10);
    let after = name(11);
    push(&mut v, &before, 0.999, at(2024, 1, 1, 3, 0));
    push(&mut v, &after, 0.001, at(2024, 1, 1, 5, 0));
    u.push(before.clone());
    u.push(after.clone());
    let set = lazy().signals(&u, date(2024, 3, 28), &v).expect("signals");
    assert_eq!(set.ineligible[&before], "not_in_window");
    assert!(!set.ineligible.contains_key(&after));
    assert_eq!(set.signals.len(), 11);
    assert!((set.signals[&after] + 1.0).abs() < TOL);
}

#[test]
fn ranking_ignores_stocks_outside_the_window() {
    // R-819: quintiles are over eligible stocks only. Four eligible stocks give 0 even
    // though a fifth stock has a value.
    let mut v = MemoryView::new();
    let mut u = Vec::new();
    for i in 0..4 {
        let s = name(i);
        push(&mut v, &s, 0.90 + (i as f64) / 100.0, at(2024, 2, 1, 12, 0));
        u.push(s);
    }
    let old = name(4);
    push(&mut v, &old, 0.99, at(2023, 6, 1, 12, 0));
    u.push(old.clone());
    let set = lazy().signals(&u, date(2024, 3, 28), &v).expect("signals");
    assert_eq!(set.signals.len(), 4);
    for i in 0..4 {
        assert!(set.signals[&name(i)].abs() < TOL);
    }
    assert_eq!(set.ineligible[&old], "not_in_window");
}

#[test]
fn stock_without_a_feature_is_no_feature() {
    // R-819 (edge case: no feature)
    let (mut u, v) = ten();
    let none = name(10);
    u.push(none.clone());
    let set = lazy().signals(&u, date(2024, 3, 28), &v).expect("signals");
    assert_eq!(set.ineligible[&none], "no_feature");
    assert_eq!(set.signals.len(), 10);
}

#[test]
fn nan_feature_is_treated_as_missing() {
    // R-819 (edge case: NaN feature treated as missing)
    let (mut u, mut v) = ten();
    let bad = name(10);
    push(&mut v, &bad, f64::NAN, at(2024, 2, 1, 12, 0));
    u.push(bad.clone());
    let set = lazy().signals(&u, date(2024, 3, 28), &v).expect("signals");
    assert_eq!(set.ineligible[&bad], "no_feature");
    assert!(!set.signals.contains_key(&bad));
    assert_eq!(set.signals.len(), 10);
}

#[test]
fn four_eligible_stocks_all_signal_zero() {
    // R-819 (edge case: 4 stocks)
    let mut v = MemoryView::new();
    let mut u = Vec::new();
    for i in 0..4 {
        let s = name(i);
        push(&mut v, &s, 0.90 + (i as f64) / 100.0, at(2024, 2, 1, 12, 0));
        u.push(s);
    }
    let set = lazy().signals(&u, date(2024, 3, 28), &v).expect("signals");
    assert_eq!(set.signals.len(), 4);
    for s in &u {
        assert!(set.signals[s].abs() < TOL);
    }
}

#[test]
fn five_eligible_stocks_form_quintiles() {
    // R-819 (edge case: 5 stocks): five eligible stocks are enough; one per quintile.
    let mut v = MemoryView::new();
    let mut u = Vec::new();
    for i in 0..5u32 {
        let s = name(usize::try_from(i).expect("small index"));
        push(
            &mut v,
            &s,
            0.90 + f64::from(i) / 100.0,
            at(2024, 2, 1, 12, 0),
        );
        u.push(s);
    }
    let set = lazy().signals(&u, date(2024, 3, 28), &v).expect("signals");
    assert_eq!(set.signals.len(), 5);
    let want = [-1.0, 0.0, 0.0, 0.0, 1.0];
    for (s, w) in u.iter().zip(want) {
        assert!((set.signals[s] - w).abs() < TOL, "{s:?}");
    }
}

#[test]
fn equal_values_share_a_quintile_by_mean_rank() {
    // R-819 (edge case: ties). Ranks 8 and 9 tie at 8.5, quintile 5 for both (rank 8 alone
    // would be 4); ranks 2 and 3 tie at 2.5, quintile 2 for both (rank 2 alone would be 1).
    let vals = [0.01, 0.02, 0.02, 0.04, 0.05, 0.06, 0.07, 0.08, 0.08, 0.10];
    let mut v = MemoryView::new();
    let mut u = Vec::new();
    for (i, x) in vals.iter().enumerate() {
        let s = name(i);
        push(&mut v, &s, *x, at(2024, 2, 1, 12, 0));
        u.push(s);
    }
    let set = lazy().signals(&u, date(2024, 3, 28), &v).expect("signals");
    let want = [-1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0];
    for (i, w) in want.iter().enumerate() {
        assert!((set.signals[&name(i)] - w).abs() < TOL, "stock {i}");
    }
}
