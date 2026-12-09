//! The `trend-ema-v1` strategy (Arch 6.5, 6.8): the sign of the latest close minus an
//! exponentially weighted reference of prior month-end closes, over the weighted mean
//! absolute monthly change (S132-F01, S132-D06, S132-D07, S132-X02, D-144, D-209).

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
pub const ID: &str = "trend-ema-v1";

/// Trend following on an exponentially weighted reference of month-end closes.
#[derive(Debug, Clone)]
pub struct TrendEma {
    calendar: Arc<TradingCalendar>,
    alpha: f64,
    months: u32,
}

impl TrendEma {
    /// Reads `ctx.calendar`, `ctx.params.trend_ema_alpha` and `ctx.params.trend_ema_months`.
    pub fn new(ctx: &ToolContext) -> TrendEma {
        TrendEma {
            calendar: Arc::clone(&ctx.calendar),
            alpha: ctx.params.trend_ema_alpha,
            months: ctx.params.trend_ema_months,
        }
    }

    /// The closes `p_0 = c(asof)` and `p_k = c(e_k)` for k = 1..K, or `None` when a
    /// month-end or a close is missing.
    fn closes(&self, view: &dyn HistoryView, symbol: &Symbol, asof: NaiveDate) -> Option<Vec<f64>> {
        let latest = close_on(view, symbol, asof)?;
        let prior: Option<Vec<f64>> = (1..=self.months)
            .map(|k| {
                let date = self.calendar.month_end_back(asof, k)?;
                close_on(view, symbol, date)
            })
            .collect();
        let mut closes = vec![latest];
        closes.extend(prior?);
        Some(closes)
    }

    /// The signal of one symbol, or the reason it is ineligible.
    fn signal(&self, closes: &[f64]) -> Result<f64, &'static str> {
        if closes.iter().any(|c| !c.is_finite()) {
            return Err("non_finite");
        }
        // Unnormalised weights alpha (1 - alpha)^(k-1), k = 1..K. Dividing the weighted sums
        // by the weight total once, rather than normalising each weight, is the order that
        // gives the exact reference of R-808.
        let raw: Vec<f64> =
            std::iter::successors(Some(self.alpha), |w| Some(w * (1.0 - self.alpha)))
                .take(closes.len() - 1)
                .collect();
        let total: f64 = raw.iter().sum();
        let ref_sum: f64 = raw.iter().zip(&closes[1..]).map(|(w, p)| w * p).sum();
        let vol_sum: f64 = raw
            .iter()
            .zip(closes.windows(2))
            .map(|(w, pair)| w * (pair[0] - pair[1]).abs())
            .sum();
        let reference = ref_sum / total;
        let sigma = vol_sum / total;
        if sigma == 0.0 {
            return Err("zero_vol");
        }
        let s = (closes[0] - reference) / sigma;
        if s > 0.0 {
            Ok(1.0)
        } else if s < 0.0 {
            Ok(-1.0)
        } else {
            Ok(0.0)
        }
    }
}

/// The adjusted close on exactly `date`, if there is one.
fn close_on(view: &dyn HistoryView, symbol: &Symbol, date: NaiveDate) -> Option<f64> {
    view.adj_closes(symbol, date, 1)
        .last()
        .filter(|(d, _)| *d == date)
        .map(|&(_, c)| c)
}

impl Strategy for TrendEma {
    fn id(&self) -> &str {
        ID
    }

    fn params_canonical(&self) -> String {
        format!("alpha={};months={}", self.alpha, self.months)
    }

    fn signals(
        &self,
        universe: &[Symbol],
        asof: NaiveDate,
        view: &dyn HistoryView,
    ) -> Result<SignalSet, StrategyError> {
        if self.months == 0 {
            return Err(StrategyError::Invalid("trend_ema_months is 0".to_string()));
        }
        if !self.calendar.is_session(asof) {
            return Err(StrategyError::NotASession(asof));
        }
        let mut signals = BTreeMap::new();
        let mut ineligible = BTreeMap::new();
        for symbol in universe {
            let outcome = match self.closes(view, symbol, asof) {
                Some(closes) => self.signal(&closes),
                None => Err("insufficient_history"),
            };
            match outcome {
                Ok(signal) => {
                    signals.insert(symbol.clone(), signal);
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
