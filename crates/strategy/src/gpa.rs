//! The `gpa-v1` strategy (Arch 6.5, 6.8): long the top and short the bottom quintile of gross
//! profitability over the non-financial stocks (S163-D11, S163-F11, S163-X05, S163-D08,
//! S163-R051, D-149).

use crate::error::StrategyError;
use crate::rank::{average_ranks, quintile};
use crate::registry::ToolContext;
use crate::strategy::Strategy;
use chrono::NaiveDate;
use pt_calendar::calendar::TradingCalendar;
use pt_calendar::cut::session_cut;
use pt_core::signal::SignalSet;
use pt_core::types::Symbol;
use pt_core::view::{FeatureName, HistoryView};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

/// The strategy id.
pub const ID: &str = "gpa-v1";

/// The feature read for each stock: gross profits over assets (Arch 6.8, feature `gpa`).
const FEATURE: &str = "gpa";

/// The fewest ranked stocks for which quintiles are formed; fewer give signal 0 (R-818).
const MIN_STOCKS: usize = 5;

/// The reason of a stock with no finite `gpa` available before the cut.
const NO_FEATURE: &str = "no_feature";

/// Gross profitability quintile sort over the configured stocks, skipping `financial`.
#[derive(Debug, Clone)]
pub struct Gpa {
    calendar: Arc<TradingCalendar>,
    financial: BTreeSet<Symbol>,
}

impl Gpa {
    /// Builds the strategy from the context's calendar and financial stocks; it has no
    /// parameter.
    pub fn new(ctx: &ToolContext) -> Gpa {
        Gpa {
            calendar: ctx.calendar.clone(),
            financial: ctx.financial.clone(),
        }
    }
}

/// The signal of a stock in quintile `q`: 1 for the top, -1 for the bottom, else 0.
fn quintile_signal(q: u8) -> f64 {
    match q {
        5 => 1.0,
        1 => -1.0,
        _ => 0.0,
    }
}

impl Strategy for Gpa {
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
        let name = FeatureName::new(FEATURE)
            .map_err(|e| StrategyError::Invalid(format!("feature name {FEATURE}: {e}")))?;

        // Financial stocks get no entry and are not ranked (D-149). A missing or non-finite
        // value is `no_feature` (R-818).
        let looked_up: Vec<(&Symbol, Option<f64>)> = universe
            .iter()
            .filter(|s| !self.financial.contains(*s))
            .map(|s| {
                let value = view
                    .feature(s, &name, cut)
                    .map(|p| p.value)
                    .filter(|v| v.is_finite());
                (s, value)
            })
            .collect();
        let ineligible: BTreeMap<Symbol, String> = looked_up
            .iter()
            .filter(|(_, v)| v.is_none())
            .map(|(s, _)| ((*s).clone(), NO_FEATURE.to_string()))
            .collect();
        let ranked: Vec<(&Symbol, f64)> = looked_up
            .iter()
            .filter_map(|(s, v)| v.map(|v| (*s, v)))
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
