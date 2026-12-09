//! R-818: `gpa-v1` signals the top and bottom quintiles of gross profitability over
//! non-financial stocks (S163-D11, S163-F11, S163-X05, S163-D08, S163-R051, D-149).

use chrono::{DateTime, Duration, NaiveDate, Utc};
use pt_calendar::calendar::TradingCalendar;
use pt_calendar::cut::session_cut;
use pt_core::types::Symbol;
use pt_core::view::{FeatureName, FeaturePoint, MemoryView};
use pt_strategy::estimate::VolParams;
use pt_strategy::gpa::{Gpa, ID};
use pt_strategy::registry::{ToolContext, ToolParams};
use pt_strategy::strategy::Strategy;
use std::collections::BTreeSet;
use std::sync::Arc;

/// Tolerance for a signal: each is exactly -1, 0 or 1 (R-818, ST-28).
const TOL: f64 = 1e-12;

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

#[test]
fn id_and_params_are_gpa_and_empty() {
    // R-818, D-210
    let g = gpa(&[]);
    assert_eq!(g.id(), "gpa-v1");
    assert_eq!(ID, "gpa-v1");
    assert_eq!(g.params_canonical(), "");
}

#[test]
fn top_two_of_ten_signal_one_and_bottom_two_signal_minus_one() {
    // R-818, S163-X05, S163-D08
    let (u, v) = fixture(&ten());
    let set = gpa(&[]).signals(&u, asof(), &v).expect("signals");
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
fn ranking_follows_value_not_symbol_order() {
    // R-818: reversed values reverse the signals.
    let mut vals = ten();
    vals.reverse();
    let (u, v) = fixture(&vals);
    let set = gpa(&[]).signals(&u, asof(), &v).expect("signals");
    assert!((set.signals[&u[0]] - 1.0).abs() < TOL);
    assert!((set.signals[&u[1]] - 1.0).abs() < TOL);
    assert!((set.signals[&u[8]] + 1.0).abs() < TOL);
    assert!((set.signals[&u[9]] + 1.0).abs() < TOL);
}

#[test]
fn financial_stock_has_no_entry_and_is_not_ranked() {
    // R-818, D-149: an eleventh stock with the greatest gpa is in `financial`.
    let (mut u, mut v) = fixture(&ten());
    let bank = sym("BANK");
    push(&mut v, &bank, 0.5, cut() - Duration::hours(1));
    u.push(bank.clone());
    let set = gpa(std::slice::from_ref(&bank))
        .signals(&u, asof(), &v)
        .expect("signals");
    assert!(!set.signals.contains_key(&bank));
    assert!(!set.ineligible.contains_key(&bank));
    assert_eq!(set.signals.len(), 10);
    assert!((set.signals[&name(9)] - 1.0).abs() < TOL);
    assert!((set.signals[&name(8)] - 1.0).abs() < TOL);
    assert!((set.signals[&name(7)]).abs() < TOL);
}

#[test]
fn financial_stock_does_not_count_toward_the_minimum_of_five() {
    // R-818 (fewer than 5 stocks gives 0): five stocks, one financial, four ranked.
    let (u, v) = fixture(&[0.01, 0.02, 0.03, 0.04, 0.05]);
    let set = gpa(&[name(4)]).signals(&u, asof(), &v).expect("signals");
    assert_eq!(set.signals.len(), 4);
    assert!(!set.signals.contains_key(&name(4)));
    for i in 0..4 {
        assert!(set.signals[&name(i)].abs() < TOL);
    }
}

#[test]
fn feature_available_at_the_cut_is_no_feature() {
    // R-818, edge case "strict cut": the only gpa of S10 is available at cut(asof).
    let (mut u, mut v) = fixture(&ten());
    let late = name(10);
    push(&mut v, &late, 0.99, cut());
    u.push(late.clone());
    let set = gpa(&[]).signals(&u, asof(), &v).expect("signals");
    assert_eq!(set.ineligible[&late], "no_feature");
    assert!(!set.signals.contains_key(&late));
    assert_eq!(set.signals.len(), 10);
    assert!((set.signals[&name(9)] - 1.0).abs() < TOL);
}

#[test]
fn stock_without_a_feature_is_no_feature_and_not_ranked() {
    // R-818 (edge case: no feature)
    let (mut u, v) = fixture(&ten());
    let none = name(10);
    u.push(none.clone());
    let set = gpa(&[]).signals(&u, asof(), &v).expect("signals");
    assert_eq!(set.ineligible[&none], "no_feature");
    assert_eq!(set.signals.len(), 10);
}

#[test]
fn nan_feature_is_treated_as_missing() {
    // R-818 (edge case: NaN feature treated as missing)
    let (mut u, mut v) = fixture(&ten());
    let bad = name(10);
    push(&mut v, &bad, f64::NAN, cut() - Duration::hours(1));
    u.push(bad.clone());
    let set = gpa(&[]).signals(&u, asof(), &v).expect("signals");
    assert_eq!(set.ineligible[&bad], "no_feature");
    assert!(!set.signals.contains_key(&bad));
    assert_eq!(set.signals.len(), 10);
}

#[test]
fn later_feature_at_or_after_the_cut_is_ignored() {
    // R-818: the latest point before the cut is used, not a later one.
    let (u, mut v) = fixture(&ten());
    push(&mut v, &u[0], 0.99, cut() + Duration::hours(1));
    let set = gpa(&[]).signals(&u, asof(), &v).expect("signals");
    assert!((set.signals[&u[0]] + 1.0).abs() < TOL);
}

#[test]
fn four_stocks_all_signal_zero() {
    // R-818 (edge case: 4 stocks)
    let (u, v) = fixture(&[0.01, 0.02, 0.03, 0.04]);
    let set = gpa(&[]).signals(&u, asof(), &v).expect("signals");
    assert_eq!(set.signals.len(), 4);
    for s in &u {
        assert!(set.signals[s].abs() < TOL);
    }
}

#[test]
fn five_stocks_form_quintiles() {
    // R-818 (edge case: 5 stocks): five ranked stocks are enough; one per quintile.
    let (u, v) = fixture(&[0.01, 0.02, 0.03, 0.04, 0.05]);
    let set = gpa(&[]).signals(&u, asof(), &v).expect("signals");
    assert_eq!(set.signals.len(), 5);
    let want = [-1.0, 0.0, 0.0, 0.0, 1.0];
    for (s, w) in u.iter().zip(want) {
        assert!((set.signals[s] - w).abs() < TOL, "{s:?}");
    }
}

#[test]
fn equal_values_share_a_quintile_by_mean_rank() {
    // R-818 (edge case: ties). Ranks 8 and 9 tie at 8.5, quintile 5 for both
    // (rank 8 alone would be 4); ranks 2 and 3 tie at 2.5, quintile 2 for both
    // (rank 2 alone would be 1).
    let vals = [0.01, 0.02, 0.02, 0.04, 0.05, 0.06, 0.07, 0.08, 0.08, 0.10];
    let (u, v) = fixture(&vals);
    let set = gpa(&[]).signals(&u, asof(), &v).expect("signals");
    let want = [-1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0];
    for (i, w) in want.iter().enumerate() {
        assert!((set.signals[&name(i)] - w).abs() < TOL, "stock {i}");
    }
}
