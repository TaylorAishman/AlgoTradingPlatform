//! `agent` commands: the proposals of the local-model agent.

use std::path::Path;
use std::time::Duration;

use anyhow::{anyhow, Context};
use chrono::{DateTime, NaiveDate, Utc};
use pt_agent::agent_id::config_agent_id;
use pt_agent::bundle::{sha256_hex, BUNDLE_VERSION};
use pt_agent::error::AgentError;
use pt_agent::prompt::SYSTEM_PROMPT;
use pt_agent::run::{propose, verify_bundles};
use pt_agent::toolspec::definitions;
use pt_calendar::cut::{decision_session, session_cut};
use pt_config::config::Config;
use pt_core::clock::{Clock, SystemClock};
use pt_core::types::{PriceBasis, Symbol};
use pt_core::view::HistoryView;
use pt_data::view::StoreView;
use pt_model::client::ModelClient;
use pt_model::error::ModelError;
use pt_model::wire::{ChatReply, ChatRequest, Message, Role};
use pt_store::agent::BundleRow;
use pt_store::db::Store;
use pt_store::error::StoreError;
use pt_strategy::registry;
use pt_validate::agent_eval::{evaluate_agent, write_agent_report};
use serde_json::Value;

use crate::cli::AgentCmd;
use crate::wiring;

/// Run an `agent` command. The minimum stage is checked by `dispatch`.
pub fn agent(action: &AgentCmd) -> anyhow::Result<i32> {
    match action {
        AgentCmd::Propose { session } => agent_propose(*session),
        AgentCmd::Id => agent_id(),
        AgentCmd::Doctor => agent_doctor(),
        AgentCmd::Verify => agent_verify(),
        AgentCmd::Report => agent_report(),
    }
}

/// Rebuild each stored bundle of the agent ID of the config and print
/// `bundles=<n> mismatches=<m>`, then the hash of each differing bundle in
/// the order `verify_bundles` returns them (R-860, D-343). Exits 1 when any
/// bundle differs, else 0.
fn agent_verify() -> anyhow::Result<i32> {
    let cfg = wiring::load_config()?;
    let id = config_agent_id(&cfg)?;
    let store = wiring::open_store(&cfg.run.db_path)?;
    let bundles = store.bundles(Some(&id)).context("bundles")?.len();
    let mismatches = verify_bundles(&store, &cfg)?;
    println!("bundles={bundles} mismatches={}", mismatches.len());
    for sha in &mismatches {
        println!("{sha}");
    }
    if mismatches.is_empty() {
        Ok(0)
    } else {
        Ok(1)
    }
}

/// Evaluate the stored proposals of the agent ID of the config, set
/// `bundle_mismatches` from `verify_bundles` and `backfilled_records` from
/// the stored bundles, write the report into `run.output_dir` and print the
/// path of its JSON (R-861, D-364, Arch 6.10 "`trader agent report`,
/// exact"). Exits 0 whatever the verdict; a failed step is a refusal, and a
/// failure before the write writes no file and registers no trial.
fn agent_report() -> anyhow::Result<i32> {
    let cfg = wiring::load_config()?;
    let store = wiring::open_store(&cfg.run.db_path)?;
    let id = config_agent_id(&cfg)?;
    // `evaluate_agent` words this refusal differently; R-861 names this text.
    if store.proposals(&id).context("proposals")?.is_empty() {
        return Err(anyhow!("no proposals for {id}"));
    }
    let mut eval = evaluate_agent(&store, &cfg, &id)?;
    eval.bundle_mismatches = verify_bundles(&store, &cfg)?.len();
    let rows = store.bundles(Some(&id)).context("bundles")?;
    eval.backfilled_records = backfilled_sum(&rows)?;
    let path = write_agent_report(&store, &cfg, &eval, Path::new(&cfg.run.output_dir))?;
    println!("{}", path.display());
    Ok(0)
}

