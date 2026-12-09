//! R-810: `erc_weights` (Arch 6.8 `erc-v1`; S147-D12, S147-D13, S147-F101, S147-F103, S147-F106, D-146).

use pt_strategy::erc::erc_weights;

/// R-810 states 1e-8 for the diagonal case and the risk-contribution check.
const TOL: f64 = 1e-8;
/// The fallback is a closed form of the inputs; 1e-12 is the tightest sensible bound.
const EXACT: f64 = 1e-12;

fn corr_cov(vols: &[f64], rho: f64) -> Vec<Vec<f64>> {
    (0..vols.len())
        .map(|i| {
            (0..vols.len())
                .map(|j| {
                    if i == j {
                        vols[i] * vols[i]
                    } else {
                        rho * vols[i] * vols[j]
                    }
                })
                .collect()
        })
        .collect()
}

// R-810 (S147-D13): diagonal covariance gives inverse-volatility weights.
#[test]
fn diagonal_covariance_gives_4_2_1_sevenths_and_converges() {
    let cov = vec![
        vec![0.01, 0.0, 0.0],
        vec![0.0, 0.04, 0.0],
        vec![0.0, 0.0, 0.16],
    ];
    let r = erc_weights(&cov);
    assert!(r.converged);
    assert_eq!(r.weights.len(), 3);
    for (w, e) in r.weights.iter().zip([4.0 / 7.0, 2.0 / 7.0, 1.0 / 7.0]) {
        assert!((w - e).abs() < TOL, "{w} vs {e}");
    }
}

// R-810 (S147-D12, S147-F101): equal risk contributions at correlation 0.5.
#[test]
fn equal_correlation_weights_have_equal_risk_contributions_and_sum_to_one() {
    let cov = corr_cov(&[0.1, 0.2, 0.3], 0.5);
    let r = erc_weights(&cov);
    assert!(r.converged);
    let x = &r.weights;
    assert_eq!(x.len(), 3);
    assert!((x.iter().sum::<f64>() - 1.0).abs() < TOL);
    let sx: Vec<f64> = (0..3)
        .map(|i| (0..3).map(|j| cov[i][j] * x[j]).sum())
        .collect();
    let var: f64 = (0..3).map(|i| x[i] * sx[i]).sum();
    for i in 0..3 {
        let rc = x[i] * sx[i] / var;
        assert!((rc - 1.0 / 3.0).abs() < TOL, "asset {i}: {rc}");
    }
}

// R-810 (S147-F106): a non-positive beta at the start falls back to inverse volatility.
#[test]
fn non_positive_beta_falls_back_to_inverse_volatility_unconverged() {
    // sigma = 1, 2, correlation -1: (Sigma x)_1 at x = (1/2, 1/2) is -1/2, so beta_1 < 0.
    let cov = vec![vec![1.0, -2.0], vec![-2.0, 4.0]];
    let r = erc_weights(&cov);
    assert!(!r.converged);
    assert_eq!(r.weights.len(), 2);
    assert!((r.weights[0] - 2.0 / 3.0).abs() < EXACT);
    assert!((r.weights[1] - 1.0 / 3.0).abs() < EXACT);
}

// R-810: a 1 by 1 matrix gives [1].
#[test]
fn one_by_one_matrix_gives_weight_one() {
    let r = erc_weights(&[vec![0.04]]);
    assert_eq!(r.weights.len(), 1);
    assert!((r.weights[0] - 1.0).abs() < EXACT, "{:?}", r.weights);
}

// R-810 edge row "non-finite entry": a NaN entry gives the fallback, unconverged.
#[test]
fn nan_entry_falls_back_to_inverse_volatility_unconverged() {
    // sigma = 1, 2: the fallback is 2/3, 1/3.
    let cov = vec![vec![1.0, f64::NAN], vec![f64::NAN, 4.0]];
    let r = erc_weights(&cov);
    assert!(!r.converged);
    assert_eq!(r.weights.len(), 2);
    assert!((r.weights[0] - 2.0 / 3.0).abs() < EXACT, "{:?}", r.weights);
    assert!((r.weights[1] - 1.0 / 3.0).abs() < EXACT, "{:?}", r.weights);
}

// R-810 edge row "non-finite entry": an infinite entry gives the fallback, unconverged.
#[test]
fn infinite_entry_falls_back_to_inverse_volatility_unconverged() {
    // sigma = 1, 2: the fallback is 2/3, 1/3.
    let cov = vec![vec![1.0, f64::INFINITY], vec![f64::INFINITY, 4.0]];
    let r = erc_weights(&cov);
    assert!(!r.converged);
    assert_eq!(r.weights.len(), 2);
    assert!((r.weights[0] - 2.0 / 3.0).abs() < EXACT, "{:?}", r.weights);
    assert!((r.weights[1] - 1.0 / 3.0).abs() < EXACT, "{:?}", r.weights);
}

// R-810 edge row "500 iterations cap": no convergence within 500 updates gives the fallback.
#[test]
fn no_convergence_within_500_updates_falls_back_to_inverse_volatility() {
    // A positive definite covariance (sigma = 2, 3, 3) whose betas stay
    // positive and for which the update needs about 800 steps to move less
    // than 1e-10, so the cap is reached first. The fallback is 3/7, 2/7, 2/7.
    let cov = vec![
        vec![4.0, 1.0, -3.0],
        vec![1.0, 9.0, -1.0],
        vec![-3.0, -1.0, 9.0],
    ];
    let r = erc_weights(&cov);
    assert!(!r.converged);
    assert_eq!(r.weights.len(), 3);
    for (w, e) in r.weights.iter().zip([3.0 / 7.0, 2.0 / 7.0, 2.0 / 7.0]) {
        assert!((w - e).abs() < EXACT, "{w} vs {e}");
    }
}

// R-810: an empty matrix gives an empty list.
#[test]
fn empty_matrix_gives_empty_weights() {
    let r = erc_weights(&[]);
    assert!(r.weights.is_empty());
}
