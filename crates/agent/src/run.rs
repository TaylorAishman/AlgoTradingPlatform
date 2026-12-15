//! The propose loop and bundle verification.

use std::collections::{BTreeMap, BTreeSet};

use chrono::{DateTime, NaiveDate, SubsecRound, Utc};
use pt_config::config::Config;
use pt_core::clock::Clock;
use pt_core::types::Symbol;
use pt_core::view::HistoryView;
use pt_model::client::ModelClient;
use pt_model::error::ModelError;
use pt_model::wire::{request_json, ChatRequest, Message, Role};
use pt_store::agent::{BundleRow, NewBundle, NewModelCall, NewProposal};
use pt_store::db::Store;
use serde_json::{json, Value};

use crate::agent_id::{agent_id, AgentSpec};
use crate::bundle::{build, sha256_hex, BUNDLE_VERSION};
use crate::error::AgentError;
use crate::prompt::{data_block, initial_messages, BlockLabel, SYSTEM_PROMPT};
use crate::proposal::{parse, to_json};
use crate::store_view::load_inputs;
use crate::tools::{execute, ToolEnv};
use crate::toolspec::{definitions, parse_call, ToolLimits};

/// `model.seeds` as `i64`, in config order.
fn config_seeds(cfg: &Config) -> Result<Vec<i64>, AgentError> {
    let mut seeds = Vec::new();
    for seed in &cfg.model.seeds {
        let seed = i64::try_from(*seed)
            .map_err(|_| AgentError::Invalid(format!("seed {seed} exceeds i64")))?;
        seeds.push(seed);
    }
    Ok(seeds)
}

/// The agent ID of the configured model, prompt and tools.
fn current_agent_id(cfg: &Config, seeds: &[i64], prompt_sha256: &str) -> String {
    agent_id(&AgentSpec {
        model_name: &cfg.model.name,
        weights_sha256: &cfg.model.weights_sha256,
        prompt_sha256,
        bundle_version: BUNDLE_VERSION,
        tools: &cfg.agent.tools,
        temperature: cfg.model.temperature,
        seeds,
        max_tokens: cfg.model.max_tokens,
        max_tool_calls: cfg.agent.max_tool_calls,
    })
}

/// The outcome of one `propose` call: the status of each seed, in `model.seeds` order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProposeReport {
    pub agent_id: String,
    pub session: NaiveDate,
    pub outcomes: Vec<(i64, String)>,
}

/// Loads the market view of one decision. The argument is the bundle's `created_at` (D-185).
pub type ViewLoader<'a> = dyn Fn(DateTime<Utc>) -> Result<Box<dyn HistoryView>, AgentError> + 'a;

