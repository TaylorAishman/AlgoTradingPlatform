//! SESTM sentiment model: fit and score.

use std::collections::{BTreeMap, BTreeSet};

use crate::error::TextError;
use crate::tf::TermCounts;

/// Fewest articles a fit accepts, before and after dropping the articles
/// that hold no selected word (R-799; D-151).
const MIN_ARTICLES: usize = 10;

/// Fewest kept articles for which `W W'` can have rank 2; below it the
/// system is singular whatever the labels.
const MIN_RANK_TWO_ARTICLES: usize = 2;

/// Relative tolerance of the singularity test of `W W'`: the system is
/// singular when `|det| <= SINGULAR_TOLERANCE * a * c` for the diagonal
/// entries `a`, `c` (R-799).
const SINGULAR_TOLERANCE: f64 = 1e-12;

/// Parameters of `sestm_fit` and `sestm_score` (Arch 6.8; D-151).
#[derive(Debug, Clone, PartialEq)]
pub struct SestmParams {
    /// Number of words selected on each side (eq.(7) with a fixed count).
    pub words_per_side: usize,
    /// Quantile of the article counts `k_j` below which a word is dropped.
    pub kappa_quantile: f64,
    /// Penalty of the score (eq.(A.3)); `sestm_fit` does not use it.
    pub lambda: f64,
}

/// A fitted SESTM model: the selected words in word order and the
/// normalised columns of the topic matrix `O`, one entry per word.
#[derive(Debug, Clone, PartialEq)]
pub struct SestmModel {
    pub words: Vec<String>,
    pub o_plus: Vec<f64>,
    pub o_minus: Vec<f64>,
}

/// Fits the SESTM model of Arch 6.8 "`sestm_fit`" on `(d_i, y_i)` articles
/// (R-796, R-797, R-799; S167-F05, S167-F06, S167-D09, S167-C012, S167-F10,
/// S167-F23, S167-F24, S167-X23).
///
/// Errors: a non-finite `y` gives `NonFinite`; fewer than 10 articles gives
/// `TooFewArticles`; 0 or 1 kept articles (articles holding a selected word)
/// give `TooFewArticles`; a singular `W W'` over the kept articles gives
/// `Singular`; otherwise fewer than 10 kept articles gives `TooFewArticles`.
pub fn sestm_fit(articles: &[(TermCounts, f64)], p: &SestmParams) -> Result<SestmModel, TextError> {
    if articles.iter().any(|(_, y)| !y.is_finite()) {
        return Err(TextError::NonFinite);
    }
    if articles.len() < MIN_ARTICLES {
        return Err(TextError::TooFewArticles);
    }

    let words = select_words(articles, p);
    let probs = rank_probabilities(articles);
    let rows = topic_rows(articles, &probs, &words)?;

    // Negatives clipped to 0, then each column normalised.
    let clipped: Vec<(f64, f64)> = rows
        .iter()
        .map(|(plus, minus)| (plus.max(0.0), minus.max(0.0)))
        .collect();
    let plus_sum: f64 = clipped.iter().map(|(plus, _)| plus).sum();
    let minus_sum: f64 = clipped.iter().map(|(_, minus)| minus).sum();
    Ok(SestmModel {
        o_plus: clipped.iter().map(|(plus, _)| plus / plus_sum).collect(),
        o_minus: clipped.iter().map(|(_, minus)| minus / minus_sum).collect(),
        words,
    })
}

/// The rank probabilities `p_i = rank(y_i) / n` of all `n` articles, in
/// input order.
fn rank_probabilities(articles: &[(TermCounts, f64)]) -> Vec<f64> {
    let n = articles.len() as f64;
    let labels: Vec<f64> = articles.iter().map(|(_, y)| *y).collect();
    average_ranks(&labels)
        .into_iter()
        .map(|rank| rank / n)
        .collect()
}

/// The rows `(O+_j, O-_j)` of `O = D W' (W W')^-1` before clipping, one per
/// word of `words`, over the articles holding a word of `words`; `probs`
/// holds the `p_i` of `articles` (eq.(A.1), eq.(A.2)).
fn topic_rows(
    articles: &[(TermCounts, f64)],
    probs: &[f64],
    words: &[String],
) -> Result<Vec<(f64, f64)>, TextError> {
    // Kept articles: s_i > 0, with d~_i = d_i / s_i over the selected words.
    let kept: Vec<(Vec<f64>, f64)> = articles
        .iter()
        .zip(probs)
        .filter_map(|((doc, _), prob)| normalised_counts(doc, words).map(|d| (d, *prob)))
        .collect();
    // W W' of 0 or 1 article is singular whatever the labels, so too few
    // articles is the cause there (R-799).
    if kept.len() < MIN_RANK_TWO_ARTICLES {
        return Err(TextError::TooFewArticles);
    }

    // W W' = [[a, b], [b, c]] with W = [p; 1 - p].
    let a: f64 = kept.iter().map(|(_, q)| q * q).sum();
    let b: f64 = kept.iter().map(|(_, q)| q * (1.0 - q)).sum();
    let c: f64 = kept.iter().map(|(_, q)| (1.0 - q) * (1.0 - q)).sum();
    let det = a * c - b * b;
    if det.abs() <= SINGULAR_TOLERANCE * a * c {
        return Err(TextError::Singular);
    }
    if kept.len() < MIN_ARTICLES {
        return Err(TextError::TooFewArticles);
    }

    let rows: Vec<(f64, f64)> = (0..words.len())
        .map(|j| {
            let x: f64 = kept.iter().map(|(d, q)| d[j] * q).sum();
            let z: f64 = kept.iter().map(|(d, q)| d[j] * (1.0 - q)).sum();
            ((x * c - z * b) / det, (z * a - x * b) / det)
        })
        .collect();
    Ok(rows)
}

