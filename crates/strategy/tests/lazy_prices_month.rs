//! R-933: `lazy-prices-v1` reads, for each stock, the newest `sim_cosine` point released
//! before the trade month (S165-X04, S165-X05, D-224).

use chrono::{DateTime, NaiveDate, TimeZone, Utc};
use pt_calendar::calendar::TradingCalendar;
use pt_core::signal::SignalSet;
use pt_core::types::Symbol;
use pt_core::view::{FeatureName, FeaturePoint, MemoryView};
use pt_strategy::estimate::VolParams;
use pt_strategy::lazy::LazyPrices;
use pt_strategy::registry::{ToolContext, ToolParams};
use pt_strategy::strategy::Strategy;
use std::collections::BTreeSet;
use std::sync::Arc;

/// Tolerance for a signal: each is exactly -1, 0 or 1 (R-933).
const TOL: f64 = 1e-9;

fn date(y: i32, m: u32, d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, d).expect("valid date")
}

fn at(y: i32, m: u32, d: u32, h: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(y, m, d, h, 0, 0)
        .single()
        .expect("valid instant")
}

fn sym(s: &str) -> Symbol {
    Symbol::new(s).expect("valid symbol")
}

fn name(i: u32) -> Symbol {
    sym(&format!("S{i:02}"))
}

