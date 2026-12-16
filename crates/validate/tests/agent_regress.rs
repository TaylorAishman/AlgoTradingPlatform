//! `regress` of two given return series (R-1057, D-357, decisions.md "Revision 23" A15, A18).

use pt_stats::ols::ols;
use pt_validate::agent_eval::{regress, Regression};

const X: [f64; 4] = [-0.03, -0.01, 0.01, 0.03];
const TOL: f64 = 1e-9;
// The expected alpha_t of R-1057 (4) is sqrt(8) given to ten decimals.
const T_TOL: f64 = 1e-6;

fn fit(y: &[f64], x: &[f64]) -> Regression {
    regress(y, x).expect("a fit exists")
}

fn assert_close(actual: f64, expected: f64, tol: f64, what: &str) {
    assert!(
        (actual - expected).abs() <= tol,
        "{what}: {actual} is not within {tol} of {expected}"
    );
}

#[test]
fn exactly_half_the_baseline_gives_beta_half_and_zero_alpha() {
    // R-1057 (1)
    let r = fit(&[-0.015, -0.005, 0.005, 0.015], &X);
    assert_close(r.beta, 0.5, TOL, "beta");
    assert_close(r.alpha, 0.0, TOL, "alpha");
    assert_close(r.alpha_t, 0.0, TOL, "alpha_t");
    assert_eq!(r.n, 4);
}

#[test]
fn identical_series_give_slope_one() {
    // R-1057 (2)
    let r = fit(&X, &X);
    assert_close(r.beta, 1.0, TOL, "beta");
    assert_close(r.alpha, 0.0, TOL, "alpha");
    assert_close(r.alpha_t, 0.0, TOL, "alpha_t");
}

#[test]
fn an_agent_of_zeros_gives_zero_beta_alpha_and_t() {
    // R-1057 (3)
    let r = fit(&[0.0; 4], &X);
    assert_close(r.beta, 0.0, TOL, "beta");
    assert_close(r.alpha, 0.0, TOL, "alpha");
    assert_close(r.alpha_t, 0.0, TOL, "alpha_t");
    assert_eq!(r.n, 4);
}

#[test]
fn a_fit_with_residuals_reports_the_t_statistic_of_the_intercept() {
    // R-1057 (4)
    let y = [-0.012, -0.004, 0.006, 0.018];
    let r = fit(&y, &X);
    assert_close(r.beta, 0.5, TOL, "beta");
    assert_close(r.alpha, 0.002, TOL, "alpha");
    assert_close(r.alpha_t, 2.8284271247, T_TOL, "alpha_t");
    assert_eq!(r.n, 4);
    let o = ols(&y, &X).expect("ols fits");
    assert_close(r.alpha, o.alpha, TOL, "alpha vs ols");
    assert_close(r.beta, o.beta, TOL, "beta vs ols");
    assert_close(r.alpha_t, o.alpha_t, TOL, "alpha_t vs ols");
}

#[test]
fn three_points_are_enough_for_a_fit() {
    // R-1057 (5)
    let r = fit(&[-0.005, 0.0, 0.005], &[-0.01, 0.0, 0.01]);
    assert_close(r.beta, 0.5, TOL, "beta");
    assert_eq!(r.n, 3);
}

#[test]
fn two_points_give_none() {
    // R-1057 (6)
    assert_eq!(regress(&[0.01, 0.02], &[0.01, 0.03]), None);
}

#[test]
fn unequal_lengths_give_none() {
    // R-1057 (6)
    assert_eq!(regress(&[0.01, 0.02, 0.03], &X), None);
}

#[test]
fn a_baseline_without_variation_gives_none() {
    // R-1057 (6)
    assert_eq!(regress(&X[..3], &[0.01, 0.01, 0.01]), None);
}

#[test]
fn a_nan_in_the_agent_series_gives_none() {
    // R-1057 (6)
    assert_eq!(regress(&[0.01, f64::NAN, 0.02, 0.03], &X), None);
}

#[test]
fn an_infinite_baseline_gives_none() {
    // R-1057 (6)
    assert_eq!(
        regress(&[0.01, 0.02, 0.03, 0.04], &[0.0, f64::INFINITY, 0.01, 0.02]),
        None
    );
}

#[test]
fn two_empty_slices_give_none() {
    // R-1057 (6)
    assert_eq!(regress(&[], &[]), None);
}

#[test]
fn a_constant_baseline_with_an_inexact_mean_gives_none() {
    // R-1057 (6), R-850: the mean of 0.1 three times is not exact in binary, so the
    // computed sum of squared deviations is a rounding error, not zero.
    assert_eq!(regress(&[0.0, 0.01, 0.02], &[0.1, 0.1, 0.1]), None);
    let agent: Vec<f64> = (0..9).map(|i| f64::from(i) * 0.001).collect();
    assert_eq!(regress(&agent, &[1e-4; 9]), None);
}