/// Stores the bundle of `session`, then per seed one model call per turn and one proposal
/// (R-751). A reply with tool calls is answered with one `tool` message per call, in order; a
/// reply that would take the seed past `agent.max_tool_calls` runs none and ends it `tool_limit`
/// (R-752). A refused final reply ends the seed `invalid`, and an HTTP status, a malformed reply,
/// a timeout or a transport failure ends it `error`; the next seed still runs (R-753, R-1030).
/// The view is loaded once,
/// before any row is written or any request is sent (R-894). A seed with a stored proposal for
/// `session` is not sent again and reports its stored status; when every seed has one, nothing
/// is loaded, built or sent. A stored bundle of `session` is sent as stored (R-754, R-1031). Only
/// the tools of `agent.tools` that `allowlist` holds are offered for allocation (R-755).
pub fn propose(
    store: &Store,
    cfg: &Config,
    model: &ModelClient,
    views: &ViewLoader,
    allowlist: &[String],
    session: NaiveDate,
    clock: &dyn Clock,
) -> Result<ProposeReport, AgentError> {
    let seeds = config_seeds(cfg)?;
    let prompt_sha256 = sha256_hex(SYSTEM_PROMPT);
    let id = current_agent_id(cfg, &seeds, &prompt_sha256);
    // The allocatable set is `agent.tools` intersected with the owner allowlist (D-127, R-755);
    // the tools outside it are still answered. A stored bundle replaces it by its flags (D-341).
    let allocatable: BTreeSet<String> = cfg
        .agent
        .tools
        .iter()
        .filter(|tool| allowlist.contains(tool))
        .cloned()
        .collect();
    let stored: BTreeMap<i64, String> = store
        .proposals(&id)
        .map_err(|e| AgentError::Store(e.to_string()))?
        .into_iter()
        .filter(|row| row.session == session)
        .map(|row| (row.seed, row.status))
        .collect();
    let all_stored: Option<Vec<(i64, String)>> = seeds
        .iter()
        .map(|seed| stored.get(seed).map(|status| (*seed, status.clone())))
        .collect();
    if let Some(outcomes) = all_stored {
        return Ok(ProposeReport {
            agent_id: id,
            session,
            outcomes,
        });
    }
    // The stored bundle of the session is the row of the earliest `created_at`, then the lowest
    // `sha256`; it is sent as stored and its flags give the allocatable set (6.9, D-341, R-1031).
    let mut session_rows: Vec<BundleRow> = store
        .bundles(Some(&id))
        .map_err(|e| AgentError::Store(e.to_string()))?
        .into_iter()
        .filter(|bundle| bundle.session == session)
        .collect();
    session_rows.sort_by(|x, y| {
        x.created_at
            .cmp(&y.created_at)
            .then_with(|| x.sha256.cmp(&y.sha256))
    });
    let stored_bundle = match session_rows.into_iter().next() {
        Some(row) => {
            let unreadable =
                || AgentError::Invalid(format!("stored bundle {} unreadable", row.sha256));
            let flags = allocatable_flags(&row.body).ok_or_else(unreadable)?;
            let body = String::from_utf8(row.body.clone()).map_err(|_| unreadable())?;
            Some((row, flags, body))
        }
        None => None,
    };
    let created_at = match &stored_bundle {
        Some((row, _, _)) => row.created_at,
        None => clock.now_utc().trunc_subsecs(0),
    };
    let view = views(created_at)?;
    let max_bytes = usize::try_from(cfg.agent.max_bundle_bytes)
        .map_err(|_| AgentError::Invalid("max_bundle_bytes exceeds usize".to_string()))?;
    let (allocatable, body, bundle_sha256, cut_at) = match stored_bundle {
        Some((row, flags, body)) => (flags, body, row.sha256, row.cut_at),
        None => {
            let inputs = load_inputs(store, cfg, &id, &allocatable, session, created_at)?;
            let body = build(&inputs, max_bytes);
            let bundle_sha256 = sha256_hex(&body);
            store
                .put_bundle(&NewBundle {
                    sha256: &bundle_sha256,
                    agent_id: &id,
                    session,
                    cut_at: inputs.cut_at,
                    created_at,
                    version: BUNDLE_VERSION,
                    body: body.as_bytes(),
                })
                .map_err(|e| AgentError::Store(e.to_string()))?;
            (allocatable, body, bundle_sha256, inputs.cut_at)
        }
    };
    let allocatable_json = Value::from(Vec::from_iter(allocatable.iter().cloned())).to_string();
    let initial = initial_messages(&body, &allocatable);
    let tools = definitions();
    let symbols = cfg
        .universe
        .iter()
        .map(|inst| Symbol::new(&inst.symbol))
        .collect::<Result<BTreeSet<Symbol>, _>>()
        .map_err(|e| AgentError::Invalid(e.to_string()))?;
    let stocks = cfg
        .stocks
        .iter()
        .map(|stock| Symbol::new(&stock.symbol))
        .collect::<Result<BTreeSet<Symbol>, _>>()
        .map_err(|e| AgentError::Invalid(e.to_string()))?;
    let limits = ToolLimits {
        tools: &cfg.agent.tools,
        symbols: &symbols,
        stocks: &stocks,
    };
    let env = ToolEnv {
        store,
        cfg,
        view: view.as_ref(),
        allocatable: &allocatable,
        session,
        cut_at,
        created_at,
    };
    let max_tool_calls = usize::try_from(cfg.agent.max_tool_calls)
        .map_err(|_| AgentError::Invalid("max_tool_calls exceeds usize".to_string()))?;
    let mut outcomes = Vec::new();
    for seed in seeds {
        if let Some(status) = stored.get(&seed) {
            outcomes.push((seed, status.clone()));
            continue;
        }
        let mut messages = initial.clone();
        let mut executed: usize = 0;
        let mut turn: u32 = 0;
        // Each reply with tool calls adds one turn; the seed ends at a final reply or the limit.
        let (status, reason, allocation_json) = loop {
            let req = ChatRequest {
                model: &cfg.model.name,
                messages: &messages,
                tools: &tools,
                temperature: cfg.model.temperature,
                seed,
                max_tokens: cfg.model.max_tokens,
            };
            let sent = request_json(&req);
            let reply = match model.chat(&req) {
                Ok(reply) => reply,
                Err(e) => {
                    // A failed call has no reply: it is logged with no response and
                    // `latency_ms` 0 (D-270), and the seed ends `error` (R-753).
                    let (call_status, reason) = match &e {
                        ModelError::Http { status } => ("http_error", format!("http_{status}")),
                        ModelError::Malformed(_) => ("malformed", "malformed".to_string()),
                        ModelError::Timeout => ("timeout", "timeout".to_string()),
                        // No status was received: the reason tells a transport failure
                        // from an HTTP status (D-340, R-1030).
                        ModelError::Transport(_) => ("http_error", "transport".to_string()),
                        // `chat` cannot return it, only `ModelClient::new` does (A5).
                        ModelError::EndpointNotAllowed(_) => {
                            return Err(AgentError::Model(e.to_string()));
                        }
                    };
                    store
                        .log_model_call(&NewModelCall {
                            agent_id: &id,
                            session,
                            seed,
                            turn,
                            bundle_sha256: &bundle_sha256,
                            prompt_sha256: &prompt_sha256,
                            request_json: &sent,
                            response_json: None,
                            status: call_status,
                            prompt_tokens: 0,
                            completion_tokens: 0,
                            latency_ms: 0,
                            created_at: clock.now_utc(),
                        })
                        .map_err(|e| AgentError::Store(e.to_string()))?;
                    break ("error", Some(reason), None);
                }
            };
            store
                .log_model_call(&NewModelCall {
                    agent_id: &id,
                    session,
                    seed,
                    turn,
                    bundle_sha256: &bundle_sha256,
                    prompt_sha256: &prompt_sha256,
                    request_json: &sent,
                    response_json: Some(&reply.raw),
                    status: "ok",
                    prompt_tokens: reply.prompt_tokens,
                    completion_tokens: reply.completion_tokens,
                    latency_ms: reply.latency_ms,
                    created_at: clock.now_utc(),
                })
                .map_err(|e| AgentError::Store(e.to_string()))?;
            if reply.message.tool_calls.is_empty() {
                let text = reply.message.content.unwrap_or_default();
                match parse(&text, &allocatable) {
                    Ok(allocation) => break ("valid", None, Some(to_json(&allocation))),
                    // A refused final reply is stored `invalid` with its reason (R-753).
                    Err(AgentError::Proposal(reason)) => break ("invalid", Some(reason), None),
                    Err(e) => return Err(e),
                }
            }
            if executed + reply.message.tool_calls.len() > max_tool_calls {
                break ("error", Some("tool_limit".to_string()), None);
            }
            let results: Vec<Message> = reply
                .message
                .tool_calls
                .iter()
                .map(|call| {
                    let result = match parse_call(&call.name, &call.arguments, &limits) {
                        Ok(parsed) => execute(&parsed, &env),
                        Err(e) => json!({ "error": e.to_string() }).to_string(),
                    };
                    Message {
                        role: Role::Tool,
                        content: Some(data_block(BlockLabel("tool"), &result)),
                        tool_calls: Vec::new(),
                        tool_call_id: Some(call.id.clone()),
                    }
                })
                .collect();
            executed += results.len();
            messages.push(reply.message);
            messages.extend(results);
            turn += 1;
        };
        store
            .put_proposal(&NewProposal {
                agent_id: &id,
                session,
                seed,
                bundle_sha256: &bundle_sha256,
                status,
                reason: reason.as_deref(),
                allocation_json: allocation_json.as_deref(),
                allocatable_json: &allocatable_json,
                created_at: clock.now_utc(),
            })
            .map_err(|e| AgentError::Store(e.to_string()))?;
        outcomes.push((seed, status.to_string()));
    }
    Ok(ProposeReport {
        agent_id: id,
        session,
        outcomes,
    })
}

