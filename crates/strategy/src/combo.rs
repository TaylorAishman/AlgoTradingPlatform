//! The `tsmom-combo-v1` strategy (Arch 6.5): the mean of the 1-, 3- and
//! 12-month excess-return signs, computed by the landed [`Tsmom`] (Arch 6.8, D-142).

use crate::error::StrategyError;
use crate::registry::ToolContext;
use crate::strategy::Strategy;
use crate::tsmom::{Tsmom, TsmomParams};
use chrono::NaiveDate;
use pt_calendar::calendar::TradingCalendar;
use pt_core::signal::SignalSet;
use pt_core::types::Symbol;
use pt_core::view::HistoryView;
use std::collections::BTreeMap;
use std::sync::Arc;

/// The strategy id.
pub const ID: &str = "tsmom-combo-v1";

/// The fixed lookbacks of the combination, in months (S5-F02).
pub const LOOKBACK_MONTHS: [u32; 3] = [1, 3, 12];

/// The landed time-series momentum with the lookbacks [`LOOKBACK_MONTHS`].
#[derive(Debug, Clone)]
pub struct TsmomCombo {
    inner: Tsmom,
    calendar: Arc<TradingCalendar>,
    risk_free: Symbol,
}

impl TsmomCombo {
    /// Builds the combo from the context's calendar and risk-free symbol.
    /// `ctx.tsmom_lookbacks` is ignored: the lookbacks are fixed.
    pub fn new(ctx: &ToolContext) -> TsmomCombo {
        let params = TsmomParams {
            lookback_months: LOOKBACK_MONTHS.to_vec(),
            risk_free_symbol: ctx.risk_free.clone(),
        };
        TsmomCombo {
            inner: Tsmom::new(params, ctx.calendar.clone()),
            calendar: ctx.calendar.clone(),
            risk_free: ctx.risk_free.clone(),
        }
    }

    /// The dates the lookbacks read: `asof` and the month-ends 1, 3 and 12 months back
    /// that the calendar holds.
    fn dates(&self, asof: NaiveDate) -> Vec<NaiveDate> {
        let mut dates = vec![asof];
        dates.extend(
            LOOKBACK_MONTHS
                .iter()
                .filter_map(|&months| self.calendar.month_end_back(asof, months)),
        );
        dates
    }
}

/// The adjusted close on exactly `date`, if there is one.
fn close_on(view: &dyn HistoryView, symbol: &Symbol, date: NaiveDate) -> Option<f64> {
    view.adj_closes(symbol, date, 1)
        .last()
        .filter(|(d, _)| *d == date)
        .map(|&(_, c)| c)
}

/// True when a close of `symbol` on one of `dates` is not finite or not positive, so a
/// return over it is not finite or has no meaning. A missing close is left to [`Tsmom`].
fn has_bad_close(view: &dyn HistoryView, symbol: &Symbol, dates: &[NaiveDate]) -> bool {
    for &date in dates {
        if let Some(close) = close_on(view, symbol, date) {
            if !close.is_finite() || close <= 0.0 {
                return true;
            }
        }
    }
    false
}

impl Strategy for TsmomCombo {
    fn id(&self) -> &str {
        ID
    }

    fn params_canonical(&self) -> String {
        self.inner.params_canonical()
    }

    fn signals(
        &self,
        universe: &[Symbol],
        asof: NaiveDate,
        view: &dyn HistoryView,
    ) -> Result<SignalSet, StrategyError> {
        let dates = self.dates(asof);
        let risk_free_bad = has_bad_close(view, &self.risk_free, &dates);
        let mut finite = Vec::new();
        let mut non_finite = BTreeMap::new();
        for symbol in universe {
            if risk_free_bad || has_bad_close(view, symbol, &dates) {
                non_finite.insert(symbol.clone(), "non_finite".to_string());
            } else {
                finite.push(symbol.clone());
            }
        }
        let mut set = self.inner.signals(&finite, asof, view)?;
        set.ineligible.extend(non_finite);
        Ok(set)
    }
}
