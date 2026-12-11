//! The `alpha101-*` formulas and strategy (Arch 6.5, D-148). Bars are oldest first; every window
//! ends at the last bar, the signal date.

use std::collections::BTreeMap;
use std::sync::Arc;

use chrono::NaiveDate;
use pt_calendar::calendar::TradingCalendar;
use pt_core::signal::SignalSet;
use pt_core::types::Symbol;
use pt_core::view::{AdjBar, HistoryView};

use crate::alpha_ops::{correlation, delta, sign, sum, ts_max, ts_min};
use crate::error::StrategyError;
use crate::rank::demean_unit_gross;
use crate::registry::ToolContext;
use crate::strategy::Strategy;

/// Alpha#006: the window of the open-volume correlation, in sessions (S149-F023).
const ALPHA_006_DAYS: usize = 10;
/// Alpha#009: the window of the least and greatest close change, in sessions (S149-F026).
const ALPHA_009_DAYS: usize = 5;
/// Alpha#023: the window of the mean high, in sessions (S149-F040).
const ALPHA_023_MEAN_DAYS: usize = 20;
/// Alpha#023: the lag of the high change, in sessions (S149-F040).
const ALPHA_023_DELTA_DAYS: usize = 2;
/// Alpha#101: the constant added to the range, as S149-F118 prints it.
const ALPHA_101_RANGE_OFFSET: f64 = 0.001;

/// The text before the formula number in a tool ID (Arch 6.5).
const ID_PREFIX: &str = "alpha101-";
/// The text after the formula number in a tool ID (Arch 6.5).
const ID_SUFFIX: &str = "-v1";

/// The raw value of the alpha101 formula `id` ("006", "009", "012", "023" or "101") on `bars`,
/// before normalisation (R-816). `None` for an unknown `id` or fewer bars than the formula needs.
pub fn alpha_value(id: &str, bars: &[AdjBar]) -> Option<f64> {
    match id {
        "006" => alpha_006(bars),
        "009" => alpha_009(bars),
        "012" => alpha_012(bars),
        "023" => alpha_023(bars),
        "101" => alpha_101(bars),
        _ => None,
    }
}

/// `-1 * correlation(open, volume, 10)` (S149-F023). With enough bars but constant opens or
/// volumes the correlation is undefined, so the value is NaN, not `None` (Arch 6.5).
fn alpha_006(bars: &[AdjBar]) -> Option<f64> {
    if bars.len() < ALPHA_006_DAYS {
        return None;
    }
    let open: Vec<f64> = bars.iter().map(|b| b.open).collect();
    let volume: Vec<f64> = bars.iter().map(|b| b.volume).collect();
    let corr = correlation(&open, &volume, ALPHA_006_DAYS).unwrap_or(f64::NAN);
    Some(-corr)
}

/// `d = delta(close, 1)`; `d` when `0 < ts_min(d, 5)`, else `d` when `ts_max(d, 5) < 0`, else
/// `-d` (S149-F026).
fn alpha_009(bars: &[AdjBar]) -> Option<f64> {
    let changes: Vec<f64> = bars
        .iter()
        .zip(bars.iter().skip(1))
        .map(|(before, after)| after.close - before.close)
        .collect();
    let last = changes.last().copied()?;
    let least = ts_min(&changes, ALPHA_009_DAYS)?;
    let greatest = ts_max(&changes, ALPHA_009_DAYS)?;
    if 0.0 < least || greatest < 0.0 {
        Some(last)
    } else {
        Some(-last)
    }
}

/// `sign(delta(volume, 1)) * (-1 * delta(close, 1))` (S149-F029).
fn alpha_012(bars: &[AdjBar]) -> Option<f64> {
    let volume: Vec<f64> = bars.iter().map(|b| b.volume).collect();
    let close: Vec<f64> = bars.iter().map(|b| b.close).collect();
    let volume_change = delta(&volume, 1)?;
    let close_change = delta(&close, 1)?;
    Some(sign(volume_change) * -close_change)
}

