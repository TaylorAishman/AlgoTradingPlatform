//! R-794 (S165-F01, S165-F02): `term_counts` and the term-frequency `cosine`.

use pt_text::tf::{cosine, term_counts, TermCounts};

// Tolerance: the requirement states values to 16 significant digits; 1e-15 is
// about ten ulps at 0.77 and still rejects any different formula.
const TOL: f64 = 1e-15;

fn counts(items: &[&str]) -> TermCounts {
    let words: Vec<String> = items.iter().map(|s| s.to_string()).collect();
    term_counts(&words)
}

#[test]
fn term_counts_counts_each_word() {
    // R-794 acceptance example.
    let expected: TermCounts = [("alpha".to_string(), 1), ("beta".to_string(), 2)].into();
    assert_eq!(counts(&["alpha", "beta", "beta"]), expected);
}

#[test]
fn term_counts_of_no_words_is_empty() {
    assert_eq!(counts(&[]), TermCounts::new());
}

#[test]
fn cosine_matches_acceptance_value() {
    // R-794: 3 / sqrt(5 * 3) = 0.7745966692414834.
    let a = counts(&["alpha", "beta", "beta"]);
    let b = counts(&["alpha", "beta", "gamma"]);
    let got = cosine(&a, &b).expect("both documents are non-empty");
    assert!((got - 0.7745966692414834).abs() <= TOL, "got {got}");
    let back = cosine(&b, &a).expect("symmetric");
    assert!((back - got).abs() <= TOL, "got {back}");
}

#[test]
fn cosine_of_document_with_itself_is_one() {
    // R-794 edge case.
    let a = counts(&["alpha", "beta", "beta"]);
    let got = cosine(&a, &a).expect("non-empty");
    assert!((got - 1.0).abs() <= TOL, "got {got}");
}

#[test]
fn cosine_without_common_term_is_zero() {
    // R-794 edge case.
    let a = counts(&["alpha", "beta"]);
    let b = counts(&["gamma", "delta"]);
    let got = cosine(&a, &b).expect("both documents are non-empty");
    assert!(got.abs() <= TOL, "got {got}");
}

#[test]
fn cosine_with_an_empty_document_is_none() {
    // R-794 edge case: either side empty.
    let a = counts(&["alpha", "beta"]);
    assert_eq!(cosine(&a, &TermCounts::new()), None);
    assert_eq!(cosine(&TermCounts::new(), &a), None);
    assert_eq!(cosine(&TermCounts::new(), &TermCounts::new()), None);
}

#[test]
fn cosine_of_counts_near_u32_max_does_not_overflow() {
    // R-794 edge case: counts up to u32::MAX do not overflow (sums in f64).
    // a = (M, M), b = (M, 0): cosine = M^2 / (sqrt(2) * M * M) = 1 / sqrt(2).
    let a: TermCounts = [
        ("alpha".to_string(), u32::MAX),
        ("beta".to_string(), u32::MAX),
    ]
    .into();
    let b: TermCounts = [("alpha".to_string(), u32::MAX)].into();
    let got = cosine(&a, &b).expect("both documents are non-empty");
    assert!(
        (got - std::f64::consts::FRAC_1_SQRT_2).abs() <= TOL,
        "got {got}"
    );
    let same = cosine(&a, &a).expect("non-empty");
    assert!((same - 1.0).abs() <= TOL, "got {same}");
}
