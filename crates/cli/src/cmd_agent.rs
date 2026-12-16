//! `agent` commands: the proposals of the local-model agent.

use std::time::Duration;

use anyhow::{anyhow, Context};
use chrono::{DateTime, NaiveDate, Utc};
use pt_agent::agent_id::config_agent_id;
use pt_agent::bundle::{sha256_hex, BUNDLE_VERSION};
use pt_agent::error::AgentError;
use pt_agent::prompt::SYSTEM_PROMPT;
use pt_agent::run::propose;
use pt_calendar::cut::{decision_session, session_cut};
use pt_config::config::Config;
use pt_core::clock::{Clock, SystemClock};
use pt_core::types::{PriceBasis, Symbol};
use pt_core::view::HistoryView;
use pt_data::view::StoreView;
use pt_model::client::ModelClient;
use pt_store::db::Store;
use pt_store::error::StoreError;
use pt_strategy::registry;

use crate::cli::AgentCmd;
use crate::wiring;

/// Run an `agent` command. The minimum stage is checked by `dispatch`.
pub fn agent(action: &AgentCmd) -> anyhow::Result<i32> {
    match action {
        AgentCmd::Propose { session } => agent_propose(*session),
        AgentCmd::Id => agent_id(),
    }
}

/// Print the agent ID of the config (`config_agent_id`), then one
/// `key=value` line per component, in the order of `AgentSpec` (R-857).
/// Refuses an `agent.tools` entry that the strategy registry does not know:
/// exit 1 and one plain line on standard error.
fn agent_id() -> anyhow::Result<i32> {
    let cfg = wiring::load_config()?;
    if let Some(unknown) = cfg.agent.tools.iter().find(|t| registry::kind(t).is_none()) {
        // Plain text, as `backtest run` writes its `--capital` refusal: the
        // refusal names the ID in quotes, which a JSON log line would escape.
        eprintln!("agent.tools: unknown strategy \"{unknown}\"");
        return Ok(1);
    }
    let id = config_agent_id(&cfg)?;
    let seeds: Vec<String> = cfg.model.seeds.iter().map(u64::to_string).collect();
    println!("{id}");
    println!("model={}", cfg.model.name);
    println!("weights_sha256={}", cfg.model.weights_sha256);
    println!("prompt_sha256={}", sha256_hex(SYSTEM_PROMPT));
    println!("bundle_version={BUNDLE_VERSION}");
    println!("tools={}", cfg.agent.tools.join(","));
    println!("temperature={}", cfg.model.temperature.normalize());
    println!("seeds={}", seeds.join(","));
    println!("max_tokens={}", cfg.model.max_tokens);
    println!("max_tool_calls={}", cfg.agent.max_tool_calls);
    Ok(0)
}

/// Record the proposals of `session`, or without it of the decision session
/// of the stored calendar (R-876), and print one line per seed, in the
/// order `propose` returns them. Exits 1 when the primary seed (the first of
/// `model.seeds`) is not `valid`, else 0 (D-129).
fn agent_propose(session: Option<NaiveDate>) -> anyhow::Result<i32> {
    let cfg = wiring::load_config()?;
    if !cfg.agent.enabled {
        return Err(anyhow!("agent is not enabled: set agent.enabled = true"));
    }
    let timeout = Duration::from_secs(u64::from(cfg.model.timeout_secs));
    let model = ModelClient::new(&cfg.model.endpoint, &cfg.model.path, timeout)
        .context("model.endpoint")?;
    let owner = wiring::load_owner()?;
    let store = wiring::open_store(&cfg.run.db_path)?;
    let clock = SystemClock;
    let now = clock.now_utc();
    let session = match session {
        Some(given) => {
            check_session(&store, given, now)?;
            given
        }
        None => default_session(&store, now)?,
    };
    let views = view_loader(&store, &cfg);
    let report = propose(
        &store,
        &cfg,
        &model,
        &views,
        &owner.strategy_allowlist,
        session,
        &clock,
    )?;
    for (seed, status) in &report.outcomes {
        println!(
            "proposal {} {} seed={seed} {status}",
            report.agent_id, report.session
        );
    }
    let primary = cfg.model.seeds.first().and_then(|s| i64::try_from(*s).ok());
    let primary_valid = report
        .outcomes
        .iter()
        .any(|(seed, status)| Some(*seed) == primary && status == "valid");
    if primary_valid {
        Ok(0)
    } else {
        Ok(1)
    }
}

/// Refuse a date that is not a stored session, or a session whose cut lies
/// after `now`.
fn check_session(store: &Store, session: NaiveDate, now: DateTime<Utc>) -> anyhow::Result<()> {
    let calendar = store.calendar().context("calendar")?;
    if !calendar.is_session(session) {
        return Err(anyhow!("{session} is not a stored session"));
    }
    let complete = session_cut(session).is_some_and(|cut| cut <= now);
    if !complete {
        return Err(anyhow!("session not complete: {session}"));
    }
    Ok(())
}

/// The last stored session whose cut is at or before `now`
/// (`decision_session`); refuses when there is none, including when no
/// session is stored.
fn default_session(store: &Store, now: DateTime<Utc>) -> anyhow::Result<NaiveDate> {
    let chosen = match store.calendar() {
        Ok(calendar) => decision_session(&calendar, now),
        Err(StoreError::NotFound(_)) => None,
        Err(e) => return Err(e).context("calendar"),
    };
    chosen.ok_or_else(|| anyhow!("no completed session in the stored calendar"))
}

/// The view loader of D-185: loads the adjusted bars of the `[[universe]]`
/// symbols plus `strategy.risk_free_symbol` from `data.feed`, as of the
/// bundle's `created_at`.
pub fn view_loader<'a>(
    store: &'a Store,
    cfg: &'a Config,
) -> impl Fn(DateTime<Utc>) -> Result<Box<dyn HistoryView>, AgentError> + 'a {
    move |created_at| {
        let symbols = cfg
            .universe
            .iter()
            .map(|i| i.symbol.as_str())
            .chain(std::iter::once(cfg.strategy.risk_free_symbol.as_str()))
            .map(|s| Symbol::new(s).map_err(|e| AgentError::Invalid(format!("symbol {s}: {e}"))))
            .collect::<Result<Vec<Symbol>, AgentError>>()?;
        let view = StoreView::load(
            store,
            &symbols,
            &cfg.data.feed,
            PriceBasis::Adjusted,
            Some(created_at),
        )
        .map_err(|e| AgentError::Store(e.to_string()))?;
        Ok(Box::new(view))
    }
}
