//! R-805: rank helpers (Arch 6.5; D-145, S149-D22, S149-C11).

use pt_core::types::Symbol;
use pt_strategy::rank::{average_ranks, demean_unit_gross, quintile};
use std::collections::BTreeMap;

/// ST-28: ranks and weights here are exact sums of halves; 1e-12 is the tightest sensible bound.
const TOL: f64 = 1e-12;

fn sym(s: &str) -> Symbol {
    Symbol::new(s).expect("valid symbol")
}

fn map(pairs: &[(&str, f64)]) -> BTreeMap<Symbol, f64> {
    pairs.iter().map(|(k, v)| (sym(k), *v)).collect()
}

fn assert_close(actual: &[f64], expected: &[f64]) {
    assert_eq!(actual.len(), expected.len());
    for (a, e) in actual.iter().zip(expected) {
        assert!((a - e).abs() <= TOL, "{a} vs {e}");
    }
}

#[test]
fn average_ranks_orders_ascending_one_based() {
    assert_close(&average_ranks(&[0.1, 0.05, -0.02]), &[3.0, 2.0, 1.0]);
}

#[test]
fn average_ranks_ties_share_the_mean_rank() {
    assert_close(&average_ranks(&[1.0, 1.0, 2.0]), &[1.5, 1.5, 3.0]);
}

#[test]
fn average_ranks_of_empty_input_is_empty() {
    assert!(average_ranks(&[]).is_empty());
}

#[test]
fn average_ranks_of_one_value_is_one() {
    assert_close(&average_ranks(&[7.0]), &[1.0]);
}

#[test]
fn quintile_follows_ceil_five_rank_over_n() {
    assert_eq!(quintile(1.0, 5), 1);
    assert_eq!(quintile(5.0, 5), 5);
    assert_eq!(quintile(2.5, 10), 2);
    assert_eq!(quintile(1.0, 1), 5);
}

#[test]
fn demean_unit_gross_centres_and_scales() {
    let out = demean_unit_gross(&map(&[("A", 1.0), ("B", 0.0), ("C", -1.0)]));
    assert_eq!(out.len(), 3);
    assert!((out[&sym("A")] - 0.5).abs() <= TOL);
    assert!(out[&sym("B")].abs() <= TOL);
    assert!((out[&sym("C")] + 0.5).abs() <= TOL);
}

#[test]
fn demean_unit_gross_of_one_entry_is_zero() {
    let out = demean_unit_gross(&map(&[("A", 3.0)]));
    assert_eq!(out.len(), 1);
    assert!(out[&sym("A")].abs() <= TOL);
}

#[test]
fn demean_unit_gross_of_equal_values_is_zeros() {
    let out = demean_unit_gross(&map(&[("A", 2.0), ("B", 2.0), ("C", 2.0)]));
    assert_eq!(out.len(), 3);
    assert!(out.values().all(|v| v.abs() <= TOL));
}

#[test]
fn demean_unit_gross_sums_to_zero_with_unit_absolute_sum() {
    let out = demean_unit_gross(&map(&[("A", 1.0), ("B", 4.0), ("C", 9.0), ("D", 2.5)]));
    let sum: f64 = out.values().sum();
    let gross: f64 = out.values().map(|v| v.abs()).sum();
    assert!(sum.abs() <= TOL);
    assert!((gross - 1.0).abs() <= TOL);
}

#[test]
fn demean_unit_gross_of_empty_map_is_empty() {
    assert!(demean_unit_gross(&BTreeMap::new()).is_empty());
}
