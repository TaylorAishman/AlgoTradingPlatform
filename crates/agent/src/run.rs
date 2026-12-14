//! The propose loop and bundle verification.

use std::collections::BTreeSet;

use chrono::{DateTime, NaiveDate, SubsecRound, Utc};
use pt_config::config::Config;
use pt_core::clock::Clock;
use pt_core::view::HistoryView;
use pt_model::client::ModelClient;
use pt_model::wire::{request_json, ChatRequest};
use pt_store::agent::{NewBundle, NewModelCall, NewProposal};
use pt_store::db::Store;
use serde_json::Value;

use crate::agent_id::{agent_id, AgentSpec};
use crate::bundle::{build, sha256_hex, BUNDLE_VERSION};
use crate::error::AgentError;
use crate::prompt::{initial_messages, SYSTEM_PROMPT};
use crate::proposal::{parse, to_json};
use crate::store_view::load_inputs;

/// The outcome of one `propose` call: the status of each seed, in `model.seeds` order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProposeReport {
    pub agent_id: String,
    pub session: NaiveDate,
    pub outcomes: Vec<(i64, String)>,
}

/// Loads the market view of one decision. The argument is the bundle's `created_at` (D-185).
pub type ViewLoader<'a> = dyn Fn(DateTime<Utc>) -> Result<Box<dyn HistoryView>, AgentError> + 'a;

/// Stores the bundle of `session`, then one model call and one proposal per seed (R-751). The
/// view is loaded once, before any row is written or any request is sent (R-894).
pub fn propose(
    store: &Store,
    cfg: &Config,
    model: &ModelClient,
    views: &ViewLoader,
    _allowlist: &[String],
    session: NaiveDate,
    clock: &dyn Clock,
) -> Result<ProposeReport, AgentError> {
    let mut seeds = Vec::new();
    for seed in &cfg.model.seeds {
        let seed = i64::try_from(*seed)
            .map_err(|_| AgentError::Invalid(format!("seed {seed} exceeds i64")))?;
        seeds.push(seed);
    }
    let prompt_sha256 = sha256_hex(SYSTEM_PROMPT);
    let id = agent_id(&AgentSpec {
        model_name: &cfg.model.name,
        weights_sha256: &cfg.model.weights_sha256,
        prompt_sha256: &prompt_sha256,
        bundle_version: BUNDLE_VERSION,
        tools: &cfg.agent.tools,
        temperature: cfg.model.temperature,
        seeds: &seeds,
        max_tokens: cfg.model.max_tokens,
        max_tool_calls: cfg.agent.max_tool_calls,
    });
    let allocatable: BTreeSet<String> = cfg.agent.tools.iter().cloned().collect();
    let allocatable_json = Value::from(Vec::from_iter(allocatable.iter().cloned())).to_string();
    let created_at = clock.now_utc().trunc_subsecs(0);
    let _view = views(created_at)?;
    let max_bytes = usize::try_from(cfg.agent.max_bundle_bytes)
        .map_err(|_| AgentError::Invalid("max_bundle_bytes exceeds usize".to_string()))?;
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
    let messages = initial_messages(&body, &allocatable);
    let mut outcomes = Vec::new();
    for seed in seeds {
        let req = ChatRequest {
            model: &cfg.model.name,
            messages: &messages,
            tools: &Value::Array(Vec::new()),
            temperature: cfg.model.temperature,
            seed,
            max_tokens: cfg.model.max_tokens,
        };
        let reply = model
            .chat(&req)
            .map_err(|e| AgentError::Model(e.to_string()))?;
        store
            .log_model_call(&NewModelCall {
                agent_id: &id,
                session,
                seed,
                turn: 0,
                bundle_sha256: &bundle_sha256,
                prompt_sha256: &prompt_sha256,
                request_json: &request_json(&req),
                response_json: Some(&reply.raw),
                status: "ok",
                prompt_tokens: reply.prompt_tokens,
                completion_tokens: reply.completion_tokens,
                latency_ms: reply.latency_ms,
                created_at: clock.now_utc(),
            })
            .map_err(|e| AgentError::Store(e.to_string()))?;
        let text = reply.message.content.unwrap_or_default();
        let allocation_json = to_json(&parse(&text, &allocatable)?);
        store
            .put_proposal(&NewProposal {
                agent_id: &id,
                session,
                seed,
                bundle_sha256: &bundle_sha256,
                status: "valid",
                reason: None,
                allocation_json: Some(&allocation_json),
                allocatable_json: &allocatable_json,
                created_at: clock.now_utc(),
            })
            .map_err(|e| AgentError::Store(e.to_string()))?;
        outcomes.push((seed, "valid".to_string()));
    }
    Ok(ProposeReport {
        agent_id: id,
        session,
        outcomes,
    })
}
