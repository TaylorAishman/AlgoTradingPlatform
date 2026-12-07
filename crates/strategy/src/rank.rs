//! Rank helpers shared by the cross-sectional strategies (Arch 6.5).
//!
//! Callers drop non-finite values before ranking (R-805).

use pt_core::types::Symbol;
use std::collections::BTreeMap;

/// The 1-based ascending ranks of `values`, in input order; tied values share the mean of the
/// ranks they span.
pub fn average_ranks(values: &[f64]) -> Vec<f64> {
    let mut order: Vec<usize> = (0..values.len()).collect();
    order.sort_by(|a, b| values[*a].total_cmp(&values[*b]));

    let mut ranks = vec![0.0; values.len()];
    let mut start = 0;
    while start < order.len() {
        let mut end = start + 1;
        while end < order.len() && values[order[end]] == values[order[start]] {
            end += 1;
        }
        // Positions start..end hold the 1-based ranks start + 1 ..= end; their mean:
        let rank = (start + 1 + end) as f64 / 2.0;
        for index in &order[start..end] {
            ranks[*index] = rank;
        }
        start = end;
    }
    ranks
}

/// `ceil(5 * rank / n)`, kept in `1..=5`.
pub fn quintile(rank: f64, n: usize) -> u8 {
    let n = n as f64;
    (1..=4u8)
        .find(|q| 5.0 * rank <= f64::from(*q) * n)
        .unwrap_or(5)
}

/// Subtracts the cross-sectional mean and scales the result so its absolute values sum to 1.
/// One entry, or all entries equal, gives zeros.
pub fn demean_unit_gross(values: &BTreeMap<Symbol, f64>) -> BTreeMap<Symbol, f64> {
    let first = values.values().next().copied();
    let all_equal = values.values().all(|v| Some(*v) == first);
    if all_equal {
        return values.keys().map(|k| (k.clone(), 0.0)).collect();
    }

    let mean = values.values().sum::<f64>() / values.len() as f64;
    let gross: f64 = values.values().map(|v| (v - mean).abs()).sum();
    values
        .iter()
        .map(|(k, v)| (k.clone(), (v - mean) / gross))
        .collect()
}
