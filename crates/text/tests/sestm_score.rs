//! Tests of `sestm_score` (R-798; S167-F25, S167-R054, D-151).

use pt_text::sestm::{sestm_score, SestmModel};
use pt_text::tf::TermCounts;

/// Tolerance of R-798: the acceptance check states 1e-5 and gives values to
/// six places.
const SCORE_TOLERANCE: f64 = 1e-5;

/// Penalty `lambda` of the first, second and third R-798 cases.
const LAMBDA_FIVE: f64 = 5.0;
/// Penalty of the `lambda = 0.5` case.
const LAMBDA_HALF: f64 = 0.5;
/// Penalty of the `{good: 3}` case.
const LAMBDA_ONE: f64 = 1.0;

fn counts(pairs: &[(&str, u32)]) -> TermCounts {
    pairs.iter().map(|(w, c)| ((*w).to_string(), *c)).collect()
}

/// The model of R-797: words `bad`, `good`; `o_plus == [0, 1]`,
/// `o_minus == [1, 0]`.
fn model() -> SestmModel {
    SestmModel {
        words: vec!["bad".to_string(), "good".to_string()],
        o_plus: vec![0.0, 1.0],
        o_minus: vec![1.0, 0.0],
    }
}

fn assert_score(doc: &[(&str, u32)], lambda: f64, expected: f64) {
    let score = sestm_score(&model(), &counts(doc), lambda)
        .unwrap_or_else(|| panic!("{doc:?} must have a score"));
    assert!(
        (score - expected).abs() <= SCORE_TOLERANCE,
        "{doc:?} lambda {lambda}: got {score}, want {expected}"
    );
}

#[test]
fn good_word_alone_scores_above_half_with_lambda_five() {
    assert_score(&[("good", 1)], LAMBDA_FIVE, 0.545455);
}

#[test]
fn bad_word_alone_scores_below_half_with_lambda_five() {
    assert_score(&[("bad", 1)], LAMBDA_FIVE, 0.454545);
}

#[test]
fn good_and_bad_together_score_one_half() {
    assert_score(&[("good", 1), ("bad", 1)], LAMBDA_FIVE, 0.5);
}

#[test]
fn smaller_lambda_moves_the_score_towards_the_word() {
    assert_score(&[("good", 1)], LAMBDA_HALF, 0.75);
}

#[test]
fn three_occurrences_with_lambda_one_score_two_thirds() {
    assert_score(&[("good", 3)], LAMBDA_ONE, 0.666667);
}

#[test]
fn document_without_a_model_word_has_no_score() {
    assert_eq!(
        sestm_score(&model(), &counts(&[("neutral", 4)]), LAMBDA_FIVE),
        None
    );
}
