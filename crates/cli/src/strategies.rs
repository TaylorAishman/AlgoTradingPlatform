//! The running strategy the commands share.

use std::sync::Arc;

use anyhow::Context;
use chrono::NaiveDate;
use pt_agent::context::tool_context;
use pt_agent::stored::StoredAgent;
use pt_calendar::calendar::TradingCalendar;
use pt_config::config::Config;
use pt_core::signal::SignalSet;
use pt_core::types::Symbol;
use pt_core::view::HistoryView;
use pt_store::db::Store;
use pt_strategy::error::StrategyError;
use pt_strategy::registry;
use pt_strategy::strategy::Strategy;
use rust_decimal::Decimal;

/// The strategy `strategy.id` names: a registry strategy, or the configured
/// agent replaying its stored proposals.
///
/// The cycle syncs the calendar before it decides, so a fresh store has no
/// calendar when the command starts. The strategy is therefore built at each
/// `signals` call, over the calendar stored at that time (D-322).
#[derive(Debug)]
pub struct RunningStrategy<'a> {
    store: &'a Store,
    cfg: &'a Config,
    /// `strategy.id`.
    id: String,
    /// Computed once, without the store: `params_canonical` reads nothing.
    params: String,
}

/// The one place `run`, `report`, `signoff report` and `flatten` get their
/// strategy from (R-765). Reads no calendar.
pub fn running_strategy<'a>(
    store: &'a Store,
    cfg: &'a Config,
) -> anyhow::Result<RunningStrategy<'a>> {
    let id = cfg.strategy.id.clone();
    let params = if is_registry_id(&id) {
        // A calendar of the one session `data.start` answers `params_canonical`,
        // which does not read the calendar.
        let placeholder =
            TradingCalendar::new(vec![cfg.data.start]).context("strategy calendar")?;
        let ctx = tool_context(cfg, Arc::new(placeholder)).context("strategy tool context")?;
        registry::build(&id, &ctx)
            .context("strategy.id")?
            .params_canonical()
    } else {
        let seed = cfg.model.seeds.first().context("model.seeds is empty")?;
        format!("seed={seed}")
    };
    Ok(RunningStrategy {
        store,
        cfg,
        id,
        params,
    })
}

fn is_registry_id(id: &str) -> bool {
    registry::IDS.contains(&id)
}

impl Strategy for RunningStrategy<'_> {
    fn id(&self) -> &str {
        &self.id
    }

    fn params_canonical(&self) -> String {
        self.params.clone()
    }

    fn signals(
        &self,
        universe: &[Symbol],
        asof: NaiveDate,
        view: &dyn HistoryView,
    ) -> Result<SignalSet, StrategyError> {
        if is_registry_id(&self.id) {
            let calendar = self
                .store
                .calendar()
                .map_err(|e| StrategyError::Invalid(format!("reading the calendar: {e}")))?;
            let ctx = tool_context(self.cfg, Arc::new(calendar))
                .map_err(|e| StrategyError::Invalid(format!("strategy tool context: {e}")))?;
            // `build` refuses only with `StrategyError::Invalid`.
            return registry::build(&self.id, &ctx)?.signals(universe, asof, view);
        }
        // `StoredAgent::new` reads the stored calendar and builds the tool context itself.
        let agent = StoredAgent::new(self.store, self.cfg, self.id.clone(), self.cfg.data.start)
            .map_err(|e| StrategyError::Invalid(format!("stored agent: {e}")))?;
        agent.signals(universe, asof, view)
    }

    /// 1 for a registry ID, read from nothing; for the agent ID, the exposure
    /// of the stored agent at `asof`, built as `signals` builds it (R-1047).
    fn exposure(&self, asof: NaiveDate) -> Result<Decimal, StrategyError> {
        if is_registry_id(&self.id) {
            return Ok(Decimal::ONE);
        }
        let agent = StoredAgent::new(self.store, self.cfg, self.id.clone(), self.cfg.data.start)
            .map_err(|e| StrategyError::Invalid(format!("stored agent: {e}")))?;
        agent.exposure(asof)
    }
}
