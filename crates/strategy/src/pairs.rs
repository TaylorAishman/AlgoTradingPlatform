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

/// The open position of one pair after the last spread: 1 when the spread is
/// open above the formation mean, -1 when open below it, 0 when no position is
/// open (R-813; S169-C065, S169-C067, S169-C068, S169-R084, D-147).
///
/// A position opens when the spread is more than `entry` standard deviations
/// `sd` from the mean `mu`, and closes when the spread reaches or crosses `mu`.
/// The spread that closes a position may open the opposite one. A `sd` that is
/// not positive and finite gives no position.
pub fn pair_position(spreads: &[f64], mu: f64, sd: f64, entry: f64) -> i8 {
    if sd <= 0.0 || !sd.is_finite() {
        return 0;
    }
    let band = entry * sd;
    spreads.iter().fold(0, |position, spread| {
        let deviation = spread - mu;
        let after_exit = match position {
            1 if deviation <= 0.0 => 0,
            -1 if deviation >= 0.0 => 0,
            other => other,
        };
        if after_exit != 0 {
            after_exit
        } else if deviation > band {
            1
        } else if deviation < -band {
            -1
        } else {
            0
        }
    })
}