/// `-1 * delta(high, 2)` when `sum(high, 20) / 20 < high`, else 0 (S149-F040).
fn alpha_023(bars: &[AdjBar]) -> Option<f64> {
    let high: Vec<f64> = bars.iter().map(|b| b.high).collect();
    let days = f64::from(u32::try_from(ALPHA_023_MEAN_DAYS).ok()?);
    let mean = sum(&high, ALPHA_023_MEAN_DAYS)? / days;
    let change = delta(&high, ALPHA_023_DELTA_DAYS)?;
    let last = high.last().copied()?;
    if mean < last {
        Some(-change)
    } else {
        Some(0.0)
    }
}

/// `(close - open) / ((high - low) + 0.001)` (S149-F118).
fn alpha_101(bars: &[AdjBar]) -> Option<f64> {
    let bar = bars.last()?;
    Some((bar.close - bar.open) / ((bar.high - bar.low) + ALPHA_101_RANGE_OFFSET))
}

/// The number of bars, one per session ending at the signal date, that formula `formula` reads;
/// `None` for an unknown formula.
fn bars_needed(formula: &str) -> Option<usize> {
    match formula {
        "006" => Some(ALPHA_006_DAYS),
        "009" => Some(ALPHA_009_DAYS + 1),
        "012" => Some(2),
        "023" => Some(ALPHA_023_MEAN_DAYS.max(ALPHA_023_DELTA_DAYS + 1)),
        "101" => Some(1),
        _ => None,
    }
}

/// One `alpha101-*` tool: the demeaned, unit-gross values of its formula over the universe
/// (R-817, Arch 6.8).
#[derive(Debug, Clone)]
pub struct Alpha {
    id: String,
    formula: String,
    bars: usize,
    calendar: Arc<TradingCalendar>,
}

impl Alpha {
    /// Builds the tool `id` (`alpha101-<formula>-v1`) from the context's calendar.
    /// An unknown `id` gives `StrategyError::Invalid`.
    pub fn new(id: &str, ctx: &ToolContext) -> Result<Alpha, StrategyError> {
        let formula = id
            .strip_prefix(ID_PREFIX)
            .and_then(|rest| rest.strip_suffix(ID_SUFFIX))
            .unwrap_or_default();
        let Some(bars) = bars_needed(formula) else {
            return Err(StrategyError::Invalid(format!("unknown alpha \"{id}\"")));
        };
        Ok(Alpha {
            id: id.to_string(),
            formula: formula.to_string(),
            bars,
            calendar: ctx.calendar.clone(),
        })
    }

    /// The raw value of `symbol` at `asof`, or its reason: `insufficient_history` when a bar of
    /// the sessions the formula reads is missing, `non_finite` when the value is not finite.
    fn value(
        &self,
        view: &dyn HistoryView,
        symbol: &Symbol,
        asof: NaiveDate,
    ) -> Result<f64, &'static str> {
        let bars = view.adj_bars(symbol, asof, self.bars);
        let Some(first) = bars.first() else {
            return Err("insufficient_history");
        };
        let dates: Vec<NaiveDate> = bars.iter().map(|b| b.date).collect();
        let sessions = self.calendar.sessions_between(first.date, asof);
        if bars.len() < self.bars || dates.as_slice() != sessions {
            return Err("insufficient_history");
        }
        match alpha_value(&self.formula, &bars) {
            None => Err("insufficient_history"),
            Some(v) if !v.is_finite() => Err("non_finite"),
            Some(v) => Ok(v),
        }
    }
}

impl Strategy for Alpha {
    fn id(&self) -> &str {
        &self.id
    }

    fn params_canonical(&self) -> String {
        String::new()
    }

    fn signals(
        &self,
        universe: &[Symbol],
        asof: NaiveDate,
        view: &dyn HistoryView,
    ) -> Result<SignalSet, StrategyError> {
        if !self.calendar.is_session(asof) {
            return Err(StrategyError::NotASession(asof));
        }
        let results: Vec<(Symbol, Result<f64, &'static str>)> = universe
            .iter()
            .map(|symbol| (symbol.clone(), self.value(view, symbol, asof)))
            .collect();
        let values: BTreeMap<Symbol, f64> = results
            .iter()
            .filter_map(|(symbol, r)| r.ok().map(|v| (symbol.clone(), v)))
            .collect();
        let ineligible: BTreeMap<Symbol, String> = results
            .iter()
            .filter_map(|(symbol, r)| r.err().map(|e| (symbol.clone(), e.to_string())))
            .collect();
        Ok(SignalSet {
            asof,
            signals: demean_unit_gross(&values),
            ineligible,
        })
    }
}