/// Lower end of the search interval of `sestm_score`.
const SCORE_LOWER: f64 = 0.001;

/// Upper end of the search interval of `sestm_score`.
const SCORE_UPPER: f64 = 0.999;

/// Width at which the golden-section search of `sestm_score` stops
/// (Arch 6.8: "to `1e-6`").
const SCORE_TOLERANCE: f64 = 1e-6;

/// `(sqrt(5) - 1) / 2`, the interval share kept by each golden-section step.
const GOLDEN_RATIO_CONJUGATE: f64 = 0.618_033_988_749_894_8;

/// Scores `doc` with `model` by the penalised likelihood of eq.(A.3)
/// (Arch 6.8 "`sestm_score`"; R-798; S167-F25, S167-R054): the `p` in
/// `[0.001, 0.999]` that maximises
/// `s^-1 sum_j d_j log(p O+_j + (1 - p) O-_j) + lambda log(p (1 - p))`,
/// found by golden-section search to `1e-6`. `s` is the summed count of the
/// model words in `doc`; words with `O+_j = O-_j = 0` are skipped.
///
/// Returns `None` when no model word occurs in `doc`.
pub fn sestm_score(model: &SestmModel, doc: &TermCounts, lambda: f64) -> Option<f64> {
    // (d_j, O+_j, O-_j) of each model word that occurs in `doc`.
    let terms: Vec<(f64, f64, f64)> = model
        .words
        .iter()
        .zip(model.o_plus.iter().zip(&model.o_minus))
        .filter_map(|(word, (plus, minus))| {
            let count = doc.get(word).copied().map_or(0.0, f64::from);
            (count > 0.0).then_some((count, *plus, *minus))
        })
        .collect();
    let total: f64 = terms.iter().map(|(count, _, _)| count).sum();
    if total <= 0.0 {
        return None;
    }

    let objective = |p: f64| -> f64 {
        let likelihood: f64 = terms
            .iter()
            .filter(|(_, plus, minus)| *plus != 0.0 || *minus != 0.0)
            .map(|(count, plus, minus)| count * (p * plus + (1.0 - p) * minus).ln())
            .sum();
        likelihood / total + lambda * (p * (1.0 - p)).ln()
    };

    // Golden-section search for the maximum of `objective`.
    let mut lower = SCORE_LOWER;
    let mut upper = SCORE_UPPER;
    let mut left = upper - GOLDEN_RATIO_CONJUGATE * (upper - lower);
    let mut right = lower + GOLDEN_RATIO_CONJUGATE * (upper - lower);
    let mut left_value = objective(left);
    let mut right_value = objective(right);
    while upper - lower > SCORE_TOLERANCE {
        if left_value >= right_value {
            upper = right;
            right = left;
            right_value = left_value;
            left = upper - GOLDEN_RATIO_CONJUGATE * (upper - lower);
            left_value = objective(left);
        } else {
            lower = left;
            left = right;
            left_value = right_value;
            right = lower + GOLDEN_RATIO_CONJUGATE * (upper - lower);
            right_value = objective(right);
        }
    }
    Some((lower + upper) / 2.0)
}

/// Article count and positive-label count of one word.
#[derive(Default)]
struct WordStats {
    articles: usize,
    positive: usize,
}

/// The selected words in word order: the `words_per_side` candidates with
/// the greatest `f_j > 1/2` and those with the least `f_j < 1/2`, ties by
/// word order; candidates have `k_j >= kappa` (eq.(5), eq.(7)).
fn select_words(articles: &[(TermCounts, f64)], p: &SestmParams) -> Vec<String> {
    let mut stats: BTreeMap<&str, WordStats> = BTreeMap::new();
    for (doc, y) in articles {
        for word in doc.iter().filter(|(_, count)| **count > 0).map(|(w, _)| w) {
            let entry = stats.entry(word.as_str()).or_default();
            entry.articles += 1;
            if *y > 0.0 {
                entry.positive += 1;
            }
        }
    }

    let counts: Vec<f64> = stats.values().map(|s| s.articles as f64).collect();
    let kappa = quantile(&counts, p.kappa_quantile);

    // (word, f_j, positive side) of each candidate, in word order.
    let candidates: Vec<(&str, f64, bool)> = stats
        .iter()
        .filter(|(_, s)| s.articles as f64 >= kappa && 2 * s.positive != s.articles)
        .map(|(word, s)| {
            let share = s.positive as f64 / s.articles as f64;
            (*word, share, 2 * s.positive > s.articles)
        })
        .collect();

    // Stable sorts keep word order among equal shares.
    let mut plus: Vec<(&str, f64, bool)> = candidates.iter().copied().filter(|c| c.2).collect();
    plus.sort_by(|x, y| y.1.total_cmp(&x.1));
    let mut minus: Vec<(&str, f64, bool)> = candidates.iter().copied().filter(|c| !c.2).collect();
    minus.sort_by(|x, y| x.1.total_cmp(&y.1));

    let selected: BTreeSet<&str> = plus
        .iter()
        .take(p.words_per_side)
        .chain(minus.iter().take(p.words_per_side))
        .map(|c| c.0)
        .collect();
    selected.into_iter().map(str::to_string).collect()
}

