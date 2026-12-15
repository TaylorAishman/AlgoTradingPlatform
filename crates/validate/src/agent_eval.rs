//! The evaluation of a stored agent: which sessions are scored, and the
//! statistics over them (architecture 6.12).

use std::collections::BTreeSet;

use chrono::NaiveDate;
use pt_config::config::Config;
use pt_store::agent::ProposalRow;
use pt_store::db::Store;

use crate::error::ValidateError;

/// Alpha and beta of the agent's returns regressed on a baseline's (R-850).
#[derive(Debug, Clone, PartialEq)]
pub struct Regression {
    pub alpha: f64,
    pub beta: f64,
    pub alpha_t: f64,
    pub n: usize,
}

/// The evaluation of one agent over its scored sessions.
#[derive(Debug, Clone, PartialEq)]
pub struct AgentEval {
    pub agent_id: String,
    pub first_session: NaiveDate,
    pub scored_sessions: usize,
    pub proposals: usize,
    pub invalid: usize,
    pub errors: usize,
    pub sharpe: Option<f64>,
    pub vs_static_blend: Option<Regression>,
    pub vs_benchmark: Option<Regression>,
    pub seed_l1_mean: Option<f64>,
    pub seed_missing: usize,
    pub prompt_tokens: u64,
    pub completion_tokens: u64,
    pub latency_ms_total: u64,
    pub latency_ms_max: u64,
    pub model_calls: usize,
    pub bundle_mismatches: usize,
    pub backfilled_records: u64,
}

/// Evaluates the stored proposals of `agent_id`.
///
/// The scored sessions are the sessions of the primary seed's proposals
/// strictly after the later of `model.training_cutoff` and the session of the
/// agent's first proposal (R-848, D-153). An agent without proposals returns
/// `ValidateError::Invalid`.
pub fn evaluate_agent(
    store: &Store,
    cfg: &Config,
    agent_id: &str,
) -> Result<AgentEval, ValidateError> {
    let rows = store.proposals(agent_id)?;
    let Some(first_session) = rows.iter().map(|r| r.session).min() else {
        return Err(ValidateError::Invalid(format!(
            "agent {agent_id:?} has no stored proposal"
        )));
    };
    let primary_seed = primary_seed(cfg)?;
    let start = match cfg.model.training_cutoff {
        Some(cutoff) => cutoff.max(first_session),
        None => first_session,
    };
    let scored = scored_sessions(&rows, primary_seed, start);

    Ok(AgentEval {
        agent_id: agent_id.to_string(),
        first_session,
        scored_sessions: scored.len(),
        proposals: 0,
        invalid: 0,
        errors: 0,
        sharpe: None,
        vs_static_blend: None,
        vs_benchmark: None,
        seed_l1_mean: None,
        seed_missing: 0,
        prompt_tokens: 0,
        completion_tokens: 0,
        latency_ms_total: 0,
        latency_ms_max: 0,
        model_calls: 0,
        bundle_mismatches: 0,
        backfilled_records: 0,
    })
}

/// The first entry of `model.seeds` (D-169), as the stored seed type.
fn primary_seed(cfg: &Config) -> Result<i64, ValidateError> {
    let Some(&first) = cfg.model.seeds.first() else {
        return Err(ValidateError::Invalid("model.seeds is empty".into()));
    };
    i64::try_from(first)
        .map_err(|_| ValidateError::Invalid(format!("model.seeds[0] {first} exceeds i64::MAX")))
}

/// The distinct sessions, oldest first, of the primary seed's proposals of
/// any status strictly after `start`.
fn scored_sessions(
    rows: &[ProposalRow],
    primary_seed: i64,
    start: NaiveDate,
) -> BTreeSet<NaiveDate> {
    rows.iter()
        .filter(|r| r.seed == primary_seed && r.session > start)
        .map(|r| r.session)
        .collect()
}
