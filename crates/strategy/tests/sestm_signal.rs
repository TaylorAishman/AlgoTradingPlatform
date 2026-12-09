//! R-820: `sestm-v1` goes long the highest and short the lowest `sestm_score` of the signal
//! session (S167-X15, S167-X16, D-151, D-210).

use chrono::{DateTime, NaiveDate, TimeZone, Utc};
use pt_calendar::calendar::TradingCalendar;
use pt_core::types::Symbol;
use pt_core::view::{FeatureName, FeaturePoint, MemoryView};
use pt_strategy::estimate::VolParams;
use pt_strategy::registry::{ToolContext, ToolParams};
use pt_strategy::sestm_signal::{SestmSignal, ID};
use pt_strategy::strategy::Strategy;
use std::collections::BTreeSet;
use std::sync::Arc;

/// Tolerance for a signal: each is exactly -1, 0 or 1 (R-820, ST-28).
const TOL: f64 = 1e-12;

fn date(y: i32, m: u32, d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, d).expect("valid date")
}

fn at(d: u32, h: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2024, 3, d, h, 0, 0)
        .single()
        .expect("valid instant")
}

fn name(i: usize) -> Symbol {
    Symbol::new(&format!("S{i}")).expect("valid symbol")
}

fn strategy(long_short: usize) -> SestmSignal {
    let calendar = Arc::new(
        TradingCalendar::new(vec![date(2024, 3, 27), date(2024, 3, 28)]).expect("ascending"),
    );
    SestmSignal::new(&ToolContext {
        calendar,
        risk_free: Symbol::new("BIL").expect("valid symbol"),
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
        params: ToolParams {
            sestm_long_short: long_short,
            ..ToolParams::default()
        },
    })
}

fn push(v: &mut MemoryView, s: &Symbol, value: f64, period: &str, available_at: DateTime<Utc>) {
    v.push_feature(
        s,
        &FeatureName::new("sestm_score").expect("name"),
        FeaturePoint {
            value,
            period: period.to_string(),
            available_at,
        },
    );
}

/// Stocks `S0..` with the given scores of period 2024-03-28, available at noon that day.
fn scored(scores: &[f64]) -> (Vec<Symbol>, MemoryView) {
    let mut v = MemoryView::new();
    let mut u = Vec::new();
    for (i, x) in scores.iter().enumerate() {
        let s = name(i);
        push(&mut v, &s, *x, "2024-03-28", at(28, 12));
        u.push(s);
    }
    (u, v)
}

fn check(strat: &SestmSignal, scores: &[f64], want: &[f64]) {
    let (u, v) = scored(scores);
    let set = strat.signals(&u, date(2024, 3, 28), &v).expect("signals");
    assert!(set.ineligible.is_empty());
    assert_eq!(set.signals.len(), want.len());
    for (s, w) in u.iter().zip(want) {
        assert!((set.signals[s] - w).abs() < TOL, "{s:?}");
    }
}

#[test]
fn id_and_params_are_sestm_and_long_short() {
    // R-820, D-210
    let s = strategy(2);
    assert_eq!(s.id(), "sestm-v1");
    assert_eq!(ID, "sestm-v1");
    assert_eq!(s.params_canonical(), "long_short=2");
}

#[test]
fn two_highest_long_two_lowest_short_and_middle_flat() {
    // R-820, S167-X15
    check(
        &strategy(2),
        &[0.9, 0.8, 0.6, 0.5, 0.3, 0.2],
        &[1.0, 1.0, 0.0, 0.0, -1.0, -1.0],
    );
}

#[test]
fn n_is_capped_at_half_the_non_neutral_scores() {
    // R-820, S167-X16: five non-neutral scores, so N = 2 for long_short = 50
    check(
        &strategy(50),
        &[0.9, 0.8, 0.6, 0.5, 0.3, 0.2],
        &[1.0, 1.0, 0.0, 0.0, -1.0, -1.0],
    );
}

#[test]
fn one_scored_stock_gives_n_zero_and_signal_zero() {
    // R-820
    check(&strategy(2), &[0.9], &[0.0]);
}

#[test]
fn earlier_period_is_no_feature() {
    // R-820: the latest score has an earlier period than asof
    let (mut u, mut v) = scored(&[0.9, 0.8, 0.3, 0.2]);
    let old = name(9);
    push(&mut v, &old, 0.95, "2024-03-27", at(28, 12));
    u.push(old.clone());
    let set = strategy(1)
        .signals(&u, date(2024, 3, 28), &v)
        .expect("signals");
    assert_eq!(set.ineligible[&old], "no_feature");
    assert!(!set.signals.contains_key(&old));
    assert_eq!(set.signals.len(), 4);
    assert!((set.signals[&u[0]] - 1.0).abs() < TOL);
    assert!((set.signals[&u[3]] + 1.0).abs() < TOL);
}

#[test]
fn score_available_at_the_cut_is_no_feature() {
    // R-820 edge: strict cut, cut(2024-03-28) is 20:00:00Z
    let (mut u, mut v) = scored(&[0.9, 0.2]);
    let late = name(9);
    push(&mut v, &late, 0.99, "2024-03-28", at(28, 20));
    u.push(late.clone());
    let set = strategy(1)
        .signals(&u, date(2024, 3, 28), &v)
        .expect("signals");
    assert_eq!(set.ineligible[&late], "no_feature");
    assert!(!set.signals.contains_key(&late));
}

#[test]
fn stock_without_a_score_is_no_feature() {
    // R-820 edge: missing feature
    let (mut u, v) = scored(&[0.9, 0.2]);
    let none = name(9);
    u.push(none.clone());
    let set = strategy(1)
        .signals(&u, date(2024, 3, 28), &v)
        .expect("signals");
    assert_eq!(set.ineligible[&none], "no_feature");
}

#[test]
fn equal_scores_split_long_and_short_by_symbol_order() {
    // R-820, Arch 6.8 (ties by symbol order): one order, score descending then symbol
    // ascending; the first N are long and the last N short.
    check(&strategy(2), &[0.6, 0.6, 0.6, 0.6], &[1.0, 1.0, -1.0, -1.0]);
}

#[test]
fn nan_score_is_no_feature_and_not_ranked() {
    // R-820 (edge case: NaN feature treated as missing)
    let (mut u, mut v) = scored(&[0.9, 0.8, 0.3, 0.2]);
    let bad = name(9);
    push(&mut v, &bad, f64::NAN, "2024-03-28", at(28, 12));
    u.push(bad.clone());
    let set = strategy(2)
        .signals(&u, date(2024, 3, 28), &v)
        .expect("signals");
    assert_eq!(set.ineligible[&bad], "no_feature");
    assert!(!set.signals.contains_key(&bad));
    assert_eq!(set.signals.len(), 4);
    let want = [1.0, 1.0, -1.0, -1.0];
    for (s, w) in u.iter().zip(want) {
        assert!((set.signals[s] - w).abs() < TOL, "{s:?}");
    }
}
