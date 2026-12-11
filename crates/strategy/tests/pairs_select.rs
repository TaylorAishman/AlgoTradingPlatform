//! R-812: select_pairs picks the pairs with least SSD of normalised indices
//! (Arch 6.5; S169-F02, S169-C063, S169-C064, S169-C066, D-147).

use pt_core::types::Symbol;
use pt_strategy::pairs::select_pairs;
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

fn abc() -> BTreeMap<Symbol, Vec<f64>> {
    // SSD(A,B) = 0.01, SSD(A,C) = 0.2, SSD(B,C) = 0.29
    indices(&[
        ("A", &[1.0, 1.1, 1.2]),
        ("B", &[1.0, 1.1, 1.3]),
        ("C", &[1.0, 0.9, 0.8]),
    ])
}

#[test]
fn two_pairs_with_least_ssd_are_returned_least_first() {
    assert_eq!(
        select_pairs(&abc(), 2),
        vec![pair("A", "B"), pair("A", "C")]
    );
}

#[test]
fn count_above_available_pairs_returns_all_three_pairs() {
    assert_eq!(
        select_pairs(&abc(), 5),
        vec![pair("A", "B"), pair("A", "C"), pair("B", "C")]
    );
}

#[test]
fn count_one_returns_only_the_least_ssd_pair() {
    assert_eq!(select_pairs(&abc(), 1), vec![pair("A", "B")]);
}

#[test]
fn equal_ssd_is_ordered_by_symbol() {
    // SSD(A,B) = 1, SSD(A,C) = 1 (exact in binary), SSD(B,C) = 4.
    let idx = indices(&[("A", &[1.0, 2.0]), ("B", &[1.0, 3.0]), ("C", &[1.0, 1.0])]);
    assert_eq!(select_pairs(&idx, 2), vec![pair("A", "B"), pair("A", "C")]);
    assert_eq!(select_pairs(&idx, 1), vec![pair("A", "B")]);
}

#[test]
fn one_symbol_returns_no_pair() {
    let idx = indices(&[("A", &[1.0, 1.1, 1.2])]);
    assert_eq!(select_pairs(&idx, 3), Vec::<(Symbol, Symbol)>::new());
}
