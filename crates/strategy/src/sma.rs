//! The `sma10-v1` strategy (Arch 6.5, 6.8): long when the latest adjusted close is above the
//! mean of itself and the nine prior month-end closes, else cash (S13-F03, S13-F04, D-143).

use crate::error::StrategyError;
use crate::registry::ToolContext;
use crate::strategy::Strategy;
use chrono::NaiveDate;
use pt_calendar::calendar::TradingCalendar;
use pt_core::signal::SignalSet;
use pt_core::types::Symbol;
use pt_core::view::HistoryView;
use std::collections::BTreeMap;
use std::sync::Arc;

/// The strategy id.
pub const ID: &str = "sma10-v1";

/// The number of closes in the moving average: the latest close and nine prior month-ends.
pub const MONTHS: u32 = 10;

/// The ten-month simple moving average timing rule on adjusted closes.
#[derive(Debug, Clone)]
pub struct Sma10 {
    calendar: Arc<TradingCalendar>,
}

impl Sma10 {
    /// Builds the strategy from the context's calendar; it has no other parameter.
    pub fn new(ctx: &ToolContext) -> Sma10 {
        Sma10 {
            calendar: ctx.calendar.clone(),
        }
    }

    /// The dates `a, e_1, .., e_9` (Arch 6.8), or `None` when the calendar lacks a month-end.
    fn dates(&self, asof: NaiveDate) -> Option<Vec<NaiveDate>> {
        let prior: Option<Vec<NaiveDate>> = (1..MONTHS)
            .map(|k| self.calendar.month_end_back(asof, k))
            .collect();
        let mut dates = vec![asof];
        dates.extend(prior?);
        Some(dates)
    }
}

/// The ten closes of one symbol on `dates`, or `None` when a close is missing.
fn prices(view: &dyn HistoryView, symbol: &Symbol, dates: &[NaiveDate]) -> Option<Vec<f64>> {
    let oldest = *dates.last()?;
    let latest = *dates.first()?;
    let window = (latest - oldest).num_days().unsigned_abs();
    let max = usize::try_from(window).ok()?.saturating_add(1);
    let closes: BTreeMap<NaiveDate, f64> =
        view.adj_closes(symbol, latest, max).into_iter().collect();
    dates.iter().map(|d| closes.get(d).copied()).collect()
}

/// The signal of one symbol, or the reason it is ineligible: `insufficient_history` when a
/// close is missing, `non_finite` when one of the ten closes is not finite.
fn signal(
    view: &dyn HistoryView,
    symbol: &Symbol,
    dates: &[NaiveDate],
) -> Result<f64, &'static str> {
    let Some(prices) = prices(view, symbol, dates) else {
        return Err("insufficient_history");
    };
    if prices.iter().any(|p| !p.is_finite()) {
        return Err("non_finite");
    }
    let Some(&p0) = prices.first() else {
        return Err("insufficient_history");
    };
    let sma = prices.iter().sum::<f64>() / f64::from(MONTHS);
    Ok(if p0 > sma { 1.0 } else { 0.0 })
}

impl Strategy for Sma10 {
    fn id(&self) -> &str {
        ID
    }

    fn params_canonical(&self) -> String {
        format!("months={MONTHS}")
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
        let dates = self.dates(asof);
        let mut signals = BTreeMap::new();
        let mut ineligible = BTreeMap::new();
        for symbol in universe {
            let value = match dates.as_deref() {
                Some(dates) => signal(view, symbol, dates),
                None => Err("insufficient_history"),
            };
            match value {
                Ok(v) => {
                    signals.insert(symbol.clone(), v);
                }
                Err(reason) => {
                    ineligible.insert(symbol.clone(), reason.to_string());
                }
            }
        }
        Ok(SignalSet {
            asof,
            signals,
            ineligible,
        })
    }
}
