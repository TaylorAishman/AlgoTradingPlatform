//! R-881 (S167-F13): `novelty` skips a prior document that has no cosine.

use pt_text::novelty::novelty;
use pt_text::tf::{term_counts, TermCounts};

// Tolerance stated by R-881.
const TOL: f64 = 1e-15;

fn counts(items: &[&str]) -> TermCounts {
    let words: Vec<String> = items.iter().map(|s| s.to_string()).collect();
    term_counts(&words)
}

#[test]
fn empty_doc_with_one_prior_is_one() {
    // R-881: empty `doc`, `prior` = [counts of alpha] gives 1.0.
    let value = novelty(&counts(&[]), &[counts(&["alpha"])]);
    assert!(value.is_finite());
    assert!((value - 1.0).abs() <= TOL, "got {value}");
}

#[test]
fn empty_prior_document_is_skipped_to_one() {
    // R-881: `doc` = alpha, `prior` = [empty counts] gives 1.0.
    let value = novelty(&counts(&["alpha"]), &[counts(&[])]);
    assert!(value.is_finite());
    assert!((value - 1.0).abs() <= TOL, "got {value}");
}

#[test]
fn empty_prior_document_does_not_hide_a_later_match() {
    // R-881: prior = [empty, alpha] with doc alpha gives 0.0.
    let value = novelty(&counts(&["alpha"]), &[counts(&[]), counts(&["alpha"])]);
    assert!(value.is_finite());
    assert!(value.abs() <= TOL, "got {value}");
}

#[test]
fn empty_doc_with_empty_prior_is_one() {
    // R-881: empty `doc`, empty `prior` gives 1.0.
    let value = novelty(&counts(&[]), &[]);
    assert!(value.is_finite());
    assert!((value - 1.0).abs() <= TOL, "got {value}");
}
