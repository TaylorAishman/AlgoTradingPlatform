//! Bayesian online changepoint detection (Adams and MacKay) for a zero-mean Gaussian return series
//! with a Gamma prior on the precision and a constant hazard (Arch 6.8 `regime`).

use std::f64::consts::PI;

use crate::error::StatsError;

/// Trading days per year, used to annualise `predictive_vol`.
const DAYS_PER_YEAR: f64 = 252.0;

/// Parameters of `bocpd`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BocpdParams {
    /// Timescale of the geometric gap prior; the hazard is `1 / lambda`.
    pub lambda: f64,
    /// Shape of the Gamma prior on the precision.
    pub a: f64,
    /// Rate of the Gamma prior on the precision.
    pub b: f64,
    /// The largest run lengths whose total mass is under this are dropped each step.
    pub tail_mass: f64,
}

/// The run-length posterior after the last return.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RunLengthSummary {
    /// Number of returns read.
    pub n: usize,
    /// Run length with the largest posterior probability.
    pub map_run_length: usize,
    /// Posterior probability that the run length is under 5.
    pub p_run_under_5: f64,
    /// Posterior mean of the run length.
    pub expected_run_length: f64,
    /// Annualised posterior predictive volatility over runs with `nu_r > 1`.
    pub predictive_vol: f64,
}

/// Natural log of the gamma function for `x > 0` (Lanczos, g = 7, nine coefficients).
fn ln_gamma(x: f64) -> f64 {
    const G: f64 = 7.0;
    const COEF: [f64; 9] = [
        0.999_999_999_999_809_9,
        676.520_368_121_885_1,
        -1_259.139_216_722_402_8,
        771.323_428_777_653_1,
        -176.615_029_162_140_6,
        12.507_343_278_686_905,
        -0.138_571_095_265_720_12,
        9.984_369_578_019_572e-6,
        1.505_632_735_149_311_6e-7,
    ];
    if x < 0.5 {
        // Reflection: Gamma(x) Gamma(1 - x) = pi / sin(pi x).
        return (PI / (PI * x).sin()).ln() - ln_gamma(1.0 - x);
    }
    let z = x - 1.0;
    let sum = COEF
        .iter()
        .enumerate()
        .skip(1)
        .fold(COEF[0], |acc, (i, c)| acc + c / (z + i as f64));
    let t = z + G + 0.5;
    0.5 * (2.0 * PI).ln() + (z + 0.5) * t.ln() - t + sum.ln()
}

/// Log density at `x` of the Student-t predictive with `2 nu` degrees of freedom and scale `sqrt(chi / nu)`;
/// `ln_gamma_ratio` is `ln_gamma(nu + 0.5) - ln_gamma(nu)`, which depends on the run length only.
fn ln_student_t(x: f64, nu: f64, chi: f64, ln_gamma_ratio: f64) -> f64 {
    ln_gamma_ratio - 0.5 * (2.0 * PI * chi).ln() - (nu + 0.5) * (1.0 + x * x / (2.0 * chi)).ln()
}

