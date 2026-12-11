//! As-built rule tests of `sestm_fit` and `sestm_score` (R-918, R-919,
//! R-920, R-921, R-922, R-923; D-204, D-205, D-206, D-151, S167-D09,
//! S167-C012, S167-F05, S167-F10, S167-F23, S167-F25).

use pt_text::error::TextError;
use pt_text::sestm::{sestm_fit, sestm_score, SestmModel, SestmParams};
use pt_text::tf::TermCounts;

/// Tolerance of the six-decimal column values of R-919 and R-921.
const COLUMN_TOL: f64 = 1e-6;
/// Tolerance of the column sums of R-919.
const SUM_TOL: f64 = 1e-12;
/// Tolerance of the score of R-923 equal to 0.5.
const HALF_TOL: f64 = 5e-7;
/// Tolerance of the six-decimal scores of R-923.
const SCORE_TOL: f64 = 1e-5;
/// Penalty of the fit parameters; `sestm_fit` does not use it.
const LAMBDA: f64 = 5.0;

fn counts(pairs: &[(&str, u32)]) -> TermCounts {
    pairs.iter().map(|(w, c)| ((*w).to_string(), *c)).collect()
}

fn params(words_per_side: usize, kappa_quantile: f64) -> SestmParams {
    SestmParams {
        words_per_side,
        kappa_quantile,
        lambda: LAMBDA,
    }
}

fn strings(words: &[&str]) -> Vec<String> {
    words.iter().map(|w| (*w).to_string()).collect()
}

fn assert_close(actual: &[f64], expected: &[f64], tol: f64) {
    assert_eq!(actual.len(), expected.len(), "{actual:?} vs {expected:?}");
    for (a, e) in actual.iter().zip(expected) {
        assert!((a - e).abs() <= tol, "{actual:?} vs {expected:?}");
    }
}

/// The twelve articles of R-918.
fn twelve_articles() -> Vec<(TermCounts, f64)> {
    let mut articles = Vec::new();
    for i in 1..=6u32 {
        let mut pairs = vec![("cc", 1)];
        if i <= 2 {
            pairs.push(("aa", 1));
        }
        if i <= 3 {
            pairs.push(("ee", 1));
        }
        articles.push((counts(&pairs), f64::from(i) * 0.01));
    }
    for i in 1..=6u32 {
        let mut pairs = vec![("dd", 1)];
        if i <= 3 {
            pairs.push(("bb", 1));
            pairs.push(("ee", 1));
        }
        articles.push((counts(&pairs), -f64::from(i) * 0.01));
    }
    articles
}

fn fit_words(articles: &[(TermCounts, f64)], per_side: usize, kappa: f64) -> Vec<String> {
    sestm_fit(articles, &params(per_side, kappa))
        .expect("fit")
        .words
}

// R-918: kappa by linear interpolation; k_j equal to kappa passes.
#[test]
fn kappa_is_interpolated_between_order_statistics() {
    let articles = twelve_articles();
    let cases: [(f64, &[&str]); 5] = [
        (0.0, &["aa", "bb", "cc", "dd"]),
        (0.125, &["bb", "cc", "dd"]),
        (0.25, &["bb", "cc", "dd"]),
        (0.3125, &["cc", "dd"]),
        (0.375, &["cc", "dd"]),
    ];
    for (kappa, expected) in cases {
        assert_eq!(fit_words(&articles, 2, kappa), strings(expected), "{kappa}");
    }
}

// R-919: ascending byte order, columns aligned with words, a short side
// takes all its candidates.
#[test]
fn words_are_in_byte_order_with_aligned_columns() {
    let articles = twelve_articles();
    let model = sestm_fit(&articles, &params(2, 0.0)).expect("fit");
    assert_eq!(model.words, strings(&["aa", "bb", "cc", "dd"]));
    assert_close(
        &model.o_plus,
        &[0.098958, 0.031250, 0.869792, 0.0],
        COLUMN_TOL,
    );
    assert_close(
        &model.o_minus,
        &[0.027933, 0.167598, 0.0, 0.804469],
        COLUMN_TOL,
    );
    assert!((model.o_plus.iter().sum::<f64>() - 1.0).abs() <= SUM_TOL);
    assert!((model.o_minus.iter().sum::<f64>() - 1.0).abs() <= SUM_TOL);

    let wider = sestm_fit(&articles, &params(3, 0.0)).expect("fit");
    assert_eq!(wider.words, model.words);
    assert_close(&wider.o_plus, &model.o_plus, SUM_TOL);
    assert_close(&wider.o_minus, &model.o_minus, SUM_TOL);
}

// R-919: a plus side with the one candidate cc.
#[test]
fn a_side_with_one_candidate_takes_it() {
    let model = sestm_fit(&twelve_articles(), &params(2, 0.125)).expect("fit");
    assert_eq!(model.words, strings(&["bb", "cc", "dd"]));
    assert_close(&model.o_plus, &[0.031250, 0.968750, 0.0], COLUMN_TOL);
    assert_close(&model.o_minus, &[0.172414, 0.0, 0.827586], COLUMN_TOL);
}

// R-920: a label of 0 is not positive.
#[test]
fn a_label_of_zero_is_not_positive() {
    let mut articles: Vec<(TermCounts, f64)> = Vec::new();
    articles.extend((1..=5u32).map(|i| (counts(&[("good", 2)]), f64::from(i) * 0.01)));
    articles.extend((1..=5u32).map(|i| (counts(&[("bad", 2)]), -f64::from(i) * 0.01)));
    articles.push((counts(&[("good", 1), ("edge", 1)]), 0.06));
    articles.push((counts(&[("bad", 1), ("edge", 1)]), 0.0));
    assert_eq!(fit_words(&articles, 2, 0.0), strings(&["bad", "good"]));
}

