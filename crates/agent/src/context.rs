//! The mapping from the configuration to the strategy tool context.

use std::collections::BTreeSet;
use std::sync::Arc;

use pt_calendar::calendar::TradingCalendar;
use pt_config::config::Config;
use pt_core::types::Symbol;
use pt_strategy::estimate::VolParams;
use pt_strategy::registry::{ToolContext, ToolParams};
use rust_decimal::prelude::ToPrimitive;
use rust_decimal::Decimal;

use crate::error::AgentError;

/// The first and the last SIC code of a financial company (D-138).
const FINANCIAL_SIC_FIRST: u32 = 6000;
const FINANCIAL_SIC_LAST: u32 = 6999;

fn symbol(text: &str) -> Result<Symbol, AgentError> {
    Symbol::new(text).map_err(|e| AgentError::Invalid(e.to_string()))
}

fn count(key: &str, value: u32) -> Result<usize, AgentError> {
    usize::try_from(value).map_err(|_| AgentError::Invalid(format!("{key} does not fit a count")))
}

fn float(key: &str, value: Decimal) -> Result<f64, AgentError> {
    value
        .to_f64()
        .ok_or_else(|| AgentError::Invalid(format!("{key} is not a finite number")))
}

/// The one mapping from `Config` to the registry's `ToolContext` (R-826, D-140, D-138).
///
/// A universe symbol named by `[[stocks]]` is a stock, every other universe
/// symbol an ETF; `financial` holds the stocks with a `sic` from 6000 to 6999.
pub fn tool_context(
    cfg: &Config,
    calendar: Arc<TradingCalendar>,
) -> Result<ToolContext, AgentError> {
    let named: BTreeSet<&str> = cfg.stocks.iter().map(|s| s.symbol.as_str()).collect();
    let financial_names: BTreeSet<&str> = cfg
        .stocks
        .iter()
        .filter(|s| (FINANCIAL_SIC_FIRST..=FINANCIAL_SIC_LAST).contains(&s.sic))
        .map(|s| s.symbol.as_str())
        .collect();
    let universe = cfg
        .universe
        .iter()
        .map(|inst| symbol(&inst.symbol))
        .collect::<Result<Vec<Symbol>, AgentError>>()?;
    let (stocks, etfs): (BTreeSet<Symbol>, BTreeSet<Symbol>) = universe
        .into_iter()
        .partition(|s| named.contains(s.as_str()));
    let financial = stocks
        .iter()
        .filter(|s| financial_names.contains(s.as_str()))
        .cloned()
        .collect();
    let strategy = &cfg.strategy;
    let tools = &cfg.tools;
    Ok(ToolContext {
        calendar,
        risk_free: symbol(&strategy.risk_free_symbol)?,
        tsmom_lookbacks: strategy.lookback_months.clone(),
        etfs,
        stocks,
        financial,
        vol: VolParams {
            com_days: f64::from(strategy.vol_com_days),
            annualization: f64::from(strategy.vol_annualization),
            min_obs: count("strategy.vol_min_obs", strategy.vol_min_obs)?,
            max_obs: count("strategy.vol_max_obs", strategy.vol_max_obs)?,
        },
        params: ToolParams {
            trend_ema_alpha: float("tools.trend_ema_alpha", tools.trend_ema_alpha)?,
            trend_ema_months: tools.trend_ema_months,
            pairs_count: count("tools.pairs_count", tools.pairs_count)?,
            pairs_entry_sigmas: float("tools.pairs_entry_sigmas", tools.pairs_entry_sigmas)?,
            sestm_long_short: count("tools.sestm_long_short", tools.sestm_long_short)?,
        },
    })
}
