//! R-893, D-184: `quintile` stays in 1..=5 and `demean_unit_gross` keeps its keys for
//! non-finite values.

use pt_core::types::Symbol;
use pt_strategy::rank::{demean_unit_gross, quintile};
use std::collections::BTreeMap;

fn sym(s: &str) -> Symbol {
    Symbol::new(s).expect("valid symbol")
}

fn map(pairs: &[(&str, f64)]) -> BTreeMap<Symbol, f64> {
    pairs.iter().map(|(k, v)| (sym(k), *v)).collect()
}

#[test]
fn quintile_of_nan_rank_is_five() {
    assert_eq!(quintile(f64::NAN, 5), 5);
}

#[test]
fn quintile_of_zero_n_is_five() {
    assert_eq!(quintile(3.0, 0), 5);
}

#[test]
fn quintile_of_rank_zero_is_one() {
    assert_eq!(quintile(0.0, 5), 1);
}

#[test]
fn quintile_of_negative_rank_is_one() {
    assert_eq!(quintile(-1.0, 5), 1);
}

#[test]
fn quintile_of_rank_above_n_is_five() {
    assert_eq!(quintile(6.0, 5), 5);
}

#[test]
fn quintile_of_infinite_rank_is_five() {
    assert_eq!(quintile(f64::INFINITY, 5), 5);
}

#[test]
fn quintile_of_negative_infinite_rank_is_one() {
    assert_eq!(quintile(f64::NEG_INFINITY, 5), 1);
}

#[test]
fn quintile_of_ten_ranks_pairs_them_into_five_buckets() {
    let got: Vec<u8> = (1..=10u8).map(|r| quintile(f64::from(r), 10)).collect();
    assert_eq!(got, vec![1, 1, 2, 2, 3, 3, 4, 4, 5, 5]);
}

fn assert_all_nan_with_keys(input: &BTreeMap<Symbol, f64>) {
    let out = demean_unit_gross(input);
    assert!(out.keys().eq(input.keys()));
    assert!(out.values().all(|v| v.is_nan()));
}

#[test]
fn demean_unit_gross_with_nan_value_keeps_keys_and_gives_nan() {
    assert_all_nan_with_keys(&map(&[("A", f64::NAN), ("B", 1.0)]));
}

#[test]
fn demean_unit_gross_with_infinite_value_keeps_keys_and_gives_nan() {
    assert_all_nan_with_keys(&map(&[("A", f64::INFINITY), ("B", 1.0)]));
}

#[test]
fn demean_unit_gross_of_single_nan_keeps_key_and_gives_nan() {
    assert_all_nan_with_keys(&map(&[("A", f64::NAN)]));
}
