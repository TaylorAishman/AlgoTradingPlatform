//! The tool registry: the strategy IDs a model may call and their shared context (Arch 6.5).

use std::collections::BTreeSet;
use std::sync::Arc;

use pt_calendar::calendar::TradingCalendar;
use pt_core::types::Symbol;

use crate::estimate::VolParams;
use crate::{benchmark, tsmom};

/// The registry IDs, in the order of the Arch 6.5 table (R-825, D-140).
pub const IDS: [&str; 16] = [
    tsmom::ID,
    benchmark::ID,
    "tsmom-combo-v1",
    "sma10-v1",
    "trend-ema-v1",
    "xsmom-v1",
    "erc-v1",
    "pairs-ggr-v1",
    "alpha101-006-v1",
    "alpha101-009-v1",
    "alpha101-012-v1",
    "alpha101-023-v1",
    "alpha101-101-v1",
    "gpa-v1",
    "lazy-prices-v1",
    "sestm-v1",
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
