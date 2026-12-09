//! Refusals of `sestm_fit` (R-799; D-151).

use pt_text::error::TextError;
use pt_text::sestm::{sestm_fit, SestmParams};
use pt_text::tf::TermCounts;

/// One selected word per side, as in R-796.
const WORDS_PER_SIDE: usize = 1;
/// No frequency cut.
const KAPPA_ZERO: f64 = 0.0;
/// Penalty of the parameters; `sestm_fit` does not use it.
const LAMBDA: f64 = 5.0;
/// One label step of the R-796 articles.
const Y_STEP: f64 = 0.01;

fn counts(pairs: &[(&str, u32)]) -> TermCounts {
    pairs.iter().map(|(w, c)| ((*w).to_string(), *c)).collect()
}

fn params() -> SestmParams {
    SestmParams {
        words_per_side: WORDS_PER_SIDE,
        kappa_quantile: KAPPA_ZERO,
        lambda: LAMBDA,
    }
}

/// `good_n` articles of `good` with y 0.01.., `bad_n` of `bad` with y -0.01..
fn articles(good_n: i32, bad_n: i32) -> Vec<(TermCounts, f64)> {
    let good = (1..=good_n).map(|i| {
        (
            counts(&[("good", 2), ("neutral", 1)]),
            f64::from(i) * Y_STEP,
        )
    });
    let bad = (1..=bad_n).map(|i| {
        (
            counts(&[("bad", 2), ("neutral", 1)]),
            -f64::from(i) * Y_STEP,
        )
    });
    good.chain(bad).collect()
}

// R-799: nine articles are refused.
#[test]
fn nine_articles_give_too_few_articles() {
    assert_eq!(
        sestm_fit(&articles(5, 4), &params()).unwrap_err(),
        TextError::TooFewArticles
    );
}

// R-799: ten articles are accepted (boundary).
#[test]
fn ten_articles_give_a_model() {
    assert!(sestm_fit(&articles(5, 5), &params()).is_ok());
}

// R-799: an empty input is refused.
#[test]
fn empty_input_gives_too_few_articles() {
    assert_eq!(
        sestm_fit(&[], &params()).unwrap_err(),
        TextError::TooFewArticles
    );
}

// R-799: ten articles of which only nine hold a selected word are refused.
#[test]
fn ten_articles_with_nine_holding_a_selected_word_give_too_few_articles() {
    let mut input = articles(5, 4);
    input.push((counts(&[("other", 1)]), 0.03));
    assert_eq!(input.len(), 10);
    assert_eq!(
        sestm_fit(&input, &params()).unwrap_err(),
        TextError::TooFewArticles
    );
}

// R-799: ten articles with equal y (equal ranks) are singular.
#[test]
fn ten_articles_with_equal_labels_give_singular() {
    let input: Vec<(TermCounts, f64)> =
        articles(5, 5).into_iter().map(|(d, _)| (d, 0.02)).collect();
    assert_eq!(
        sestm_fit(&input, &params()).unwrap_err(),
        TextError::Singular
    );
}

// R-799: a NaN label is refused.
#[test]
fn a_nan_label_gives_non_finite() {
    let mut input = articles(5, 5);
    input[3].1 = f64::NAN;
    assert_eq!(
        sestm_fit(&input, &params()).unwrap_err(),
        TextError::NonFinite
    );
}

// R-799: an infinite label is refused as non-finite.
#[test]
fn an_infinite_label_gives_non_finite() {
    let mut input = articles(5, 5);
    input[0].1 = f64::INFINITY;
    assert_eq!(
        sestm_fit(&input, &params()).unwrap_err(),
        TextError::NonFinite
    );
}

// R-799: a NaN label in an input of nine articles still gives NonFinite.
#[test]
fn a_nan_label_among_nine_articles_gives_non_finite() {
    let mut input = articles(5, 4);
    input[0].1 = f64::NAN;
    assert_eq!(
        sestm_fit(&input, &params()).unwrap_err(),
        TextError::NonFinite
    );
}

// R-799: ten articles in which every word has f = 1/2 select no word, so no
// article holds a selected word.
#[test]
fn ten_articles_with_no_selected_word_give_too_few_articles() {
    let input: Vec<(TermCounts, f64)> = (1..=5)
        .flat_map(|i| {
            [
                (counts(&[("neutral", 1)]), f64::from(i) * Y_STEP),
                (counts(&[("neutral", 1)]), -f64::from(i) * Y_STEP),
            ]
        })
        .collect();
    assert_eq!(input.len(), 10);
    assert_eq!(
        sestm_fit(&input, &params()).unwrap_err(),
        TextError::TooFewArticles
    );
}
