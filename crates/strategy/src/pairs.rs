//! Pair selection, pair positions and the `pairs-ggr-v1` strategy (Arch 6.5).

use crate::error::StrategyError;
use crate::registry::ToolContext;
use crate::strategy::Strategy;
use chrono::{Datelike, Months, NaiveDate};
use pt_calendar::calendar::TradingCalendar;
use pt_core::signal::SignalSet;
use pt_core::types::Symbol;
use pt_core::view::HistoryView;
use std::collections::BTreeMap;
use std::sync::Arc;

/// Sum of squared differences of two normalised indices (S169-F02, eq. 5.1).
fn ssd(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(x, y)| (x - y) * (x - y)).sum()
}

/// The `count` pairs with the least SSD of their normalised formation indices
/// (R-812; S169-F02, S169-C063, S169-C064, S169-C066, D-147).
///
/// Each pair is `(first, second)` with `first < second`. Pairs are ordered by
/// SSD, least first; equal SSD is ordered by the two symbols.
pub fn select_pairs(indices: &BTreeMap<Symbol, Vec<f64>>, count: usize) -> Vec<(Symbol, Symbol)> {
    let mut scored: Vec<(f64, &Symbol, &Symbol)> = indices
        .iter()
        .enumerate()
        .flat_map(|(i, (a, ia))| {
            indices
                .iter()
                .skip(i + 1)
                .map(move |(b, ib)| (ssd(ia, ib), a, b))
        })
        .collect();
    scored.sort_by(|x, y| {
        x.0.total_cmp(&y.0)
            .then_with(|| x.1.cmp(y.1))
            .then_with(|| x.2.cmp(y.2))
    });
    scored
        .into_iter()
        .take(count)
        .map(|(_, a, b)| (a.clone(), b.clone()))
        .collect()
}

/// The open position of one pair after the last spread: 1 when the spread is
/// open above the formation mean, -1 when open below it, 0 when no position is
/// open (R-813; S169-C065, S169-C067, S169-C068, S169-R084, D-147).
///
/// A position opens when the spread is more than `entry` standard deviations
/// `sd` from the mean `mu`, and closes when the spread reaches or crosses `mu`.
/// The spread that closes a position may open the opposite one. A `sd` that is
/// not positive and finite gives no position.
pub fn pair_position(spreads: &[f64], mu: f64, sd: f64, entry: f64) -> i8 {
    if sd <= 0.0 || !sd.is_finite() {
        return 0;
    }
    let band = entry * sd;
    spreads.iter().fold(0, |position, spread| {
        let deviation = spread - mu;
        let after_exit = match position {
            1 if deviation <= 0.0 => 0,
            -1 if deviation >= 0.0 => 0,
            other => other,
        };
        if after_exit != 0 {
            after_exit
        } else if deviation > band {
            1
        } else if deviation < -band {
            -1
        } else {
            0
        }
    })
}

/// The strategy id (D-210).
pub const ID: &str = "pairs-ggr-v1";

/// The reason of a symbol without a close on every formation session and on `d0`.
const INSUFFICIENT: &str = "insufficient_history";

/// Gatev-Goetzmann-Rouwenhorst distance pairs on calendar half-years
/// (R-814; Arch 6.8 `pairs-ggr-v1`; D-147).
#[derive(Debug, Clone)]
pub struct PairsGgr {
    calendar: Arc<TradingCalendar>,
    pairs_count: usize,
    entry_sigmas: f64,
}

impl PairsGgr {
    /// Reads `ctx.calendar`, `ctx.params.pairs_count` and `ctx.params.pairs_entry_sigmas`.
    pub fn new(ctx: &ToolContext) -> PairsGgr {
        PairsGgr {
            calendar: Arc::clone(&ctx.calendar),
            pairs_count: ctx.params.pairs_count,
            entry_sigmas: ctx.params.pairs_entry_sigmas,
        }
    }

    /// The formation sessions `F` and the trading sessions `d0..=asof` of the
    /// half-year holding `asof`; `None` when either is empty or when the
    /// calendar does not cover the 12 months before the half-year (its first
    /// formation session is not in the first month of the window).
    fn periods(&self, asof: NaiveDate) -> Option<(&[NaiveDate], &[NaiveDate])> {
        let half_start = half_year_start(asof)?;
        let trading = self.calendar.sessions_between(half_start, asof);
        let d0 = *trading.first()?;
        let formation_start = half_start.checked_sub_months(Months::new(12))?;
        let formation = self
            .calendar
            .sessions_between(formation_start, d0.pred_opt()?);
        let first = *formation.first()?;
        if (first.year(), first.month()) != (formation_start.year(), formation_start.month()) {
            return None;
        }
        Some((formation, trading))
    }
}

