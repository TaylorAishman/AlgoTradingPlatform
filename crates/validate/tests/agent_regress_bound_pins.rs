//! The no-variation bound of `regress` (R-1072, D-357 as amended by decisions.md "Revision 26" A5).
//!
//! A baseline is without variation, and the fit is `None`, when
//! `sxx <= n * f64::EPSILON * sum(x_i^2)` or `sxx` is not finite.

use pt_validate::agent_eval::regress;

const Y: [f64; 3] = [0.0, 0.01, 0.02];

fn h(k: i32) -> f64 {
    2f64.powi(-k)
}

#[test]
fn baseline_just_below_the_bound_gives_none() {
    // R-1072 (1): sxx about 1.5e-16, the bound about 2.0e-15.
    assert!(regress(&Y, &[1.0, 1.0, 1.0 + h(26)]).is_none());
}

#[test]
fn baseline_just_above_the_bound_gives_a_fit_of_three_points() {
    // R-1072 (2): sxx about 9.5e-15, above the bound of about 2.0e-15.
    let r = regress(&Y, &[1.0, 1.0, 1.0 + h(23)]).expect("sxx is above the bound");
    assert_eq!(r.n, 3);
}

#[test]
fn the_bound_scales_with_the_sum_of_squares() {
    // R-1072 (3): sxx about 9.5e-21 against a bound of about 2.0e-21.
    let r =
        regress(&Y, &[1e-3, 1e-3, 1e-3 * (1.0 + h(23))]).expect("sxx is above the scaled bound");
    assert_eq!(r.n, 3);
}

#[test]
fn constant_baseline_with_an_inexact_mean_gives_none() {
    // R-1072 (4): 0.1 has no exact binary mean, so sxx is a rounding residue or 0.
    assert!(regress(&Y, &[0.1, 0.1, 0.1]).is_none());
}

#[test]
fn baseline_whose_sxx_overflows_gives_none() {
    // R-1072 (5): the squares of 1e200 overflow, so sxx is not finite.
    assert!(regress(&Y, &[1e200, -1e200, 0.0]).is_none());
}
