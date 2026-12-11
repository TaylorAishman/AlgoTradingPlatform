//! R-937: pins of `gpa-v1` the first tests do not reach (D-228, S163-D11, S163-D08).

use chrono::{DateTime, Duration, NaiveDate, Utc};
use pt_calendar::calendar::TradingCalendar;
use pt_calendar::cut::session_cut;
use pt_core::types::Symbol;
use pt_core::view::{FeatureName, FeaturePoint, MemoryView};
use pt_strategy::error::StrategyError;
use pt_strategy::estimate::VolParams;
use pt_strategy::gpa::Gpa;
use pt_strategy::registry::{ToolContext, ToolParams};
use pt_strategy::strategy::Strategy;
use std::collections::BTreeSet;
use std::sync::Arc;

/// Tolerance for a signal: each is exactly -1, 0 or 1 (R-937).
const TOL: f64 = 1e-9;

fn asof() -> NaiveDate {
    NaiveDate::from_ymd_opt(2024, 3, 28).expect("valid date")
}

fn cut() -> DateTime<Utc> {
    session_cut(asof()).expect("cut")
}

fn sym(s: &str) -> Symbol {
    Symbol::new(s).expect("valid symbol")
}

fn name(i: usize) -> Symbol {
    sym(&format!("S{i:02}"))
}

fn gpa(financial: &[Symbol]) -> Gpa {
    let calendar = Arc::new(TradingCalendar::new(vec![asof()]).expect("ascending"));
    Gpa::new(&ToolContext {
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
        &FeatureName::new("gpa").expect("name"),
        FeaturePoint {
            value,
            period: "2023-12-31".to_string(),
            available_at,
        },
    );
}

/// Stocks `S00..` with the given values, each available one hour before the cut.
fn fixture(values: &[f64]) -> (Vec<Symbol>, MemoryView) {
    let mut v = MemoryView::new();
    let mut universe = Vec::new();
    for (i, x) in values.iter().enumerate() {
        let s = name(i);
        push(&mut v, &s, *x, cut() - Duration::hours(1));
        universe.push(s);
    }
    (universe, v)
}

fn ten() -> Vec<f64> {
    (1..=10).map(|i| f64::from(i) / 100.0).collect()
}

fn sig(set: &pt_core::signal::SignalSet, s: &Symbol) -> f64 {
    set.signals[s]
}

fn check(set: &pt_core::signal::SignalSet, u: &[Symbol], want: &[f64]) {
    assert_eq!(set.signals.len(), want.len());
    for (s, w) in u.iter().zip(want) {
        assert!((sig(set, s) - w).abs() < TOL, "{s:?}");
    }
}

#[test]
fn infinite_gpa_is_no_feature_and_not_ranked() {
    // R-937 (1), D-228
    let (mut u, mut v) = fixture(&ten());
    let (p, n) = (name(10), name(11));
    push(&mut v, &p, f64::INFINITY, cut() - Duration::hours(1));
    push(&mut v, &n, f64::NEG_INFINITY, cut() - Duration::hours(1));
    u.push(p.clone());
    u.push(n.clone());
    let set = gpa(&[]).signals(&u, asof(), &v).expect("signals");
    assert_eq!(set.ineligible.len(), 2);
    assert_eq!(set.ineligible[&p], "no_feature");
    assert_eq!(set.ineligible[&n], "no_feature");
    assert!(!set.signals.contains_key(&p));
    assert!(!set.signals.contains_key(&n));
    assert_eq!(set.signals.len(), 10);
    for i in [0, 1] {
        assert!((sig(&set, &name(i)) + 1.0).abs() < TOL);
    }
    for i in [8, 9] {
        assert!((sig(&set, &name(i)) - 1.0).abs() < TOL);
    }
}

#[test]
fn non_session_asof_is_not_a_session_error() {
    // R-937 (2), D-228
    let (u, v) = fixture(&ten());
    let day = NaiveDate::from_ymd_opt(2024, 3, 29).expect("date");
    let err = gpa(&[]).signals(&u, day, &v).expect_err("not a session");
    match err {
        StrategyError::NotASession(d) => assert_eq!(d, day),
        other => panic!("unexpected {other:?}"),
    }
}

#[test]
fn financial_stock_without_feature_has_no_entry() {
    // R-937 (3), D-149
    let bank = sym("BANK");
    let (mut u, v) = fixture(&ten());
    u.push(bank.clone());
    let set = gpa(std::slice::from_ref(&bank))
        .signals(&u, asof(), &v)
        .expect("signals");
    assert_eq!(set.signals.len(), 10);
    assert!(!set.signals.contains_key(&bank));
    assert!(set.ineligible.is_empty());
}

#[test]
fn empty_universe_and_financial_only_universe_give_empty_maps() {
    // R-937 (4)
    let v = MemoryView::new();
    let set = gpa(&[]).signals(&[], asof(), &v).expect("empty");
    assert!(set.signals.is_empty());
    assert!(set.ineligible.is_empty());
    let bank = sym("BANK");
    let set = gpa(std::slice::from_ref(&bank))
        .signals(std::slice::from_ref(&bank), asof(), &v)
        .expect("bank");
    assert!(set.signals.is_empty());
    assert!(set.ineligible.is_empty());
}

#[test]
fn four_ranked_stocks_signal_zero_and_the_pointless_fifth_is_no_feature() {
    // R-937 (5)
    let (mut u, v) = fixture(&[0.01, 0.02, 0.03, 0.04]);
    let fifth = name(4);
    u.push(fifth.clone());
    let set = gpa(&[]).signals(&u, asof(), &v).expect("signals");
    check(&set, &u[..4], &[0.0, 0.0, 0.0, 0.0]);
    assert_eq!(set.ineligible.len(), 1);
    assert_eq!(set.ineligible[&fifth], "no_feature");
}

#[test]
fn zero_and_negative_values_rank_as_numbers() {
    // R-937 (6)
    let vals = [-0.05, 0.0, 0.03, 0.04, 0.05, 0.06, 0.07, 0.08, 0.09, 0.10];
    let (u, v) = fixture(&vals);
    let set = gpa(&[]).signals(&u, asof(), &v).expect("signals");
    assert!(set.ineligible.is_empty());
    check(
        &set,
        &u,
        &[-1.0, -1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0],
    );
}

#[test]
fn latest_point_before_the_cut_is_the_one_read() {
    // R-937 (7)
    let (u, _) = fixture(&ten());
    let s0 = name(0);
    // Replace S00's history: an older 0.01 and a newer 0.99.
    let mut v = MemoryView::new();
    push(&mut v, &s0, 0.01, cut() - Duration::hours(2));
    push(&mut v, &s0, 0.99, cut() - Duration::hours(1));
    for (i, x) in ten().iter().enumerate().skip(1) {
        push(&mut v, &name(i), *x, cut() - Duration::hours(1));
    }
    let set = gpa(&[]).signals(&u, asof(), &v).expect("signals");
    check(
        &set,
        &u,
        &[1.0, -1.0, -1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0],
    );
}
