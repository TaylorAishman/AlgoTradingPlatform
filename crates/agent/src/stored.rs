//! A strategy that replays stored agent proposals.

use std::sync::Arc;

use chrono::NaiveDate;
use pt_config::config::Config;
use pt_core::signal::SignalSet;
use pt_core::types::Symbol;
use pt_core::view::HistoryView;
use pt_store::db::Store;
use pt_strategy::error::StrategyError;
use pt_strategy::registry::{self, ToolContext};
use pt_strategy::strategy::Strategy;
use rust_decimal::prelude::ToPrimitive;
use rust_decimal::Decimal;

use crate::blend::Blend;
use crate::context::tool_context;
use crate::error::AgentError;
use crate::proposal::{from_json, Allocation};

/// Signals the blend of the effective allocation of the primary seed at the
/// signal date (D-125, D-126, D-129).
#[derive(Debug)]
pub struct StoredAgent<'a> {
    store: &'a Store,
    agent_id: String,
    /// The first entry of `model.seeds`, the only seed that trades (D-129).
    primary_seed: i64,
    ctx: ToolContext,
}

impl<'a> StoredAgent<'a> {
    /// The stored agent `agent_id`, with the tool context of `cfg` over the
    /// stored calendar. `_start` is not read: no item states its use.
    pub fn new(
        store: &'a Store,
        cfg: &'a Config,
        agent_id: String,
        _start: NaiveDate,
    ) -> Result<Self, AgentError> {
        let first = cfg
            .model
            .seeds
            .first()
            .ok_or_else(|| AgentError::Invalid("model.seeds is empty".to_string()))?;
        let primary_seed = i64::try_from(*first)
            .map_err(|_| AgentError::Invalid("model.seeds[0] does not fit i64".to_string()))?;
        let calendar = store
            .calendar()
            .map_err(|e| AgentError::Store(e.to_string()))?;
        let ctx = tool_context(cfg, Arc::new(calendar))?;
        Ok(StoredAgent {
            store,
            agent_id,
            primary_seed,
            ctx,
        })
    }

    /// The allocation of the primary seed in force at `asof`, or `None`.
    fn allocation(&self, asof: NaiveDate) -> Result<Option<Allocation>, StrategyError> {
        let row = self
            .store
            .effective_allocation(&self.agent_id, self.primary_seed, asof)
            .map_err(|e| StrategyError::Invalid(format!("stored allocation: {e}")))?;
        let Some(json) = row.and_then(|row| row.allocation_json) else {
            return Ok(None);
        };
        let allocation = from_json(&json)
            .map_err(|e| StrategyError::Invalid(format!("stored allocation: {e}")))?;
        Ok(Some(allocation))
    }
}

/// Every universe symbol with signal 0 and none ineligible.
fn all_zero(universe: &[Symbol], asof: NaiveDate) -> SignalSet {
    SignalSet {
        asof,
        signals: universe.iter().map(|s| (s.clone(), 0.0)).collect(),
        ineligible: Default::default(),
    }
}

impl Strategy for StoredAgent<'_> {
    fn id(&self) -> &str {
        &self.agent_id
    }

    /// The primary seed, as `seed=<n>`.
    fn params_canonical(&self) -> String {
        format!("seed={}", self.primary_seed)
    }

    /// The `Blend` of the strategies of the allocation in force at `asof`,
    /// each weighted by its `f64` weight. An entry of weight 0 is not built
    /// and not called (R-1009). No stored allocation, and an allocation that
    /// is all cash, give every universe symbol signal 0. An ID of positive
    /// weight that `registry::build` refuses is its `StrategyError::Invalid`.
    fn signals(
        &self,
        universe: &[Symbol],
        asof: NaiveDate,
        view: &dyn HistoryView,
    ) -> Result<SignalSet, StrategyError> {
        let Some(allocation) = self.allocation(asof)? else {
            return Ok(all_zero(universe, asof));
        };
        let parts = allocation
            .weights
            .iter()
            .filter(|(_, weight)| **weight > Decimal::ZERO)
            .map(|(id, weight)| {
                let part = registry::build(id, &self.ctx)?;
                let weight = weight.to_f64().ok_or_else(|| {
                    StrategyError::Invalid(format!("weight of \"{id}\" is not finite"))
                })?;
                Ok((weight, part))
            })
            .collect::<Result<Vec<(f64, Box<dyn Strategy>)>, StrategyError>>()?;
        if allocation.cash == Decimal::ONE {
            return Ok(all_zero(universe, asof));
        }
        Blend::new(self.agent_id.clone(), parts).signals(universe, asof, view)
    }

    /// 1 minus the cash fraction of the allocation in force at `asof`, the
    /// same allocation `signals` reads (R-1046). No stored allocation gives 1.
    /// The tool IDs are not built, so an unknown ID does not stop it.
    fn exposure(&self, asof: NaiveDate) -> Result<Decimal, StrategyError> {
        let Some(allocation) = self.allocation(asof)? else {
            return Ok(Decimal::ONE);
        };
        Ok(Decimal::ONE - allocation.cash)
    }
}
