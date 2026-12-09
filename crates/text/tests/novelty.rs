//! R-795 (S167-F13): `novelty` is one minus the greatest cosine similarity
//! with a prior document.

use pt_text::novelty::novelty;
use pt_text::tf::{term_counts, TermCounts};

// Tolerance: the requirement states values to 16 significant digits; 1e-15 is
// about ten ulps at 0.77 and still rejects any different formula.
const TOL: f64 = 1e-15;

fn counts(items: &[&str]) -> TermCounts {
    let words: Vec<String> = items.iter().map(|s| s.to_string()).collect();
    term_counts(&words)
}

#[test]
fn novelty_with_no_prior_documents_is_one() {
    // R-795: `prior` empty gives 1.0.
    let doc = counts(&["alpha", "beta", "gamma"]);
    let value = novelty(&doc, &[]);
    assert!((value - 1.0).abs() <= TOL, "got {value}");
}

#[test]
fn novelty_of_a_repeated_document_is_zero() {
    // R-795: `prior` = [the same counts] gives 0.0.
    let doc = counts(&["alpha", "beta", "gamma"]);
    let value = novelty(&doc, std::slice::from_ref(&doc));
    assert!(value.abs() <= TOL, "got {value}");
}

#[test]
fn novelty_uses_the_most_similar_prior_document() {
    // R-795: cosine 0.7745966692414834 with the first prior, 0.0 with the
    // second; novelty is 0.2254033307585166.
    let doc = counts(&["alpha", "beta", "gamma"]);
    let prior = [counts(&["alpha", "beta", "beta"]), counts(&["delta"])];
    let value = novelty(&doc, &prior);
    assert!((value - 0.2254033307585166).abs() <= TOL, "got {value}");
}

#[test]
fn novelty_does_not_depend_on_prior_order() {
    // R-795: the greatest similarity is taken over all prior documents.
    let doc = counts(&["alpha", "beta", "gamma"]);
    let prior = [counts(&["delta"]), counts(&["alpha", "beta", "beta"])];
    let value = novelty(&doc, &prior);
    assert!((value - 0.2254033307585166).abs() <= TOL, "got {value}");
}
