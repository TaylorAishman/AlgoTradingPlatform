//! R-939: pins of `sestm-v1` the first tests do not reach (D-230).

use chrono::{DateTime, NaiveDate, TimeZone, Utc};
use pt_calendar::calendar::TradingCalendar;
use pt_core::signal::SignalSet;
use pt_core::types::Symbol;
use pt_core::view::{FeatureName, FeaturePoint, MemoryView};
use pt_strategy::error::StrategyError;
use pt_strategy::estimate::VolParams;
use pt_strategy::registry::{ToolContext, ToolParams};
use pt_strategy::sestm_signal::SestmSignal;
use pt_strategy::strategy::Strategy;
use std::collections::BTreeSet;
use std::sync::Arc;

/// Tolerance for a signal: each is exactly -1, 0 or 1 (R-939).
const TOL: f64 = 1e-9;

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

fn run(strat: &SestmSignal, u: &[Symbol], v: &MemoryView) -> SignalSet {
    strat.signals(u, date(2024, 3, 28), v).expect("signals")
}

fn assert_signals(set: &SignalSet, u: &[Symbol], want: &[f64]) {
    assert_eq!(set.signals.len(), want.len());
    for (s, w) in u.iter().zip(want) {
        assert!((set.signals[s] - w).abs() < TOL, "{s:?}");
    }
}

#[test]
fn only_the_newest_point_before_the_cut_is_read() {
    // R-939 (1), D-230: the newest point is of the earlier period, so S9 is no_feature
    let (mut u, mut v) = scored(&[0.9, 0.8, 0.3, 0.2]);
    let s9 = name(9);
    push(&mut v, &s9, 0.95, "2024-03-28", at(28, 12));
    push(&mut v, &s9, 0.95, "2024-03-27", at(28, 13));
    u.push(s9.clone());
    let set = run(&strategy(2), &u, &v);
    assert_eq!(set.ineligible[&s9], "no_feature");
    assert!(!set.signals.contains_key(&s9));
    assert_signals(&set, &u[..4], &[1.0, 1.0, -1.0, -1.0]);
}

#[test]
fn an_older_point_of_another_period_does_not_hide_the_newest() {
    // R-939 (1), D-230: the older point is of the earlier period, the newest is read
    let (mut u, mut v) = scored(&[0.9, 0.8, 0.3, 0.2]);
    let s8 = name(8);
    push(&mut v, &s8, 0.95, "2024-03-27", at(28, 11));
    push(&mut v, &s8, 0.95, "2024-03-28", at(28, 12));
    u.push(s8.clone());
    let set = run(&strategy(2), &u, &v);
    assert!(set.ineligible.is_empty());
    assert_signals(&set, &u, &[1.0, 0.0, -1.0, -1.0, 1.0]);
}

#[test]
fn period_is_compared_as_text() {
    // R-939 (2), D-230: `2024-3-28` and `20240328` are not the period `2024-03-28`
    let (mut u, mut v) = scored(&[0.9, 0.2]);
    let s9 = name(9);
    let s8 = name(8);
    push(&mut v, &s9, 0.95, "2024-3-28", at(28, 12));
    push(&mut v, &s8, 0.95, "20240328", at(28, 12));
    u.push(s9.clone());
    u.push(s8.clone());
    let set = run(&strategy(2), &u, &v);
    assert_eq!(set.ineligible[&s9], "no_feature");
    assert_eq!(set.ineligible[&s8], "no_feature");
    assert_eq!(set.ineligible.len(), 2);
    assert_signals(&set, &u[..2], &[1.0, -1.0]);
}

#[test]
fn infinite_scores_are_no_feature() {
    // R-939 (3), D-230
    let (mut u, mut v) = scored(&[0.9, 0.2]);
    let s9 = name(9);
    let s8 = name(8);
    push(&mut v, &s9, f64::INFINITY, "2024-03-28", at(28, 12));
    push(&mut v, &s8, f64::NEG_INFINITY, "2024-03-28", at(28, 12));
    u.push(s9.clone());
    u.push(s8.clone());
    let set = run(&strategy(2), &u, &v);
    assert_eq!(set.ineligible[&s9], "no_feature");
    assert_eq!(set.ineligible[&s8], "no_feature");
    assert_eq!(set.ineligible.len(), 2);
    assert_signals(&set, &u[..2], &[1.0, -1.0]);
}

#[test]
fn scores_next_to_one_half_count_as_scored() {
    // R-939 (4), D-230: only exactly 0.5 is neutral
    let (u, v) = scored(&[0.5 + 1e-9, 0.5 - 1e-9]);
    let set = run(&strategy(1), &u, &v);
    assert!(set.ineligible.is_empty());
    assert_signals(&set, &u, &[1.0, -1.0]);
}

#[test]
fn ties_at_the_count_break_by_symbol_in_either_universe_order() {
    // R-939 (5), D-230
    let cases: [([f64; 5], [f64; 5]); 2] = [
        ([0.9, 0.7, 0.7, 0.2, 0.1], [1.0, 1.0, 0.0, -1.0, -1.0]),
        ([0.9, 0.8, 0.3, 0.3, 0.3], [1.0, 1.0, 0.0, -1.0, -1.0]),
    ];
    for (scores, want) in cases {
        let (u, v) = scored(&scores);
        let forward = run(&strategy(2), &u, &v);
        assert!(forward.ineligible.is_empty());
        assert_signals(&forward, &u, &want);
        let mut rev = u.clone();
        rev.reverse();
        let backward = run(&strategy(2), &rev, &v);
        assert!(backward.ineligible.is_empty());
        assert_signals(&backward, &u, &want);
    }
}

#[test]
fn asof_not_a_session_is_an_error() {
    // R-939 (6), D-230
    let (u, v) = scored(&[0.9, 0.2]);
    let day = date(2024, 3, 29);
    match strategy(2).signals(&u, day, &v) {
        Err(StrategyError::NotASession(d)) => assert_eq!(d, day),
        other => panic!("expected NotASession, got {other:?}"),
    }
}

#[test]
fn empty_universe_gives_empty_maps() {
    // R-939 (7), D-230
    let set = run(&strategy(2), &[], &MemoryView::new());
    assert!(set.signals.is_empty());
    assert!(set.ineligible.is_empty());
}

#[test]
fn zero_long_short_gives_signal_zero_and_no_reason() {
    // R-939 (7), D-230
    let (u, v) = scored(&[0.9, 0.2]);
    let set = run(&strategy(0), &u, &v);
    assert!(set.ineligible.is_empty());
    assert_signals(&set, &u, &[0.0, 0.0]);
}
