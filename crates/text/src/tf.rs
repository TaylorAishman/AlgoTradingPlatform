//! Term counts and cosine similarity.

use std::collections::BTreeMap;

/// Term-frequency vector of a document: each word with its number of
/// occurrences (S165-F01).
pub type TermCounts = BTreeMap<String, u32>;

/// Counts how often each word occurs in `words` (R-794; S165-F01).
pub fn term_counts(words: &[String]) -> TermCounts {
    let mut counts = TermCounts::new();
    for word in words {
        let count = counts.entry(word.clone()).or_insert(0);
        *count = count.saturating_add(1);
    }
    counts
}

/// Returns the term-frequency cosine similarity of `a` and `b`:
/// `(a . b) / (||a|| * ||b||)` with the Euclidean norm (R-794; S165-F02).
/// Returns `None` when either document is empty. Sums are taken in `f64`,
/// so counts up to `u32::MAX` do not overflow.
pub fn cosine(a: &TermCounts, b: &TermCounts) -> Option<f64> {
    if a.is_empty() || b.is_empty() {
        return None;
    }
    let dot: f64 = a
        .iter()
        .filter_map(|(word, count_a)| b.get(word).map(|count_b| (count_a, count_b)))
        .map(|(count_a, count_b)| f64::from(*count_a) * f64::from(*count_b))
        .sum();
    Some(dot / (norm(a) * norm(b)))
}

/// Euclidean norm of a term-frequency vector.
fn norm(counts: &TermCounts) -> f64 {
    let sum: f64 = counts
        .values()
        .map(|count| f64::from(*count) * f64::from(*count))
        .sum();
    sum.sqrt()
}
