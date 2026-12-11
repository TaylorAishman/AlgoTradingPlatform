//! R-930, R-931: the cases of `select_pairs` and `pair_position` that no earlier
//! test reaches (Arch 6.8; D-218). Test-only: they pass on the code of H28, H29.

use pt_core::types::Symbol;
use pt_strategy::pairs::{pair_position, select_pairs};
use std::collections::BTreeMap;

fn sym(s: &str) -> Symbol {
    Symbol::new(s).expect("valid symbol")
}

fn indices(rows: &[(&str, &[f64])]) -> BTreeMap<Symbol, Vec<f64>> {
    rows.iter().map(|(k, v)| (sym(k), v.to_vec())).collect()
}

fn pair(a: &str, b: &str) -> (Symbol, Symbol) {
    (sym(a), sym(b))
}

fn unequal() -> BTreeMap<Symbol, Vec<f64>> {
    // SSD(A,B) = 0 (shorter length), SSD(A,C) = 0.04, SSD(B,C) = 13.73
    indices(&[
        ("A", &[1.0, 1.1]),
        ("B", &[1.0, 1.1, 5.0]),
        ("C", &[1.0, 1.3, 1.3]),
    ])
}

// R-930, D-218
#[test]
fn unequal_length_count_one_sums_over_shorter_length() {
    assert_eq!(select_pairs(&unequal(), 1), vec![pair("A", "B")]);
}

// R-930, D-218
#[test]
fn unequal_length_count_three_orders_all_pairs() {
    assert_eq!(
        select_pairs(&unequal(), 3),
        vec![pair("A", "B"), pair("A", "C"), pair("B", "C")]
    );
}

// R-930, D-218
#[test]
fn count_zero_returns_no_pair() {
    let m = indices(&[("A", &[1.0, 2.0]), ("B", &[1.0, 3.0])]);
    assert_eq!(select_pairs(&m, 0), Vec::<(Symbol, Symbol)>::new());
}

// R-930, D-218
#[test]
fn empty_map_returns_no_pair() {
    let m: BTreeMap<Symbol, Vec<f64>> = BTreeMap::new();
    assert_eq!(select_pairs(&m, 3), Vec::<(Symbol, Symbol)>::new());
}

fn pos(spreads: &[f64]) -> i8 {
    pair_position(spreads, 0.0, 1.0, 2.0)
}

// R-931, D-218
#[test]
fn open_above_then_crossing_to_open_below_gives_minus_one() {
    assert_eq!(pos(&[2.5, -2.6]), -1);
}

// R-931, D-218
#[test]
fn open_below_then_crossing_to_open_above_gives_one() {
    assert_eq!(pos(&[-2.5, 2.6]), 1);
}

// R-931, D-218
#[test]
fn nan_spread_keeps_open_above() {
    assert_eq!(pos(&[2.5, f64::NAN]), 1);
}

// R-931, D-218
#[test]
fn nan_spread_keeps_open_below() {
    assert_eq!(pos(&[-2.5, f64::NAN]), -1);
}

// R-931, D-218
#[test]
fn leading_nan_spread_does_not_prevent_opening() {
    assert_eq!(pos(&[f64::NAN, 2.5]), 1);
}

// R-931, D-218
#[test]
fn nan_spread_between_open_and_close_still_closes() {
    assert_eq!(pos(&[2.5, f64::NAN, -0.1]), 0);
}

// R-931, D-218
#[test]
fn lone_nan_spread_gives_flat() {
    assert_eq!(pos(&[f64::NAN]), 0);
}

// R-931, D-218
#[test]
fn nan_mean_never_opens() {
    assert_eq!(pair_position(&[2.5, 5.0, -5.0], f64::NAN, 1.0, 2.0), 0);
}

// R-931, D-218
#[test]
fn nan_standard_deviation_gives_flat() {
    assert_eq!(pair_position(&[5.0], 0.0, f64::NAN, 2.0), 0);
}

// R-931, D-218
#[test]
fn infinite_standard_deviation_gives_flat() {
    assert_eq!(pair_position(&[5.0], 0.0, f64::INFINITY, 2.0), 0);
}

// R-931, D-218
#[test]
fn negative_standard_deviation_gives_flat() {
    assert_eq!(pair_position(&[5.0], 0.0, -1.0, 2.0), 0);
}
