//! The `sestm-v1` strategy (Arch 6.5, 6.8): long the N highest and short the N lowest
//! `sestm_score` of the signal session (S167-X15, S167-X16, D-151).

use crate::error::StrategyError;
use crate::registry::ToolContext;
use crate::strategy::Strategy;
use chrono::NaiveDate;
use pt_calendar::calendar::TradingCalendar;
use pt_calendar::cut::session_cut;
use pt_core::signal::SignalSet;
use pt_core::types::Symbol;
use pt_core::view::{FeatureName, HistoryView};
use std::collections::BTreeMap;
use std::sync::Arc;

/// The strategy id.
pub const ID: &str = "sestm-v1";

/// The feature read for each stock: the mean SESTM sentiment of its news of the session
/// (Arch 6.8, feature `sestm_score`).
const FEATURE: &str = "sestm_score";

/// The neutral score: a stock with exactly this score is not counted as scored (Arch 6.8).
const NEUTRAL: f64 = 0.5;

/// The reason of a stock with no finite `sestm_score` of the period `asof` before the cut.
const NO_FEATURE: &str = "no_feature";

/// Daily news sentiment long-short over the configured stocks.
#[derive(Debug, Clone)]
pub struct SestmSignal {
    calendar: Arc<TradingCalendar>,
    long_short: usize,
}

impl SestmSignal {
    /// Builds the strategy from the context's calendar and `tools.sestm_long_short`.
    pub fn new(ctx: &ToolContext) -> SestmSignal {
        SestmSignal {
            calendar: ctx.calendar.clone(),
            long_short: ctx.params.sestm_long_short,
        }
    }
}

impl Strategy for SestmSignal {
    fn id(&self) -> &str {
        ID
    }

    fn params_canonical(&self) -> String {
        format!("long_short={}", self.long_short)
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
        let period = asof.to_string();

        // The latest score before the cut must be of the period `asof` and finite; any other
        // stock is `no_feature` (R-820).
        let looked_up: Vec<(&Symbol, Option<f64>)> = universe
            .iter()
            .map(|s| {
                let value = view
                    .feature(s, &name, cut)
                    .filter(|p| p.period == period)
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

        // Scored stocks, highest score first, ties by symbol order (Arch 6.8).
        let mut scored: Vec<(&Symbol, f64)> = looked_up
            .iter()
            .filter_map(|(s, v)| v.map(|v| (*s, v)))
            .filter(|(_, v)| *v != NEUTRAL)
            .collect();
        scored.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(b.0)));
        let n = self.long_short.min(scored.len() / 2);
        // The first N of the one order are long and the last N short; N <= scored / 2, so
        // the two never overlap, even when scores are equal.
        let longs: Vec<&Symbol> = scored.iter().take(n).map(|(s, _)| *s).collect();
        let shorts: Vec<&Symbol> = scored.iter().rev().take(n).map(|(s, _)| *s).collect();

        let signals: BTreeMap<Symbol, f64> = looked_up
            .iter()
            .filter(|(_, v)| v.is_some())
            .map(|(s, _)| {
                let signal = if longs.contains(s) {
                    1.0
                } else if shorts.contains(s) {
                    -1.0
                } else {
                    0.0
                };
                ((*s).clone(), signal)
            })
            .collect();
        Ok(SignalSet {
            asof,
            signals,
            ineligible,
        })
    }
}
