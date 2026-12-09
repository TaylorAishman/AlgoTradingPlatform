//! Novelty of a document against prior documents.

use crate::tf::{cosine, TermCounts};

/// Returns one minus the greatest cosine similarity of `doc` with any
/// document in `prior` (R-795; S167-F13). Returns 1.0 when `prior` is empty.
/// A pair whose cosine is undefined (either document empty) has no
/// similarity and is skipped; when no pair has a cosine the result is 1.0.
pub fn novelty(doc: &TermCounts, prior: &[TermCounts]) -> f64 {
    let greatest = prior
        .iter()
        .filter_map(|other| cosine(doc, other))
        .fold(0.0_f64, f64::max);
    1.0 - greatest
}