fn lazy() -> LazyPrices {
    let calendar = Arc::new(
        TradingCalendar::new(vec![
            date(2024, 3, 1),
            date(2024, 3, 4),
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

/// Ten stocks `S00..S09`, stock i with `0.90 + i / 100` released 2024-02-15T12:00:00Z.
fn ten() -> (Vec<Symbol>, MemoryView) {
    let mut v = MemoryView::new();
    let mut u = Vec::new();
    for i in 0..10u32 {
        let s = name(i);
        push(&mut v, &s, 0.90 + f64::from(i) / 100.0, at(2024, 2, 15, 12));
        u.push(s);
    }
    (u, v)
}

/// The fixture of case (1): S09 gains 0.01 released 2024-03-10.
fn ten_with_march_drop() -> (Vec<Symbol>, MemoryView) {
    let (u, mut v) = ten();
    push(&mut v, &name(9), 0.01, at(2024, 3, 10, 12));
    (u, v)
}

fn run(u: &[Symbol], v: &MemoryView, asof: NaiveDate) -> SignalSet {
    lazy().signals(u, asof, v).expect("signals")
}

fn assert_signals(set: &SignalSet, minus: &[u32], plus: &[u32], total: u32) {
    assert_eq!(set.signals.len(), usize::try_from(total).expect("count"));
    for i in 0..total {
        let want = if minus.contains(&i) {
            -1.0
        } else if plus.contains(&i) {
            1.0
        } else {
            0.0
        };
        let got = set.signals[&name(i)];
        assert!((got - want).abs() < TOL, "S{i:02}: {got} vs {want}");
    }
}

#[test]
fn march_report_is_not_read_for_a_march_trade() {
    // R-933 (1): the March point of S09 is ignored; the February point is read.
    let (u, v) = ten_with_march_drop();
    let set = run(&u, &v, date(2024, 3, 27));
    assert!(set.ineligible.is_empty());
    assert_signals(&set, &[0, 1], &[8, 9], 10);
}

#[test]
fn two_signal_dates_of_one_trade_month_give_one_result() {
    // R-933 (2): asof 2024-03-01 (next session 2024-03-04) equals asof 2024-03-27.
    let (u, v) = ten_with_march_drop();
    let a = run(&u, &v, date(2024, 3, 27));
    let b = run(&u, &v, date(2024, 3, 1));
    assert!(b.ineligible.is_empty());
    assert_eq!(a.ineligible, b.ineligible);
    assert_signals(&b, &[0, 1], &[8, 9], 10);
}

#[test]
fn march_report_is_read_for_an_april_trade() {
    // R-933 (3): asof 2024-03-28, next session 2024-04-01: the March point is read.
    let (u, v) = ten_with_march_drop();
    let set = run(&u, &v, date(2024, 3, 28));
    assert!(set.ineligible.is_empty());
    assert_signals(&set, &[0, 9], &[7, 8], 10);
}

#[test]
fn older_report_inside_the_window_is_read_over_newer_trade_month_points() {
    // R-933 (4): S10 reads 0.999 (February); 0.5 and 0.01 of March are ignored.
    let (mut u, mut v) = ten();
    let s = name(10);
    push(&mut v, &s, 0.999, at(2024, 2, 15, 12));
    push(&mut v, &s, 0.5, at(2024, 3, 5, 12));
    push(&mut v, &s, 0.01, at(2024, 3, 10, 12));
    u.push(s.clone());
    let set = run(&u, &v, date(2024, 3, 27));
    assert!(set.ineligible.is_empty());
    assert!((set.signals[&s] - 1.0).abs() < TOL);
    assert_eq!(set.signals.len(), 11);
}

#[test]
fn only_trade_month_points_is_not_in_window() {
    // R-933 (5): S10 with points of March only.
    let (mut u, mut v) = ten();
    let s = name(10);
    push(&mut v, &s, 0.5, at(2024, 3, 5, 12));
    push(&mut v, &s, 0.7, at(2024, 3, 10, 12));
    u.push(s.clone());
    let set = run(&u, &v, date(2024, 3, 27));
    assert_eq!(set.ineligible[&s], "not_in_window");
    assert!(!set.signals.contains_key(&s));
    assert_eq!(set.signals.len(), 10);
}

#[test]
fn newest_report_before_the_trade_month_outside_the_window_is_not_in_window() {
    // R-933 (6): S10 newest before March is November 2023, outside the window.
    let (mut u, mut v) = ten();
    let s = name(10);
    push(&mut v, &s, 0.999, at(2023, 11, 15, 12));
    push(&mut v, &s, 0.5, at(2024, 3, 10, 12));
    u.push(s.clone());
    let set = run(&u, &v, date(2024, 3, 27));
    assert_eq!(set.ineligible[&s], "not_in_window");
    assert!(!set.signals.contains_key(&s));
    assert_eq!(set.signals.len(), 10);
}

#[test]
fn trade_month_boundary_is_the_new_york_month_of_the_release() {
    // R-933 (7): 2024-03-01T05:00:00Z is 1 March in New York (trade month, ignored);
    // 2024-03-01T03:00:00Z is 29 February in New York (read).
    let (mut u, mut v) = ten();
    let s10 = name(10);
    let s11 = name(11);
    push(&mut v, &s10, 0.999, at(2024, 2, 15, 12));
    push(&mut v, &s10, 0.01, at(2024, 3, 1, 5));
    push(&mut v, &s11, 0.999, at(2024, 2, 15, 12));
    push(&mut v, &s11, 0.01, at(2024, 3, 1, 3));
    u.push(s10.clone());
    u.push(s11.clone());
    let set = run(&u, &v, date(2024, 3, 27));
    assert!(!set.ineligible.contains_key(&s10));
    assert!(!set.ineligible.contains_key(&s11));
    assert!((set.signals[&s10] - 1.0).abs() < TOL);
    assert!((set.signals[&s11] + 1.0).abs() < TOL);
}

#[test]
fn nan_points_are_skipped_in_the_trade_month_and_not_before_it() {
    // R-933 (8): a NaN of the trade month is skipped; an older NaN is `no_feature`; a NaN
    // of the trade month alone is `not_in_window`.
    let (mut u, mut v) = ten();
    let s10 = name(10);
    let s11 = name(11);
    let s12 = name(12);
    push(&mut v, &s10, 0.999, at(2024, 2, 15, 12));
    push(&mut v, &s10, f64::NAN, at(2024, 3, 10, 12));
    push(&mut v, &s11, f64::NAN, at(2024, 2, 15, 12));
    push(&mut v, &s11, 0.5, at(2024, 3, 10, 12));
    push(&mut v, &s12, f64::NAN, at(2024, 3, 10, 12));
    u.push(s10.clone());
    u.push(s11.clone());
    u.push(s12.clone());
    let set = run(&u, &v, date(2024, 3, 27));
    assert!(!set.ineligible.contains_key(&s10));
    assert!((set.signals[&s10] - 1.0).abs() < TOL);
    assert_eq!(set.ineligible[&s11], "no_feature");
    assert_eq!(set.ineligible[&s12], "not_in_window");
    assert_eq!(set.signals.len(), 11);
}