/// Run-length posterior of `returns` (oldest first) by the recursion of Arch 6.8.
pub fn bocpd(returns: &[f64], p: &BocpdParams) -> Result<RunLengthSummary, StatsError> {
    // Domain of Arch 6.8 `regime` (D-179).
    if returns.is_empty() {
        return Err(StatsError::TooFewObservations);
    }
    if returns.iter().any(|x| !x.is_finite()) {
        return Err(StatsError::OutOfDomain(
            "returns must be finite".to_string(),
        ));
    }
    if !(p.lambda.is_finite() && p.lambda >= 1.0) {
        return Err(StatsError::OutOfDomain(format!(
            "lambda must be finite and at least 1, got {}",
            p.lambda
        )));
    }
    if !(p.a.is_finite() && p.a > 0.0) {
        return Err(StatsError::OutOfDomain(format!(
            "a must be finite and greater than 0, got {}",
            p.a
        )));
    }
    if !(p.b.is_finite() && p.b > 0.0) {
        return Err(StatsError::OutOfDomain(format!(
            "b must be finite and greater than 0, got {}",
            p.b
        )));
    }
    if !(p.tail_mass >= 0.0 && p.tail_mass < 1.0) {
        return Err(StatsError::OutOfDomain(format!(
            "tail_mass must be in [0, 1), got {}",
            p.tail_mass
        )));
    }
    let hazard = 1.0 / p.lambda;
    // probs[r] = P(r_t = r | x_1:t); chi[r] = b + sum of the last r squared returns / 2.
    let mut probs: Vec<f64> = vec![1.0];
    let mut chi: Vec<f64> = vec![p.b];
    // ln_gamma_ratio[r] = ln_gamma(nu_r + 0.5) - ln_gamma(nu_r), computed once per run length.
    let mut ln_gamma_ratio: Vec<f64> = Vec::with_capacity(returns.len() + 1);

    for &x in returns {
        while ln_gamma_ratio.len() < chi.len() {
            let nu = p.a + ln_gamma_ratio.len() as f64 / 2.0;
            ln_gamma_ratio.push(ln_gamma(nu + 0.5) - ln_gamma(nu));
        }
        // Predictive log densities; the largest is subtracted before exponentiating.
        let ln_pi: Vec<f64> = chi
            .iter()
            .zip(&ln_gamma_ratio)
            .enumerate()
            .map(|(r, (&c, &g))| ln_student_t(x, p.a + r as f64 / 2.0, c, g))
            .collect();
        let ln_max = ln_pi.iter().copied().fold(f64::NEG_INFINITY, f64::max);

        let mut next_probs = Vec::with_capacity(probs.len() + 1);
        let mut next_chi = Vec::with_capacity(chi.len() + 1);
        next_probs.push(0.0);
        next_chi.push(p.b);
        let mut changepoint = 0.0;
        for r in 0..probs.len() {
            let joint = probs[r] * (ln_pi[r] - ln_max).exp();
            next_probs.push(joint * (1.0 - hazard));
            changepoint += joint * hazard;
            next_chi.push(chi[r] + x * x / 2.0);
        }
        next_probs[0] = changepoint;
        normalise(&mut next_probs);

        // Drop the largest run lengths whose total mass is under tail_mass; keep run length 0.
        let mut keep = next_probs.len();
        let mut dropped = 0.0;
        while keep > 1 && dropped + next_probs[keep - 1] < p.tail_mass {
            dropped += next_probs[keep - 1];
            keep -= 1;
        }
        next_probs.truncate(keep);
        next_chi.truncate(keep);
        normalise(&mut next_probs);

        probs = next_probs;
        chi = next_chi;
    }

    // The smallest run length wins a tie (D-179).
    let map_run_length = probs
        .iter()
        .enumerate()
        .fold(0, |best, (r, &pr)| if pr > probs[best] { r } else { best });
    let p_run_under_5: f64 = probs.iter().take(5).sum();
    let expected_run_length: f64 = probs.iter().enumerate().map(|(r, &pr)| r as f64 * pr).sum();
    let variance: f64 = probs
        .iter()
        .zip(&chi)
        .enumerate()
        .map(|(r, (&pr, &c))| (pr, p.a + r as f64 / 2.0, c))
        .filter(|&(_, nu, _)| nu > 1.0)
        .map(|(pr, nu, c)| pr * c / (nu - 1.0))
        .sum();
    let predictive_vol = (DAYS_PER_YEAR * variance).sqrt();

    // A return whose square overflows, or a subnormal b, makes every predictive density 0 at
    // some step; the posterior is then undefined and no finite summary exists.
    if !(p_run_under_5.is_finite() && expected_run_length.is_finite() && predictive_vol.is_finite())
    {
        return Err(StatsError::OutOfDomain(
            "returns and b give no finite run-length posterior (a squared return or x^2 / b overflows)"
                .to_string(),
        ));
    }

    Ok(RunLengthSummary {
        n: returns.len(),
        map_run_length,
        p_run_under_5,
        expected_run_length,
        predictive_vol,
    })
}

/// Scale `probs` to sum to 1.
fn normalise(probs: &mut [f64]) {
    let total: f64 = probs.iter().sum();
    for pr in probs.iter_mut() {
        *pr /= total;
    }
}