/// Rebuilds each stored bundle of the current agent ID from its stored `session`, `created_at`
/// and the `allocatable` flags of its body, and returns, in stored order, the hash of every row
/// whose stored body differs byte for byte from the rebuilt one (R-757, D-183). A body that is
/// not a JSON object with a `strategies` array cannot be the text of `build`, so its hash is
/// listed.
pub fn verify_bundles(store: &Store, cfg: &Config) -> Result<Vec<String>, AgentError> {
    let seeds = config_seeds(cfg)?;
    let id = current_agent_id(cfg, &seeds, &sha256_hex(SYSTEM_PROMPT));
    let max_bytes = usize::try_from(cfg.agent.max_bundle_bytes)
        .map_err(|_| AgentError::Invalid("max_bundle_bytes exceeds usize".to_string()))?;
    let rows = store
        .bundles(Some(&id))
        .map_err(|e| AgentError::Store(e.to_string()))?;
    let mut differing = Vec::new();
    for row in rows {
        let Some(allocatable) = allocatable_flags(&row.body) else {
            differing.push(row.sha256);
            continue;
        };
        let inputs = load_inputs(store, cfg, &id, &allocatable, row.session, row.created_at)?;
        let rebuilt = build(&inputs, max_bytes);
        if rebuilt.as_bytes() != row.body.as_slice() {
            differing.push(row.sha256);
        }
    }
    Ok(differing)
}

/// The IDs of the `strategies` rows of a stored bundle body whose `allocatable` is `true`, or
/// `None` when the body has no such array of objects.
fn allocatable_flags(body: &[u8]) -> Option<BTreeSet<String>> {
    let parsed: Value = serde_json::from_slice(body).ok()?;
    let strategies = parsed.get("strategies")?.as_array()?;
    let mut allocatable = BTreeSet::new();
    for strategy in strategies {
        let id = strategy.get("id")?.as_str()?;
        let flag = strategy.get("allocatable")?.as_bool()?;
        if flag {
            allocatable.insert(id.to_string());
        }
    }
    Some(allocatable)
}
