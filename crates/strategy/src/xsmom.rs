//! The `xsmom-v1` strategy (Arch 6.5, 6.8): cross-sectional momentum over ETFs, ranked on the
//! return from the month-end 12 months back to the month-end 1 month back, with rank-centred
//! signals of unit gross (S134-D009, S134-R037, S134-F04, D-145, D-209).

use crate::error::StrategyError;
use crate::rank::{average_ranks, demean_unit_gross};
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
pub const ID: &str = "xsmom-v1";

/// Months back to `e_12`, the month-end that starts the formation return.
const FROM_MONTHS_BACK: u32 = 12;

/// Months back to `e_1`, the month-end that ends the formation return; the latest month is
/// skipped (S134-D009, D-145).
const TO_MONTHS_BACK: u32 = 1;

/// Cross-sectional momentum, `MOM_i = c_i(e_1) / c_i(e_12) - 1`.
#[derive(Debug, Clone)]
pub struct XsMom {
    calendar: Arc<TradingCalendar>,
}

impl XsMom {
    /// Reads `ctx.calendar` only.
    pub fn new(ctx: &ToolContext) -> XsMom {
        XsMom {
            calendar: Arc::clone(&ctx.calendar),
        }
    }

    /// `MOM` of one symbol, or the reason it is ineligible: `insufficient_history`, then
    /// `non_finite` (D-209).
    fn momentum(
        &self,
        view: &dyn HistoryView,
        symbol: &Symbol,
        asof: NaiveDate,
    ) -> Result<f64, &'static str> {
        let start = self
            .calendar
            .month_end_back(asof, FROM_MONTHS_BACK)
            .and_then(|date| close_on(view, symbol, date));
        let end = self
            .calendar
            .month_end_back(asof, TO_MONTHS_BACK)
            .and_then(|date| close_on(view, symbol, date));
        let (Some(start), Some(end)) = (start, end) else {
            return Err("insufficient_history");
        };
        if !usable(start) || !usable(end) {
            return Err("non_finite");
        }
        Ok(end / start - 1.0)
    }
}

/// A close the return can divide by: finite and positive.
fn usable(close: f64) -> bool {
    close.is_finite() && close > 0.0
}

/// The adjusted close on exactly `date`, if there is one.
fn close_on(view: &dyn HistoryView, symbol: &Symbol, date: NaiveDate) -> Option<f64> {
    view.adj_closes(symbol, date, 1)
        .last()
        .filter(|(d, _)| *d == date)
        .map(|&(_, c)| c)
}

impl Strategy for XsMom {
    fn id(&self) -> &str {
        ID
    }

    fn params_canonical(&self) -> String {
        // MOM2-12 (S134-D009): months 2 to 12 before the signal month.
        format!(
            "from_month={};to_month={}",
            FROM_MONTHS_BACK,
            TO_MONTHS_BACK + 1
        )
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
        let outcomes: Vec<(&Symbol, Result<f64, &'static str>)> = universe
            .iter()
            .map(|symbol| (symbol, self.momentum(view, symbol, asof)))
            .collect();
        let ineligible: BTreeMap<Symbol, String> = outcomes
            .iter()
            .filter_map(|(symbol, outcome)| {
                outcome
                    .err()
                    .map(|reason| ((*symbol).clone(), reason.to_string()))
            })
            .collect();
        let eligible: Vec<(Symbol, f64)> = outcomes
            .iter()
            .filter_map(|(symbol, outcome)| outcome.ok().map(|mom| ((*symbol).clone(), mom)))
            .collect();
        let moms: Vec<f64> = eligible.iter().map(|(_, mom)| *mom).collect();
        let ranks: BTreeMap<Symbol, f64> = eligible
            .into_iter()
            .map(|(symbol, _)| symbol)
            .zip(average_ranks(&moms))
            .collect();
        // The mean rank is (N + 1) / 2; one ETF, or all ranks equal, gives zeros.
        let signals = demean_unit_gross(&ranks);
        Ok(SignalSet {
            asof,
            signals,
            ineligible,
        })
    }
}
