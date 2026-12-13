//! The `lazy-prices-v1` strategy (Arch 6.5, 6.8): long the top and short the bottom quintile of
//! `sim_cosine` among the stocks whose report was released in the three months before the trade
//! month (S165-X03, S165-X04, S165-X05, S165-D11, S165-R40, D-150).

use crate::error::StrategyError;
use crate::rank::{average_ranks, quintile};
use crate::registry::ToolContext;
use crate::strategy::Strategy;
use chrono::{DateTime, Datelike, NaiveDate, Utc};
use pt_calendar::calendar::TradingCalendar;
use pt_calendar::cut::{new_york_date, session_cut};
use pt_core::signal::SignalSet;
use pt_core::types::Symbol;
use pt_core::view::{FeatureName, HistoryView};
use std::collections::BTreeMap;
use std::sync::Arc;

/// The strategy id.
pub const ID: &str = "lazy-prices-v1";

/// The feature read for each stock: cosine similarity to the prior-year report (Arch 6.8,
/// feature `sim_cosine`).
const FEATURE: &str = "sim_cosine";

/// The fewest eligible stocks for which quintiles are formed; fewer give signal 0 (R-819).
const MIN_STOCKS: usize = 5;

/// The number of months before the trade month in which a report must be released: a stock
/// is held for three months after the month of release (S165-X04, S165-X05).
const WINDOW_MONTHS: i64 = 3;

/// The reason of a stock with no finite `sim_cosine` available before the cut.
const NO_FEATURE: &str = "no_feature";

/// The reason of a stock whose report was released outside the three months before the trade
/// month.
const NOT_IN_WINDOW: &str = "not_in_window";

/// Similarity quintile sort over the configured stocks with a recent report.
#[derive(Debug, Clone)]
pub struct LazyPrices {
    calendar: Arc<TradingCalendar>,
}

impl LazyPrices {
    /// Builds the strategy from the context's calendar; it has no parameter.
    pub fn new(ctx: &ToolContext) -> LazyPrices {
        LazyPrices {
            calendar: ctx.calendar.clone(),
        }
    }
}

/// The count of months from year 0 to the month of `date`.
fn month_index(date: NaiveDate) -> i64 {
    i64::from(date.year()) * 12 + i64::from(date.month0())
}

/// True when the New York month of `released` is one of the three months before the month of
/// `trade` (T-1, T-2 or T-3, D-150).
fn in_window(released: DateTime<Utc>, trade: NaiveDate) -> bool {
    let back = month_index(trade) - month_index(new_york_date(released));
    (1..=WINDOW_MONTHS).contains(&back)
}

/// The signal of a stock in quintile `q`: 1 for the top, -1 for the bottom, else 0.
fn quintile_signal(q: u8) -> f64 {
    match q {
        5 => 1.0,
        1 => -1.0,
        _ => 0.0,
    }
}

impl Strategy for LazyPrices {
    fn id(&self) -> &str {
        ID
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
        let cut = session_cut(asof)
            .ok_or_else(|| StrategyError::Invalid(format!("no session cut for {asof}")))?;
        let trade = self
            .calendar
            .next_session(asof)
            .ok_or_else(|| StrategyError::Invalid(format!("no session after {asof}")))?;
        let name = FeatureName::new(FEATURE)
            .map_err(|e| StrategyError::Invalid(format!("feature name {FEATURE}: {e}")))?;

        // The report read is the newest one released before the trade month: a point of the
        // trade month is skipped whatever its value (D-224, R-933). A missing or non-finite
        // value is `no_feature`; a release outside the window, or no point before the trade
        // month, is `not_in_window` (R-819, Arch 6.8 "`lazy-prices-v1`, reasons").
        let trade_month = month_index(trade);
        let looked_up: Vec<(&Symbol, Result<f64, &str>)> = universe
            .iter()
            .map(|s| {
                let first = view.feature(s, &name, cut);
                let had_point = first.is_some();
                let mut point = first;
                while let Some(p) = &point {
                    if month_index(new_york_date(p.available_at)) != trade_month {
                        break;
                    }
                    point = view.feature(s, &name, p.available_at);
                }
                let outcome = match point {
                    None if had_point => Err(NOT_IN_WINDOW),
                    None => Err(NO_FEATURE),
                    Some(p) if !p.value.is_finite() => Err(NO_FEATURE),
                    Some(p) if !in_window(p.available_at, trade) => Err(NOT_IN_WINDOW),
                    Some(p) => Ok(p.value),
                };
                (s, outcome)
            })
            .collect();
        let ineligible: BTreeMap<Symbol, String> = looked_up
            .iter()
            .filter_map(|(s, o)| o.err().map(|r| ((*s).clone(), r.to_string())))
            .collect();
        let ranked: Vec<(&Symbol, f64)> = looked_up
            .iter()
            .filter_map(|(s, o)| o.ok().map(|v| (*s, v)))
            .collect();

        let values: Vec<f64> = ranked.iter().map(|(_, v)| *v).collect();
        let n = values.len();
        let signals: BTreeMap<Symbol, f64> = if n < MIN_STOCKS {
            ranked.iter().map(|(s, _)| ((*s).clone(), 0.0)).collect()
        } else {
            ranked
                .iter()
                .zip(average_ranks(&values))
                .map(|((s, _), r)| ((*s).clone(), quintile_signal(quintile(r, n))))
                .collect()
        };
        Ok(SignalSet {
            asof,
            signals,
            ineligible,
        })
    }
}