/// The first day of the calendar half-year holding `date`.
fn half_year_start(date: NaiveDate) -> Option<NaiveDate> {
    let month = if date.month() <= 6 { 1 } else { 7 };
    NaiveDate::from_ymd_opt(date.year(), month, 1)
}

/// The adjusted close on exactly `date`, if there is one.
fn close_on(view: &dyn HistoryView, symbol: &Symbol, date: NaiveDate) -> Option<f64> {
    view.adj_closes(symbol, date, 1)
        .last()
        .filter(|(d, _)| *d == date)
        .map(|&(_, c)| c)
}

/// The mean and the sample standard deviation of `values`; fewer than two
/// values give a standard deviation of 0.
fn mean_and_sd(values: &[f64]) -> (f64, f64) {
    let (sum, count) = values
        .iter()
        .fold((0.0, 0.0), |(sum, count), v| (sum + v, count + 1.0));
    let mean = sum / count;
    if count < 2.0 {
        return (mean, 0.0);
    }
    let squares: f64 = values.iter().map(|v| (v - mean) * (v - mean)).sum();
    (mean, (squares / (count - 1.0)).sqrt())
}

impl Strategy for PairsGgr {
    fn id(&self) -> &str {
        ID
    }

    fn params_canonical(&self) -> String {
        format!(
            "pairs={};entry_sigmas={}",
            self.pairs_count, self.entry_sigmas
        )
    }

    fn signals(
        &self,
        universe: &[Symbol],
        asof: NaiveDate,
        view: &dyn HistoryView,
    ) -> Result<SignalSet, StrategyError> {
        let Some((formation, trading)) = self.periods(asof) else {
            return Ok(SignalSet {
                asof,
                signals: BTreeMap::new(),
                ineligible: universe
                    .iter()
                    .map(|s| (s.clone(), INSUFFICIENT.to_string()))
                    .collect(),
            });
        };
        let d0 = trading[0];

        // Eligible: a close on every formation session and on d0.
        let eligible: Vec<(Symbol, Vec<f64>, f64)> = universe
            .iter()
            .filter_map(|s| {
                let closes: Vec<f64> = formation
                    .iter()
                    .map(|d| close_on(view, s, *d))
                    .collect::<Option<Vec<f64>>>()?;
                let base = close_on(view, s, d0)?;
                Some((s.clone(), closes, base))
            })
            .collect();
        let indices: BTreeMap<Symbol, Vec<f64>> = eligible
            .iter()
            .map(|(s, closes, _)| {
                let first = closes[0];
                (s.clone(), closes.iter().map(|c| c / first).collect())
            })
            .collect();
        let bases: BTreeMap<Symbol, f64> = eligible
            .iter()
            .map(|(s, _, base)| (s.clone(), *base))
            .collect();
        let ineligible: BTreeMap<Symbol, String> = universe
            .iter()
            .filter(|s| !indices.contains_key(*s))
            .map(|s| (s.clone(), INSUFFICIENT.to_string()))
            .collect();

        let mut totals: BTreeMap<Symbol, i32> = indices.keys().map(|s| (s.clone(), 0)).collect();
        for (i, j) in select_pairs(&indices, self.pairs_count) {
            let (Some(pi), Some(pj), Some(bi), Some(bj)) = (
                indices.get(&i),
                indices.get(&j),
                bases.get(&i),
                bases.get(&j),
            ) else {
                continue;
            };
            let diffs: Vec<f64> = pi.iter().zip(pj).map(|(x, y)| x - y).collect();
            let (mu, sd) = mean_and_sd(&diffs);
            let spreads: Vec<f64> = trading
                .iter()
                .filter_map(|d| {
                    let ci = close_on(view, &i, *d)?;
                    let cj = close_on(view, &j, *d)?;
                    Some(ci / bi - cj / bj)
                })
                .collect();
            let position = i32::from(pair_position(&spreads, mu, sd, self.entry_sigmas));
            if let Some(total) = totals.get_mut(&i) {
                *total -= position;
            }
            if let Some(total) = totals.get_mut(&j) {
                *total += position;
            }
        }

        let divisor = f64::from(u32::try_from(self.pairs_count.max(1)).unwrap_or(u32::MAX));
        let signals = totals
            .into_iter()
            .map(|(s, total)| (s, f64::from(total) / divisor))
            .collect();
        Ok(SignalSet {
            asof,
            signals,
            ineligible,
        })
    }
}
