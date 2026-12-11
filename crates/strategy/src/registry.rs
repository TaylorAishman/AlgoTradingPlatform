//! The tool registry: the strategy IDs a model may call and their shared context (Arch 6.5).

use std::collections::BTreeSet;
use std::sync::Arc;

use pt_calendar::calendar::TradingCalendar;
use pt_core::types::Symbol;

use crate::alphas::Alpha;
use crate::benchmark::LongOnly;
use crate::combo::TsmomCombo;
use crate::erc::Erc;
use crate::error::StrategyError;
use crate::estimate::VolParams;
use crate::gpa::Gpa;
use crate::lazy::LazyPrices;
use crate::pairs::PairsGgr;
use crate::sestm_signal::SestmSignal;
use crate::sma::Sma10;
use crate::strategy::Strategy;
use crate::trend_ema::TrendEma;
use crate::tsmom::{Tsmom, TsmomParams};
use crate::xsmom::XsMom;
use crate::{benchmark, combo, erc, gpa, lazy, pairs, sestm_signal, sma, trend_ema, tsmom, xsmom};

/// The registry IDs, in the order of the Arch 6.5 table (R-825, D-140).
pub const IDS: [&str; 16] = [
    tsmom::ID,
    benchmark::ID,
    combo::ID,
    sma::ID,
    trend_ema::ID,
    xsmom::ID,
    erc::ID,
    pairs::ID,
    "alpha101-006-v1",
    "alpha101-009-v1",
    "alpha101-012-v1",
    "alpha101-023-v1",
    "alpha101-101-v1",
    gpa::ID,
    lazy::ID,
    sestm_signal::ID,
];

/// The universe a strategy reads: ETFs or stocks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UniverseKind {
    Etf,
    Stock,
}

/// The `[tools]` parameters of the registry strategies.
#[derive(Debug, Clone, PartialEq)]
pub struct ToolParams {
    pub trend_ema_alpha: f64,
    pub trend_ema_months: u32,
    pub pairs_count: usize,
    pub pairs_entry_sigmas: f64,
    pub sestm_long_short: usize,
}

impl Default for ToolParams {
    /// The `[tools]` defaults (R-825, D-140).
    fn default() -> Self {
        ToolParams {
            trend_ema_alpha: 0.2,
            trend_ema_months: 36,
            pairs_count: 20,
            pairs_entry_sigmas: 2.0,
            sestm_long_short: 50,
        }
    }
}

/// Everything a registry strategy needs to be built.
#[derive(Debug, Clone)]
pub struct ToolContext {
    pub calendar: Arc<TradingCalendar>,
    pub risk_free: Symbol,
    pub tsmom_lookbacks: Vec<u32>,
    pub etfs: BTreeSet<Symbol>,
    pub stocks: BTreeSet<Symbol>,
    pub financial: BTreeSet<Symbol>,
    pub vol: VolParams,
    pub params: ToolParams,
}

/// Builds the strategy of a registry ID from the shared context (R-821, D-140).
///
/// An ID outside `IDS` gives `StrategyError::Invalid("unknown strategy \"<id>\"")`.
pub fn build(id: &str, ctx: &ToolContext) -> Result<Box<dyn Strategy>, StrategyError> {
    let strategy: Box<dyn Strategy> = match id {
        tsmom::ID => Box::new(Tsmom::new(
            TsmomParams {
                lookback_months: ctx.tsmom_lookbacks.clone(),
                risk_free_symbol: ctx.risk_free.clone(),
            },
            ctx.calendar.clone(),
        )),
        benchmark::ID => Box::new(LongOnly::new(ctx.calendar.clone())),
        combo::ID => Box::new(TsmomCombo::new(ctx)),
        sma::ID => Box::new(Sma10::new(ctx)),
        trend_ema::ID => Box::new(TrendEma::new(ctx)),
        xsmom::ID => Box::new(XsMom::new(ctx)),
        erc::ID => Box::new(Erc::new(ctx)),
        pairs::ID => Box::new(PairsGgr::new(ctx)),
        "alpha101-006-v1" | "alpha101-009-v1" | "alpha101-012-v1" | "alpha101-023-v1"
        | "alpha101-101-v1" => Box::new(Alpha::new(id, ctx)?),
        gpa::ID => Box::new(Gpa::new(ctx)),
        lazy::ID => Box::new(LazyPrices::new(ctx)),
        sestm_signal::ID => Box::new(SestmSignal::new(ctx)),
        _ => return Err(StrategyError::Invalid(format!("unknown strategy \"{id}\""))),
    };
    Ok(strategy)
}

/// The universe kind a registry ID reads, by the Arch 6.5 table; `None` for an ID outside `IDS`.
pub fn kind(id: &str) -> Option<UniverseKind> {
    match id {
        tsmom::ID
        | benchmark::ID
        | combo::ID
        | sma::ID
        | trend_ema::ID
        | xsmom::ID
        | erc::ID
        | pairs::ID => Some(UniverseKind::Etf),
        "alpha101-006-v1"
        | "alpha101-009-v1"
        | "alpha101-012-v1"
        | "alpha101-023-v1"
        | "alpha101-101-v1"
        | gpa::ID
        | lazy::ID
        | sestm_signal::ID => Some(UniverseKind::Stock),
        _ => None,
    }
}
