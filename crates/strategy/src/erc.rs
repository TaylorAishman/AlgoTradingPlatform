//! Equal risk contribution weights and the `erc-v1` strategy (Arch 6.5, 6.8; S147-D12, S147-D13, S147-F101, S147-F103, S147-F106; D-146).

use std::collections::BTreeMap;

use chrono::NaiveDate;
use pt_core::signal::SignalSet;
use pt_core::types::Symbol;
use pt_core::view::HistoryView;

use crate::error::StrategyError;
use crate::estimate::{estimate_risk, VolParams};
use crate::registry::ToolContext;
use crate::strategy::Strategy;

/// The strategy id (D-210).
pub const ID: &str = "erc-v1";

/// The iteration stops once no weight moves by this much or more (Arch 6.8 `erc-v1`).
const STEP_TOLERANCE: f64 = 1e-10;

/// The iteration falls back to inverse volatility after this many updates (Arch 6.8 `erc-v1`).
const MAX_ITERATIONS: usize = 500;

/// Long-only weights that sum to one, and whether the iteration converged.
#[derive(Debug, Clone, PartialEq)]
pub struct ErcWeights {
    pub weights: Vec<f64>,
    pub converged: bool,
}

/// Equal risk contribution weights of the row-major square covariance `cov`.
///
/// Starts from `x_i = 1/n` and applies the Jacobi update of S147-F106,
/// `x_i proportional to beta_i(x)^-1` with `beta_i(x) = (Sigma x)_i / (x' Sigma x)`,
/// as a geometric mean with the current weights (see [`jacobi_step`]). It stops
/// when no weight moves by `1e-10` or more. A non-positive `beta_i`, a non-finite
/// or non-square input, or no convergence within 500 updates gives the
/// inverse-volatility weights `sigma_i^-1 / sum_j sigma_j^-1` with
/// `converged == false`. An empty matrix gives no weights.
pub fn erc_weights(cov: &[Vec<f64>]) -> ErcWeights {
    let n = cov.len();
    if n == 0 {
        return ErcWeights {
            weights: Vec::new(),
            converged: true,
        };
    }
    let valid = cov
        .iter()
        .all(|row| row.len() == n && row.iter().all(|v| v.is_finite()));
    if !valid {
        return inverse_volatility(cov);
    }
    let mut x = normalise(vec![1.0; n]);
    for _ in 0..MAX_ITERATIONS {
        let Some(next) = jacobi_step(cov, &x) else {
            return inverse_volatility(cov);
        };
        let step = x
            .iter()
            .zip(&next)
            .map(|(old, new)| (new - old).abs())
            .fold(0.0, f64::max);
        x = next;
        if step < STEP_TOLERANCE {
            return ErcWeights {
                weights: x,
                converged: true,
            };
        }
    }
    inverse_volatility(cov)
}

/// One update from `x`, or `None` when a `beta_i` is non-positive or a value is not finite.
///
/// The update printed in S147-F106, `x_i proportional to beta_i(x)^-1`, maps
/// `1/n` to `sigma_i^-2` and back to `1/n` for every diagonal covariance, so it
/// never settles there. Each new weight is therefore the geometric mean of the
/// current weight and that update, `sqrt(x_i / beta_i(x))`, normalised to sum
/// to one. Its fixed points are those of the printed update: `x_i beta_i(x)`
/// equal for all `i`, which is RC_i = RC_j (S147-D13).
fn jacobi_step(cov: &[Vec<f64>], x: &[f64]) -> Option<Vec<f64>> {
    let sigma_x: Vec<f64> = cov
        .iter()
        .map(|row| row.iter().zip(x).map(|(c, w)| c * w).sum())
        .collect();
    let variance: f64 = x.iter().zip(&sigma_x).map(|(w, s)| w * s).sum();
    let betas: Vec<f64> = sigma_x.iter().map(|s| s / variance).collect();
    if betas.iter().any(|b| !b.is_finite() || *b <= 0.0) {
        return None;
    }
    let raw: Vec<f64> = x.iter().zip(&betas).map(|(w, b)| (w / b).sqrt()).collect();
    let next = normalise(raw);
    if next.iter().all(|w| w.is_finite()) {
        Some(next)
    } else {
        None
    }
}

/// The fallback `sigma_i^-1 / sum_j sigma_j^-1` with `sigma_i = sqrt(cov[i][i])`.
fn inverse_volatility(cov: &[Vec<f64>]) -> ErcWeights {
    let inverse_vols: Vec<f64> = cov
        .iter()
        .enumerate()
        .map(|(i, row)| row.get(i).map_or(f64::NAN, |v| 1.0 / v.sqrt()))
        .collect();
    ErcWeights {
        weights: normalise(inverse_vols),
        converged: false,
    }
}

/// `values` divided by their sum.
fn normalise(values: Vec<f64>) -> Vec<f64> {
    let total: f64 = values.iter().sum();
    values.into_iter().map(|v| v / total).collect()
}

/// Equal risk contribution over the ETFs that the landed risk estimate holds (Arch 6.8 `erc-v1`).
#[derive(Debug, Clone)]
pub struct Erc {
    vol: VolParams,
}

impl Erc {
    /// Reads `ctx.vol` only.
    pub fn new(ctx: &ToolContext) -> Erc {
        Erc {
            vol: ctx.vol.clone(),
        }
    }
}

impl Strategy for Erc {
    fn id(&self) -> &str {
        ID
    }

    fn params_canonical(&self) -> String {
        String::new()
    }

    /// `signal_i = x_i sigma_i / max_j (x_j sigma_j)` with `x = erc_weights(Sigma)`.
    ///
    /// `Sigma` and `sigma_i` come from [`estimate_risk`] over `universe`; a
    /// symbol it marks ineligible keeps its reason. A covariance the estimate
    /// lacks is NaN, which makes [`erc_weights`] fall back to inverse volatility.
    fn signals(
        &self,
        universe: &[Symbol],
        asof: NaiveDate,
        view: &dyn HistoryView,
    ) -> Result<SignalSet, StrategyError> {
        let risk = estimate_risk(universe, asof, view, &self.vol);
        let symbols: Vec<&Symbol> = risk.vols.keys().collect();
        let cov: Vec<Vec<f64>> = symbols
            .iter()
            .map(|x| {
                symbols
                    .iter()
                    .map(|y| {
                        risk.cov
                            .get(&((*x).clone(), (*y).clone()))
                            .copied()
                            .unwrap_or(f64::NAN)
                    })
                    .collect()
            })
            .collect();
        let weights = erc_weights(&cov).weights;
        let contributions: Vec<f64> = weights
            .iter()
            .zip(risk.vols.values())
            .map(|(x, sigma)| x * sigma)
            .collect();
        let largest = contributions.iter().copied().fold(0.0, f64::max);
        let signals: BTreeMap<Symbol, f64> = symbols
            .into_iter()
            .zip(&contributions)
            .map(|(s, c)| (s.clone(), c / largest))
            .collect();
        Ok(SignalSet {
            asof,
            signals,
            ineligible: risk.ineligible,
        })
    }
}
