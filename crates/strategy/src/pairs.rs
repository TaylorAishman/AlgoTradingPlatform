//! Pair selection, pair positions and the `pairs-ggr-v1` strategy (Arch 6.5).

use pt_core::types::Symbol;
use std::collections::BTreeMap;

/// Sum of squared differences of two normalised indices (S169-F02, eq. 5.1).
fn ssd(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(x, y)| (x - y) * (x - y)).sum()
}

/// The `count` pairs with the least SSD of their normalised formation indices
/// (R-812; S169-F02, S169-C063, S169-C064, S169-C066, D-147).
///
/// Each pair is `(first, second)` with `first < second`. Pairs are ordered by
/// SSD, least first; equal SSD is ordered by the two symbols.
pub fn select_pairs(indices: &BTreeMap<Symbol, Vec<f64>>, count: usize) -> Vec<(Symbol, Symbol)> {
    let mut scored: Vec<(f64, &Symbol, &Symbol)> = indices
        .iter()
        .enumerate()
        .flat_map(|(i, (a, ia))| {
            indices
                .iter()
                .skip(i + 1)
                .map(move |(b, ib)| (ssd(ia, ib), a, b))
        })
        .collect();
    scored.sort_by(|x, y| {
        x.0.total_cmp(&y.0)
            .then_with(|| x.1.cmp(y.1))
            .then_with(|| x.2.cmp(y.2))
    });
    scored
        .into_iter()
        .take(count)
        .map(|(_, a, b)| (a.clone(), b.clone()))
        .collect()
}