/// `d_i / s_i` over `words`, with `s_i` the summed count of the selected
/// words in `doc`; `None` when `s_i = 0`.
fn normalised_counts(doc: &TermCounts, words: &[String]) -> Option<Vec<f64>> {
    let counts: Vec<f64> = words
        .iter()
        .map(|w| doc.get(w).copied().map_or(0.0, f64::from))
        .collect();
    let total: f64 = counts.iter().sum();
    if total > 0.0 {
        Some(counts.iter().map(|count| count / total).collect())
    } else {
        None
    }
}

/// The `q` quantile of `values` by linear interpolation between the order
/// statistics at position `q * (len - 1)`; 0 for no values.
fn quantile(values: &[f64], q: f64) -> f64 {
    let mut sorted = values.to_vec();
    sorted.sort_by(f64::total_cmp);
    let Some(last) = sorted.len().checked_sub(1) else {
        return 0.0;
    };
    let position = q * last as f64;
    let lower = (0..=last)
        .rev()
        .find(|i| *i as f64 <= position)
        .unwrap_or(0);
    let upper = (lower + 1).min(last);
    sorted[lower] + (position - lower as f64) * (sorted[upper] - sorted[lower])
}

/// The 1-based ascending ranks of `values`, in input order; tied values
/// share the mean of the ranks they span (Arch 6.5 `average_ranks`).
fn average_ranks(values: &[f64]) -> Vec<f64> {
    let mut order: Vec<usize> = (0..values.len()).collect();
    order.sort_by(|a, b| values[*a].total_cmp(&values[*b]));

    let mut ranks = vec![0.0; values.len()];
    let mut start = 0;
    while start < order.len() {
        let mut end = start + 1;
        while end < order.len() && values[order[end]] == values[order[start]] {
            end += 1;
        }
        // Positions start..end hold the 1-based ranks start + 1 ..= end.
        let rank = (start + 1 + end) as f64 / 2.0;
        for index in &order[start..end] {
            ranks[*index] = rank;
        }
        start = end;
    }
    ranks
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Tolerance of the R-797 acceptance values, which are stated to six
    /// decimals.
    const R797_TOLERANCE: f64 = 1e-6;

    fn counts(pairs: &[(&str, u32)]) -> TermCounts {
        pairs.iter().map(|(w, c)| ((*w).to_string(), *c)).collect()
    }

    /// The ten articles of R-796.
    fn ten_articles() -> Vec<(TermCounts, f64)> {
        let good = (1..=5).map(|i| (counts(&[("good", 2), ("neutral", 1)]), f64::from(i) * 0.01));
        let bad = (1..=5).map(|i| (counts(&[("bad", 2), ("neutral", 1)]), -f64::from(i) * 0.01));
        good.chain(bad).collect()
    }

    fn assert_close(actual: f64, expected: f64) {
        assert!(
            (actual - expected).abs() <= R797_TOLERANCE,
            "{actual} vs {expected}"
        );
    }

    // R-797: the ranks and the topic matrix before clipping.
    #[test]
    fn rank_probabilities_and_topic_rows_give_the_r797_ranks_and_pre_clip_matrix() {
        let articles = ten_articles();
        let params = SestmParams {
            words_per_side: 1,
            kappa_quantile: 0.0,
            lambda: 5.0,
        };
        let words = select_words(&articles, &params);
        assert_eq!(words, vec!["bad".to_string(), "good".to_string()]);

        let probs = rank_probabilities(&articles);
        let rows = topic_rows(&articles, &probs, &words).expect("rows");
        let expected_probs = [0.6, 0.7, 0.8, 0.9, 1.0, 0.5, 0.4, 0.3, 0.2, 0.1];
        assert_eq!(probs.len(), expected_probs.len());
        for (actual, expected) in probs.iter().zip(expected_probs) {
            assert_close(*actual, expected);
        }

        // Rows bad, good; columns plus, minus.
        let expected_rows = [(-0.181818, 1.333333), (1.181818, -0.333333)];
        assert_eq!(rows.len(), expected_rows.len());
        for (actual, expected) in rows.iter().zip(expected_rows) {
            assert_close(actual.0, expected.0);
            assert_close(actual.1, expected.1);
        }
    }
}
