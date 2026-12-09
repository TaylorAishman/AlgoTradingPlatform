//! Tests of `sestm_fit` (R-796, R-797, R-799; S167-F05, S167-F06, S167-D09,
//! S167-C012, S167-F10, S167-F23, S167-F24, S167-X23, D-151).

use pt_text::error::TextError;
use pt_text::sestm::{sestm_fit, SestmModel, SestmParams};
use pt_text::tf::TermCounts;

/// Tolerance for the normalised columns. R-797 states exact values (0.0 and
/// 1.0, each the quotient of a clipped entry by its own column sum), so only
/// rounding of that one division is allowed.
const COLUMN_TOLERANCE: f64 = 1e-12;

/// `kappa_quantile` of the R-796 first case.
const KAPPA_ZERO: f64 = 0.0;
/// `kappa_quantile` of the R-796 second case.
const KAPPA_HIGH: f64 = 0.9;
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

/// The ten articles of R-796: five good with y 0.01 to 0.05, five bad with
/// y -0.01 to -0.05.
fn ten_articles() -> Vec<(TermCounts, f64)> {
    let good = (1..=5).map(|i| (counts(&[("good", 2), ("neutral", 1)]), f64::from(i) * 0.01));
    let bad = (1..=5).map(|i| (counts(&[("bad", 2), ("neutral", 1)]), -f64::from(i) * 0.01));
    good.chain(bad).collect()
}

fn assert_close(actual: &[f64], expected: &[f64]) {
    assert_eq!(actual.len(), expected.len(), "length of {actual:?}");
    actual.iter().zip(expected).for_each(|(a, e)| {
        assert!(
            (a - e).abs() <= COLUMN_TOLERANCE,
            "{actual:?} vs {expected:?}"
        )
    });
}

// R-796: eq.(5) and eq.(7); `neutral` (f = 1/2) is not selected.
#[test]
fn sestm_fit_selects_one_word_per_side_and_not_neutral() {
    let model = sestm_fit(&ten_articles(), &params(1, KAPPA_ZERO)).expect("model");
    assert_eq!(model.words, vec!["bad".to_string(), "good".to_string()]);
}

// R-796: a word in one article is below the 0.9 quantile of the counts.
#[test]
fn sestm_fit_drops_a_rare_word_below_the_kappa_quantile() {
    let mut articles: Vec<(TermCounts, f64)> = (1..=5)
        .map(|i| (counts(&[("good", 2)]), f64::from(i) * 0.01))
        .chain((1..=5).map(|i| (counts(&[("bad", 2)]), -f64::from(i) * 0.01)))
        .collect();
    articles.push((counts(&[("rare", 1)]), 0.03));

    let with_kappa = sestm_fit(&articles, &params(2, KAPPA_HIGH)).expect("model");
    assert!(
        !with_kappa.words.iter().any(|w| w == "rare"),
        "{:?}",
        with_kappa.words
    );

    // Without the kappa cut the same word is selected, so kappa is the cause.
    let without: SestmModel = sestm_fit(&articles, &params(2, KAPPA_ZERO)).expect("model");
    assert!(
        without.words.iter().any(|w| w == "rare"),
        "{:?}",
        without.words
    );
}

// R-797: eq.(A.1), eq.(A.2); negatives clipped, columns normalised.
// The pre-clip matrix is asserted by the unit test in `src/sestm.rs`.
#[test]
fn sestm_fit_clips_negatives_and_normalises_each_column() {
    let model = sestm_fit(&ten_articles(), &params(1, KAPPA_ZERO)).expect("model");
    assert_close(&model.o_plus, &[0.0, 1.0]);
    assert_close(&model.o_minus, &[1.0, 0.0]);
}

// R-799: all ranks equal, so W W' is singular.
#[test]
fn sestm_fit_refuses_equal_labels_as_singular() {
    let equal: Vec<_> = ten_articles().into_iter().map(|(d, _)| (d, 0.02)).collect();
    assert_eq!(
        sestm_fit(&equal, &params(1, KAPPA_ZERO)).unwrap_err(),
        TextError::Singular
    );
}