// R-920: a word with the count 0 is absent.
#[test]
fn a_word_with_count_zero_is_absent() {
    let articles: Vec<(TermCounts, f64)> = twelve_articles()
        .into_iter()
        .map(|(mut doc, y)| {
            doc.insert("zz".to_string(), 0);
            (doc, y)
        })
        .collect();
    assert_eq!(fit_words(&articles, 2, 0.25), strings(&["bb", "cc", "dd"]));
    let plain = sestm_fit(&twelve_articles(), &params(2, 0.25)).expect("fit");
    let keyed = sestm_fit(&articles, &params(2, 0.25)).expect("fit");
    assert_eq!(keyed.words, plain.words);
    assert_close(&keyed.o_plus, &plain.o_plus, SUM_TOL);
    assert_close(&keyed.o_minus, &plain.o_minus, SUM_TOL);
}

// R-921: tied labels take the mean of the ranks they span.
#[test]
fn tied_labels_take_the_mean_rank() {
    let ys = [
        0.03, 0.03, 0.03, 0.01, 0.02, -0.01, -0.01, -0.02, -0.03, -0.04,
    ];
    let docs = [
        counts(&[("up", 1), ("mix", 1)]),
        counts(&[("up", 1), ("mix", 1)]),
        counts(&[("up", 2)]),
        counts(&[("up", 2)]),
        counts(&[("up", 2)]),
        counts(&[("down", 1), ("mix", 3)]),
        counts(&[("down", 2)]),
        counts(&[("down", 2)]),
        counts(&[("down", 2)]),
        counts(&[("down", 2)]),
    ];
    let articles: Vec<(TermCounts, f64)> = docs.into_iter().zip(ys).collect();
    let model = sestm_fit(&articles, &params(2, 0.0)).expect("fit");
    assert_eq!(model.words, strings(&["down", "mix", "up"]));
    assert_close(&model.o_plus, &[0.0, 0.266751, 0.733249], COLUMN_TOL);
    assert_close(&model.o_minus, &[1.0, 0.0, 0.0], COLUMN_TOL);
}

/// The eleven articles of R-922: ten fillers and one `good`.
fn filler_articles() -> Vec<(TermCounts, f64)> {
    let ys = [
        0.01, -0.01, 0.02, -0.02, 0.03, -0.03, 0.04, -0.04, 0.05, -0.05,
    ];
    let mut articles: Vec<(TermCounts, f64)> = ys
        .into_iter()
        .map(|y| (counts(&[("filler", 1)]), y))
        .collect();
    articles.push((counts(&[("good", 1)]), 0.06));
    articles
}

// R-922: one kept article is TooFewArticles, not Singular.
#[test]
fn one_kept_article_is_too_few_articles() {
    assert_eq!(
        sestm_fit(&filler_articles(), &params(1, 0.0)),
        Err(TextError::TooFewArticles)
    );
}

// R-922: two kept articles of distinct ranks are TooFewArticles.
#[test]
fn two_kept_articles_are_too_few_articles() {
    let mut articles = filler_articles();
    articles.push((counts(&[("good", 1)]), 0.07));
    assert_eq!(
        sestm_fit(&articles, &params(1, 0.0)),
        Err(TextError::TooFewArticles)
    );
}

// R-922: a NaN label wins over every other refusal.
#[test]
fn a_nan_label_wins_over_too_few_articles() {
    let mut articles = filler_articles();
    if let Some(last) = articles.last_mut() {
        last.1 = f64::NAN;
    }
    assert_eq!(
        sestm_fit(&articles, &params(1, 0.0)),
        Err(TextError::NonFinite)
    );
}

fn void_model() -> SestmModel {
    SestmModel {
        words: strings(&["bad", "good", "void"]),
        o_plus: vec![0.0, 1.0, 0.0],
        o_minus: vec![1.0, 0.0, 0.0],
    }
}

fn score(pairs: &[(&str, u32)], lambda: f64) -> Option<f64> {
    sestm_score(&void_model(), &counts(pairs), lambda)
}

fn assert_score(actual: Option<f64>, expected: f64, tol: f64) {
    let value = actual.expect("a score");
    assert!((value - expected).abs() <= tol, "{value} vs {expected}");
}

// R-923: a zero-column word counts in s; a document of such words scores 0.5.
#[test]
fn zero_column_words_alone_score_one_half() {
    assert_score(score(&[("void", 3)], 5.0), 0.5, HALF_TOL);
    assert_score(score(&[("void", 1)], 0.5), 0.5, HALF_TOL);
}

// R-923: void is counted in s (11/21, not 0.545455).
#[test]
fn a_zero_column_word_counts_in_s() {
    assert_score(score(&[("good", 1), ("void", 1)], 5.0), 0.523810, SCORE_TOL);
    assert_score(score(&[("bad", 1), ("void", 3)], 1.0), 0.444444, SCORE_TOL);
}

// R-923: no model word occurs: None.
#[test]
fn a_count_of_zero_or_an_empty_document_scores_none() {
    assert_eq!(score(&[("good", 0)], 5.0), None);
    assert_eq!(score(&[], 5.0), None);
}
