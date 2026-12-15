//! The evaluation of a stored agent: which sessions are scored, and the
//! statistics over them (architecture 6.12).

use chrono::NaiveDate;
use pt_calendar::calendar::TradingCalendar;
use pt_config::config::Config;
use pt_core::types::{PriceBasis, Symbol};
use pt_core::view::MarketView;
use pt_data::view::StoreView;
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
/// The scored sessions are the stored calendar sessions strictly after the
/// later of `model.training_cutoff` and the session of the agent's first
/// proposal, and on or before the last session that holds a primary-seed
/// proposal of any status (R-848, R-1049, D-153, D-351), cut before the first
/// whose next session is not stored or lacks an execution bar of a universe
/// symbol or of the risk-free symbol in the adjusted view of `data.feed`
/// (R-1050, D-352). The cut is no error. `proposals`, `invalid` and `errors`
/// count the primary-seed rows of the scored sessions. An agent without
/// proposals returns `ValidateError::Invalid`; a store without a stored
/// session returns `ValidateError::Store`; a failed load of the bars returns
/// `ValidateError::Data`.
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
    let calendar = store.calendar()?;
    let candidates = scored_sessions(&calendar, &rows, primary_seed, start);
    let symbols = bound_symbols(cfg)?;
    let view = StoreView::load(store, &symbols, &cfg.data.feed, PriceBasis::Adjusted, None)?;
    let scored = cut_at_missing_bar(&calendar, &view, &symbols, candidates);
    let counts = StatusCounts::of(&rows, primary_seed, scored);

    Ok(AgentEval {
        agent_id: agent_id.to_string(),
        first_session,
        scored_sessions: scored.len(),
        proposals: counts.proposals,
        invalid: counts.invalid,
        errors: counts.errors,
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

/// The stored calendar sessions, oldest first, strictly after `start` and on
/// or before the last session of a primary-seed row of any status (R-1049).
/// Without a primary-seed row there is none.
fn scored_sessions<'a>(
    calendar: &'a TradingCalendar,
    rows: &[ProposalRow],
    primary_seed: i64,
    start: NaiveDate,
) -> &'a [NaiveDate] {
    let last = rows
        .iter()
        .filter(|r| r.seed == primary_seed)
        .map(|r| r.session)
        .max();
    let Some(last) = last else {
        return &[];
    };
    let Some(first) = start.succ_opt() else {
        return &[];
    };
    calendar.sessions_between(first, last)
}

/// The `[[universe]]` symbols in config order, then `strategy.risk_free_symbol`
/// unless the universe holds it: the symbols of the simulation view (6.12).
fn bound_symbols(cfg: &Config) -> Result<Vec<Symbol>, ValidateError> {
    let mut symbols = cfg
        .universe
        .iter()
        .map(|item| symbol(&item.symbol))
        .collect::<Result<Vec<_>, _>>()?;
    let risk_free = symbol(&cfg.strategy.risk_free_symbol)?;
    if !symbols.contains(&risk_free) {
        symbols.push(risk_free);
    }
    Ok(symbols)
}

fn symbol(s: &str) -> Result<Symbol, ValidateError> {
    Symbol::new(s).map_err(|e| ValidateError::Invalid(format!("symbol {s:?}: {e}")))
}

/// The candidates before the first whose next session is not stored or lacks
/// an execution bar of one of `symbols` (R-1050, D-352). The bars of a
/// candidate itself are not read.
fn cut_at_missing_bar<'a>(
    calendar: &TradingCalendar,
    view: &StoreView,
    symbols: &[Symbol],
    candidates: &'a [NaiveDate],
) -> &'a [NaiveDate] {
    let end = candidates
        .iter()
        .position(|&s| !next_session_has_bars(calendar, view, symbols, s))
        .unwrap_or(candidates.len());
    &candidates[..end]
}

/// Whether the session after `session` is stored and holds an execution bar
/// of every one of `symbols`.
fn next_session_has_bars(
    calendar: &TradingCalendar,
    view: &StoreView,
    symbols: &[Symbol],
    session: NaiveDate,
) -> bool {
    let Some(next) = calendar.next_session(session) else {
        return false;
    };
    symbols.iter().all(|s| view.exec_bar(s, next).is_some())
}

/// The primary-seed rows of the scored sessions, by status (R-1049).
struct StatusCounts {
    proposals: usize,
    invalid: usize,
    errors: usize,
}

impl StatusCounts {
    /// Counts the rows of `primary_seed` whose session is one of `scored`. A
    /// session holds at most one row of a seed.
    fn of(rows: &[ProposalRow], primary_seed: i64, scored: &[NaiveDate]) -> Self {
        let mut counts = StatusCounts {
            proposals: 0,
            invalid: 0,
            errors: 0,
        };
        let scored_rows = rows
            .iter()
            .filter(|r| r.seed == primary_seed && scored.binary_search(&r.session).is_ok());
        for row in scored_rows {
            counts.proposals += 1;
            match row.status.as_str() {
                "invalid" => counts.invalid += 1,
                "error" => counts.errors += 1,
                _ => {}
            }
        }
        counts
    }
}