/// The sum of the top-level `backfilled` values of `rows`. A body that is no
/// JSON object, or whose `backfilled` is absent or no integer from 0 to
/// `u64::MAX`, adds 0. A sum above `u64::MAX` is an error.
fn backfilled_sum(rows: &[BundleRow]) -> anyhow::Result<u64> {
    let mut sum: u64 = 0;
    for row in rows {
        let backfilled = serde_json::from_slice::<Value>(&row.body)
            .ok()
            .and_then(|body| body.get("backfilled").and_then(Value::as_u64))
            .unwrap_or(0);
        sum = sum
            .checked_add(backfilled)
            .ok_or_else(|| anyhow!("backfilled_records exceeds u64"))?;
    }
    Ok(sum)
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

/// The tool that `agent doctor` offers: it takes no arguments.
const DOCTOR_TOOL: &str = "universe";

/// Test the configured model server against Arch 6.7 (R-858, D-131).
/// Request 1 offers the one tool `universe` with the first configured seed
/// and expects a call of it; request 2 answers every call and expects a
/// final text reply. Prints `ok`, or the first failed check, on standard
/// output. Needs no `agent.enabled`: the server is tested before the agent is
/// enabled.
fn agent_doctor() -> anyhow::Result<i32> {
    let cfg = wiring::load_config()?;
    let timeout = Duration::from_secs(u64::from(cfg.model.timeout_secs));
    let model = match ModelClient::new(&cfg.model.endpoint, &cfg.model.path, timeout) {
        Ok(model) => model,
        Err(e) => return Ok(doctor_failed(&e)),
    };
    let seed = cfg
        .model
        .seeds
        .first()
        .and_then(|s| i64::try_from(*s).ok())
        .ok_or_else(|| anyhow!("model.seeds: no seed that fits i64"))?;
    let tool = definitions()
        .as_array()
        .and_then(|all| {
            all.iter()
                .find(|t| t["function"]["name"].as_str() == Some(DOCTOR_TOOL))
        })
        .cloned()
        .ok_or_else(|| anyhow!("tool definition {DOCTOR_TOOL} not found"))?;
    let tools = Value::Array(vec![tool]);
    let mut messages = vec![Message {
        role: Role::User,
        content: Some(format!(
            "Call the {DOCTOR_TOOL} tool once, then reply with the text ok."
        )),
        tool_calls: Vec::new(),
        tool_call_id: None,
    }];
    let first = match doctor_chat(&model, &cfg, &messages, &tools, seed) {
        Ok(reply) => reply,
        Err(e) => return Ok(doctor_failed(&e)),
    };
    let called = first
        .message
        .tool_calls
        .iter()
        .any(|call| call.name == DOCTOR_TOOL);
    if !called {
        println!("no tool call");
        return Ok(1);
    }
    let symbols: Vec<&str> = cfg.universe.iter().map(|i| i.symbol.as_str()).collect();
    let result = serde_json::to_string(&symbols).context("tool result")?;
    let answers: Vec<Message> = first
        .message
        .tool_calls
        .iter()
        .map(|call| Message {
            role: Role::Tool,
            content: Some(result.clone()),
            tool_calls: Vec::new(),
            tool_call_id: Some(call.id.clone()),
        })
        .collect();
    messages.push(first.message);
    messages.extend(answers);
    let second = match doctor_chat(&model, &cfg, &messages, &tools, seed) {
        Ok(reply) => reply,
        Err(e) => return Ok(doctor_failed(&e)),
    };
    let is_final = second.message.tool_calls.is_empty()
        && second
            .message
            .content
            .as_deref()
            .is_some_and(|c| !c.is_empty());
    if !is_final {
        println!("no final reply");
        return Ok(1);
    }
    println!("ok");
    Ok(0)
}

/// One chat request of `agent doctor`, with the configured model, temperature
/// and token limit.
fn doctor_chat(
    model: &ModelClient,
    cfg: &Config,
    messages: &[Message],
    tools: &Value,
    seed: i64,
) -> Result<ChatReply, ModelError> {
    let req = ChatRequest {
        model: &cfg.model.name,
        messages,
        tools,
        temperature: cfg.model.temperature,
        seed,
        max_tokens: cfg.model.max_tokens,
    };
    model.chat(&req)
}

/// Print the short text of a failed `agent doctor` check and return exit 1.
fn doctor_failed(e: &ModelError) -> i32 {
    let text = match e {
        ModelError::EndpointNotAllowed(_) => "endpoint not allowed".to_string(),
        ModelError::Timeout => "timeout".to_string(),
        ModelError::Http { status } => format!("http status {status}"),
        ModelError::Malformed(_) => "malformed reply".to_string(),
        ModelError::Transport(_) => "transport error".to_string(),
    };
    println!("{text}");
    1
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
