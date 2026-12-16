//! The evaluation of a stored agent: which sessions are scored, and the
//! statistics over them (architecture 6.12).

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use chrono::NaiveDate;
use pt_agent::blend::Blend;
use pt_agent::context::tool_context;
use pt_agent::proposal::{from_json, Allocation};
use pt_agent::stored::StoredAgent;
use pt_calendar::calendar::TradingCalendar;
use pt_calendar::schedule::Rebalance;
use pt_config::config::Config;
use pt_core::signal::SignalSet;
use pt_core::types::{PriceBasis, Symbol};
use pt_core::view::{HistoryView, MarketView};
use pt_data::view::StoreView;
use pt_engine::decision::params_from_config;
use pt_engine::schedule::run_backtest;
use pt_engine::simulate::SimConfig;
use pt_stats::descriptive::{mean, returns_from_equity};
use pt_stats::perf::sharpe;
use pt_store::agent::ProposalRow;
use pt_store::db::Store;
use pt_store::ops::TrialRow;
use pt_strategy::benchmark;
use pt_strategy::error::StrategyError;
use pt_strategy::registry::{self, ToolContext};
use pt_strategy::strategy::Strategy;
use rust_decimal::prelude::ToPrimitive;
use rust_decimal::Decimal;
use serde_json::{json, Value};

use crate::error::ValidateError;
use crate::runner::risk_free_closes;

/// Alpha and beta of the agent's returns regressed on a baseline's (R-850).
#[derive(Debug, Clone, PartialEq)]
pub struct Regression {
    pub alpha: f64,
    pub beta: f64,
    pub alpha_t: f64,
    pub n: usize,
}

/// The least-squares fit `agent = alpha + beta * baseline + e` (6.12, D-357,
/// R-1057). `None` when the lengths differ, when there are fewer than three
/// points, when a value is not finite, when the baseline has no variation or
/// when a figure of the result is not finite. `alpha_t` is 0.0 for a fit
/// without residuals, which `pt_stats::ols::ols` refuses; for a fit with
/// residuals the three figures are those of `ols`.
pub fn regress(agent: &[f64], baseline: &[f64]) -> Option<Regression> {
    let n = agent.len();
    if n < 3 || baseline.len() != n {
        return None;
    }
    if agent.iter().chain(baseline).any(|v| !v.is_finite()) {
        return None;
    }
    let nf = n as f64;
    let mean_agent = mean(agent);
    let mean_baseline = mean(baseline);
    let sxx: f64 = baseline.iter().map(|x| (x - mean_baseline).powi(2)).sum();
    let sum_sq: f64 = baseline.iter().map(|x| x * x).sum();
    // A constant baseline whose mean is not exact in binary leaves a rounding
    // error in `sxx` instead of 0. A computed sum of `n` terms carries a
    // relative error up to about `n * f64::EPSILON` (Higham, "Accuracy and
    // Stability of Numerical Algorithms", 2nd ed., section 4.2), so an `sxx` no
    // larger than that share of the sum of squares is no variation.
    let no_variation = nf * f64::EPSILON * sum_sq;
    if sxx <= no_variation || !sxx.is_finite() {
        return None;
    }
    let sxy: f64 = baseline
        .iter()
        .zip(agent)
        .map(|(x, y)| (x - mean_baseline) * (y - mean_agent))
        .sum();
    let beta = sxy / sxx;
    let alpha = mean_agent - beta * mean_baseline;
    let sse: f64 = baseline
        .iter()
        .zip(agent)
        .map(|(x, y)| (y - alpha - beta * x).powi(2))
        .sum();
    let se = (sse / (nf - 2.0) * (1.0 / nf + mean_baseline * mean_baseline / sxx)).sqrt();
    let alpha_t = if se > 0.0 { alpha / se } else { 0.0 };
    if !(alpha.is_finite() && beta.is_finite() && alpha_t.is_finite()) {
        return None;
    }
    Some(Regression {
        alpha,
        beta,
        alpha_t,
        n,
    })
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
/// count the primary-seed rows of the scored sessions. `sharpe` is the
/// per-period Sharpe of the returns of `agent_returns` in excess of those of
/// the adjusted close of `strategy.risk_free_symbol`, `None` when no session
/// is scored (R-1056, D-356). `vs_benchmark` and `vs_static_blend` are
/// `regress` of the raw `agent` series of `agent_returns` on its `benchmark`
/// and `static_blend` series, `None` when no session is scored (R-850,
/// D-357). `seed_l1_mean` and `seed_missing` are those of `seed_dispersion`
/// (R-851). `prompt_tokens`, `completion_tokens`, `latency_ms_total`,
/// `latency_ms_max` and `model_calls` total every row of
/// `Store::model_calls(agent_id)`, scored or not, summed in `u64`; no row
/// gives 0 (R-854, D-155). An agent without proposals returns
/// `ValidateError::Invalid`; a store without a stored session returns
/// `ValidateError::Store`; a failed load of the bars returns
/// `ValidateError::Data`; the other errors are those of `agent_returns`, and a
/// missing risk-free close is `ValidateError::Invalid`, as is a `valid` row
/// whose allocation is absent or cannot be read.
pub fn evaluate_agent(
    store: &Store,
    cfg: &Config,
    agent_id: &str,
) -> Result<AgentEval, ValidateError> {
    let scored = Scored::load(store, cfg, agent_id)?;
    let counts = StatusCounts::of(&scored.rows, scored.primary_seed, &scored.sessions);
    let dispersion = seed_dispersion(&scored.rows, scored.primary_seed, &scored.sessions)?;
    let returns = if scored.sessions.is_empty() {
        None
    } else {
        Some(agent_returns(store, cfg, agent_id)?)
    };
    let sharpe = match &returns {
        Some(returns) => excess_sharpe(store, cfg, returns, &scored.sessions)?,
        None => None,
    };
    let vs_benchmark = returns
        .as_ref()
        .and_then(|r| regress(&r.agent, &r.benchmark));
    let vs_static_blend = returns
        .as_ref()
        .and_then(|r| regress(&r.agent, &r.static_blend));
    let calls = store.model_calls(agent_id)?;
    let prompt_tokens = calls.iter().map(|c| u64::from(c.prompt_tokens)).sum();
    let completion_tokens = calls.iter().map(|c| u64::from(c.completion_tokens)).sum();
    let latency_ms_total = calls.iter().map(|c| c.latency_ms).sum();
    let latency_ms_max = calls.iter().map(|c| c.latency_ms).max().unwrap_or(0);

    Ok(AgentEval {
        agent_id: agent_id.to_string(),
        first_session: scored.first_session,
        scored_sessions: scored.sessions.len(),
        proposals: counts.proposals,
        invalid: counts.invalid,
        errors: counts.errors,
        sharpe,
        vs_static_blend,
        vs_benchmark,
        seed_l1_mean: dispersion.l1_mean,
        seed_missing: dispersion.missing,
        prompt_tokens,
        completion_tokens,
        latency_ms_total,
        latency_ms_max,
        model_calls: calls.len(),
        bundle_mismatches: 0,
        backfilled_records: 0,
    })
}

/// Writes `agent-report.json` and `agent-report.md` of `eval` into `out_dir`,
/// creating it when absent, and returns the path of the JSON (R-853, D-166).
///
/// The JSON holds the identity of the agent (`agent_id`, `model.name` as
/// `model_name`, `model.weights_sha256`, `model.training_cutoff`, `null` when
/// unset), `first_session`, the counts, `invalid_fraction` and the statistics
/// under the field names of `AgentEval` (a regression as an object of its four
/// figures, `null` when absent) and `signoff`. `invalid_fraction` is
/// `(scored_sessions - proposals + invalid + errors) / scored_sessions`, 0
/// when no session is scored (6.12). `signoff` holds the criteria `sessions`
/// (`scored_sessions >= agent.signoff_min_sessions`), `fidelity`
/// (`bundle_mismatches == 0`) and `validity` (`invalid_fraction <=
/// agent.signoff_max_invalid_fraction`, compared in `Decimal`), each an
/// object of `value`, `limit` and `pass`, and `verdict`: `pass` when the
/// three hold, else `fail`. No criterion reads a return. Dates are
/// `YYYY-MM-DD`. `agent-report.md` is read from the JSON: the verdict, the
/// identity and counts, a table of both regressions and a table of the three
/// criteria. Each file is written to a `.tmp` file beside it and renamed over
/// it, the JSON first, so a second write replaces both. After both renames
/// the agent is registered in `store` as one trial of family `agent`:
/// `trial_hash` the agent ID, `n_obs` the scored sessions and `sharpe` the
/// reported value; a repeat counts one more run of the same row. With no
/// scored session no trial is registered (R-852, D-154). A failed write
/// registers nothing. More `proposals` than `scored_sessions`, a figure that
/// does not fit in `f64`, more scored sessions than `u32` holds and a failed
/// write are `ValidateError::Invalid`; a failed registration is
/// `ValidateError::Store`.
pub fn write_agent_report(
    store: &Store,
    cfg: &Config,
    eval: &AgentEval,
    out_dir: &Path,
) -> Result<PathBuf, ValidateError> {
    let report = report_json(cfg, eval)?;
    let trial = agent_trial(eval)?;
    let body = serde_json::to_string_pretty(&report)
        .map_err(|e| ValidateError::Invalid(format!("agent report JSON: {e}")))?;
    fs::create_dir_all(out_dir)
        .map_err(|e| ValidateError::Invalid(format!("create {}: {e}", out_dir.display())))?;
    let json_path = out_dir.join("agent-report.json");
    let md_path = out_dir.join("agent-report.md");
    replace_file(&json_path, body.as_bytes())?;
    replace_file(&md_path, report_md(&report).as_bytes())?;
    // After both renames, so a failed write registers no run (decisions.md Revision 25 A12).
    if let Some(trial) = trial {
        store.register_trial(&trial)?;
    }
    Ok(json_path)
}

/// The trial row of the agent (R-852, D-154); `None` when no session is scored.
fn agent_trial(eval: &AgentEval) -> Result<Option<TrialRow>, ValidateError> {
    if eval.scored_sessions == 0 {
        return Ok(None);
    }
    let Some(sharpe) = eval.sharpe else {
        return Ok(None);
    };
    let n_obs = u32::try_from(eval.scored_sessions).map_err(|_| {
        ValidateError::Invalid(format!(
            "{} scored sessions do not fit in u32",
            eval.scored_sessions
        ))
    })?;
    Ok(Some(TrialRow {
        family: "agent".to_string(),
        trial_hash: eval.agent_id.clone(),
        sharpe,
        n_obs,
        runs: 1,
    }))
}

/// The JSON of the agent report (R-853).
fn report_json(cfg: &Config, eval: &AgentEval) -> Result<Value, ValidateError> {
    let Some(valid) = eval.scored_sessions.checked_sub(eval.proposals) else {
        return Err(ValidateError::Invalid(format!(
            "{} proposals exceed {} scored sessions",
            eval.proposals, eval.scored_sessions
        )));
    };
    let not_valid = valid + eval.invalid + eval.errors;
    let fraction = if eval.scored_sessions == 0 {
        Decimal::ZERO
    } else {
        Decimal::from(not_valid) / Decimal::from(eval.scored_sessions)
    };
    let max_invalid = cfg.agent.signoff_max_invalid_fraction;
    let min_sessions = cfg.agent.signoff_min_sessions;
    // A minimum beyond `usize` cannot be reached by any count.
    let sessions_pass = usize::try_from(min_sessions).is_ok_and(|m| eval.scored_sessions >= m);
    let fidelity_pass = eval.bundle_mismatches == 0;
    let validity_pass = fraction <= max_invalid;
    let verdict = if sessions_pass && fidelity_pass && validity_pass {
        "pass"
    } else {
        "fail"
    };
    let fraction = decimal_f64(fraction, "invalid_fraction")?;
    Ok(json!({
        "agent_id": eval.agent_id,
        "model_name": cfg.model.name,
        "weights_sha256": cfg.model.weights_sha256,
        "training_cutoff": cfg.model.training_cutoff.map(|d| d.to_string()),
        "first_session": eval.first_session.to_string(),
        "scored_sessions": eval.scored_sessions,
        "proposals": eval.proposals,
        "invalid": eval.invalid,
        "errors": eval.errors,
        "invalid_fraction": fraction,
        "bundle_mismatches": eval.bundle_mismatches,
        "backfilled_records": eval.backfilled_records,
        "sharpe": eval.sharpe,
        "vs_static_blend": eval.vs_static_blend.as_ref().map(regression_json),
        "vs_benchmark": eval.vs_benchmark.as_ref().map(regression_json),
        "seed_l1_mean": eval.seed_l1_mean,
        "seed_missing": eval.seed_missing,
        "prompt_tokens": eval.prompt_tokens,
        "completion_tokens": eval.completion_tokens,
        "latency_ms_total": eval.latency_ms_total,
        "latency_ms_max": eval.latency_ms_max,
        "model_calls": eval.model_calls,
        "signoff": {
            "sessions": {
                "value": eval.scored_sessions,
                "limit": min_sessions,
                "pass": sessions_pass,
            },
            "fidelity": {
                "value": eval.bundle_mismatches,
                "limit": 0,
                "pass": fidelity_pass,
            },
            "validity": {
                "value": fraction,
                "limit": decimal_f64(max_invalid, "agent.signoff_max_invalid_fraction")?,
                "pass": validity_pass,
            },
            "verdict": verdict,
        },
    }))
}

fn regression_json(r: &Regression) -> Value {
    json!({
        "alpha": r.alpha,
        "beta": r.beta,
        "alpha_t": r.alpha_t,
        "n": r.n,
    })
}

fn decimal_f64(d: Decimal, name: &str) -> Result<f64, ValidateError> {
    d.to_f64()
        .ok_or_else(|| ValidateError::Invalid(format!("{name} {d} does not fit in f64")))
}

/// The value as report text: `-` for `null`, a string without its quotes.
fn text(v: &Value) -> String {
    match v {
        Value::Null => "-".to_string(),
        Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}

/// The markdown of the agent report, read from its JSON.
fn report_md(r: &Value) -> String {
    let fields = [
        "agent_id",
        "model_name",
        "weights_sha256",
        "training_cutoff",
        "first_session",
        "scored_sessions",
        "proposals",
        "invalid",
        "errors",
        "invalid_fraction",
        "bundle_mismatches",
        "backfilled_records",
        "sharpe",
        "seed_l1_mean",
        "seed_missing",
        "prompt_tokens",
        "completion_tokens",
        "latency_ms_total",
        "latency_ms_max",
        "model_calls",
    ];
    let lines: String = fields
        .iter()
        .map(|f| format!("- {f}: {}\n", text(&r[*f])))
        .collect();
    let regressions: String = ["vs_benchmark", "vs_static_blend"]
        .iter()
        .map(|f| {
            let g = &r[*f];
            format!(
                "| {f} | {} | {} | {} | {} |\n",
                text(&g["alpha"]),
                text(&g["beta"]),
                text(&g["alpha_t"]),
                text(&g["n"])
            )
        })
        .collect();
    let s = &r["signoff"];
    let criteria: String = ["sessions", "fidelity", "validity"]
        .iter()
        .map(|c| {
            let result = if s[*c]["pass"].as_bool() == Some(true) {
                "PASS"
            } else {
                "FAIL"
            };
            format!(
                "| {c} | {} | {} | {result} |\n",
                text(&s[*c]["value"]),
                text(&s[*c]["limit"])
            )
        })
        .collect();
    format!(
        "# Agent report\n\nVerdict: {}\n\n{lines}\n## Regressions\n\n\
         | Baseline | Alpha | Beta | Alpha t | n |\n| --- | --- | --- | --- | --- |\n\
         {regressions}\n## Sign-off\n\n\
         | Criterion | Value | Limit | Result |\n| --- | --- | --- | --- |\n{criteria}\n\
         No criterion reads a return: the sign-off judges fidelity and leakage controls.\n",
        text(&s["verdict"]).to_uppercase()
    )
}

/// Writes `bytes` to a temporary file beside `path`, then renames it over
/// `path`. On a failed rename the temporary file is removed.
fn replace_file(path: &Path, bytes: &[u8]) -> Result<(), ValidateError> {
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(".tmp");
    let tmp = PathBuf::from(tmp);
    let io = |e: std::io::Error| ValidateError::Invalid(format!("write {}: {e}", path.display()));
    fs::write(&tmp, bytes).map_err(io)?;
    fs::rename(&tmp, path).map_err(|e| {
        // The rename error is the one reported; a temporary file that cannot be
        // removed either adds nothing the caller can act on.
        let _ = fs::remove_file(&tmp);
        io(e)
    })
}

/// The per-period Sharpe of the returns of `agent_returns` in excess of the
/// risk-free returns: `excess[i] = agent[i] - (c(d_i) / c(s_i) - 1)`, with
/// `s_i` the scored session `sessions[i]`, `d_i` its next session and `c` the
/// adjusted close of `strategy.risk_free_symbol` (6.12, D-356). No scored
/// session gives `None`. A missing close is `ValidateError::Invalid`.
fn excess_sharpe(
    store: &Store,
    cfg: &Config,
    returns: &AgentReturns,
    sessions: &[NaiveDate],
) -> Result<Option<f64>, ValidateError> {
    if sessions.is_empty() {
        return Ok(None);
    }
    let (Some(&from), Some(&to)) = (sessions.first(), returns.dates.last()) else {
        return Ok(None);
    };
    let closes = risk_free_closes(store, cfg, from, to)?;
    let close = |d: &NaiveDate| {
        closes.get(d).copied().ok_or_else(|| {
            ValidateError::Invalid(format!("no {} close on {d}", cfg.strategy.risk_free_symbol))
        })
    };
    let excess = returns
        .agent
        .iter()
        .zip(sessions.iter().zip(&returns.dates))
        .map(|(agent, (session, date))| Ok(agent - (close(date)? / close(session)? - 1.0)))
        .collect::<Result<Vec<f64>, ValidateError>>()?;
    Ok(Some(sharpe(&excess)))
}

/// The dated raw daily returns of an agent over its scored sessions.
#[derive(Debug, Clone, PartialEq)]
pub struct AgentReturns {
    /// `next_session` of each scored session, oldest first.
    pub dates: Vec<NaiveDate>,
    /// The return of the agent dated by the entry of `dates` at the same index.
    pub agent: Vec<f64>,
    /// The return of the baseline `bh-volscaled-v1` alone, dated as `agent`.
    pub benchmark: Vec<f64>,
    /// The return of the baseline `static-blend`, dated as `agent`.
    pub static_blend: Vec<f64>,
}

/// The returns of the stored agent `agent_id` over the scored sessions of
/// `evaluate_agent` (R-849, R-1051, D-353, D-354).
///
/// The `StoredAgent` of the primary seed is simulated by `run_backtest` with
/// one rebalance per scored session `s`, traded on `next_session(s)`, from the
/// first scored session to the next session of the last, with
/// `backtest.initial_capital`, the cost `cost.shadow` and the adjusted view of
/// `evaluate_agent`. `agent[i]` is the return of the equity on `dates[i]`;
/// no risk-free rate is subtracted. `benchmark` is the baseline
/// `bh-volscaled-v1`, built by `registry::build` with `tool_context` over the
/// stored calendar, simulated alike on the same schedule; it does not read
/// the stored proposals (R-1053, D-355). `static_blend` is the baseline
/// `static-blend`, simulated alike: at each signal date equal fractions of
/// the allocatable tools of the primary-seed row in force, no cash; an empty
/// set gives weight 0 (R-1054, D-355). No scored session gives empty
/// vectors. The errors are those of `evaluate_agent`; a stored agent, a tool
/// context or a baseline that cannot be built, and a stored allocatable set
/// that is no JSON array of strings, are `ValidateError::Invalid`, and a
/// failed simulation `ValidateError::Engine`.
pub fn agent_returns(
    store: &Store,
    cfg: &Config,
    agent_id: &str,
) -> Result<AgentReturns, ValidateError> {
    let scored = Scored::load(store, cfg, agent_id)?;
    let schedule = scored.schedule()?;
    let ctx = tool_context(cfg, Arc::new(scored.calendar.clone()))
        .map_err(|e| ValidateError::Invalid(format!("tool context: {e}")))?;
    let blend = StaticBlend::new(ctx.clone(), &scored.rows, scored.primary_seed)?;
    let agent = StoredAgent::new(store, cfg, agent_id.to_string(), cfg.data.start)
        .map_err(|e| ValidateError::Invalid(format!("stored agent: {e}")))?;
    let returns = simulated_returns(cfg, &scored, &schedule, &agent)?;
    let baseline = registry::build(benchmark::ID, &ctx)
        .map_err(|e| ValidateError::Invalid(format!("strategy {:?}: {e}", benchmark::ID)))?;
    let benchmark = simulated_returns(cfg, &scored, &schedule, baseline.as_ref())?;
    let static_blend = simulated_returns(cfg, &scored, &schedule, &blend)?;
    Ok(AgentReturns {
        dates: schedule.iter().map(|r| r.trade_date).collect(),
        agent: returns,
        benchmark,
        static_blend,
    })
}

/// The baseline `static-blend` (6.12, D-355): at a signal date, equal
/// fractions of the allocatable tools of the primary-seed row in force, and
/// no cash.
struct StaticBlend {
    ctx: ToolContext,
    primary_seed: i64,
    /// The session and the allocatable IDs of each primary-seed row, of any
    /// status, oldest first.
    sets: Vec<(NaiveDate, Vec<String>)>,
}

impl StaticBlend {
    /// Reads the allocatable set of each primary-seed row of `rows`. A stored
    /// text that is no JSON array of strings is `ValidateError::Invalid`.
    fn new(
        ctx: ToolContext,
        rows: &[ProposalRow],
        primary_seed: i64,
    ) -> Result<StaticBlend, ValidateError> {
        let mut sets = rows
            .iter()
            .filter(|r| r.seed == primary_seed)
            .map(|r| {
                let ids: Vec<String> = serde_json::from_str(&r.allocatable_json).map_err(|e| {
                    ValidateError::Invalid(format!("allocatable set of {}: {e}", r.session))
                })?;
                Ok((r.session, ids))
            })
            .collect::<Result<Vec<_>, ValidateError>>()?;
        sets.sort_by_key(|(session, _)| *session);
        Ok(StaticBlend {
            ctx,
            primary_seed,
            sets,
        })
    }

    /// The IDs of the row with the latest session on or before `asof`; no
    /// such row gives none.
    fn set_at(&self, asof: NaiveDate) -> &[String] {
        let end = self.sets.partition_point(|(session, _)| *session <= asof);
        match self.sets[..end].last() {
            Some((_, ids)) => ids,
            None => &[],
        }
    }
}

impl Strategy for StaticBlend {
    fn id(&self) -> &str {
        "static-blend"
    }

    /// The primary seed, as `seed=<n>`.
    fn params_canonical(&self) -> String {
        format!("seed={}", self.primary_seed)
    }

    /// The `Blend` of the IDs of the set in force at `asof`, each with the
    /// fraction `1 / n`. An empty set gives every universe symbol signal 0.
    /// An ID that `registry::build` refuses is its error.
    fn signals(
        &self,
        universe: &[Symbol],
        asof: NaiveDate,
        view: &dyn HistoryView,
    ) -> Result<SignalSet, StrategyError> {
        let ids = self.set_at(asof);
        if ids.is_empty() {
            return Ok(SignalSet {
                asof,
                signals: universe.iter().map(|s| (s.clone(), 0.0)).collect(),
                ineligible: Default::default(),
            });
        }
        let fraction = 1.0 / ids.len() as f64;
        let parts = ids
            .iter()
            .map(|id| Ok((fraction, registry::build(id, &self.ctx)?)))
            .collect::<Result<Vec<(f64, Box<dyn Strategy>)>, StrategyError>>()?;
        Blend::new(self.id().to_string(), parts).signals(universe, asof, view)
    }
}

/// The stored rows of an agent and what its simulation reads: the stored
/// calendar, the universe, the adjusted view and the scored sessions.
struct Scored {
    rows: Vec<ProposalRow>,
    first_session: NaiveDate,
    primary_seed: i64,
    calendar: TradingCalendar,
    universe: Vec<Symbol>,
    view: StoreView,
    /// The scored sessions, oldest first (R-1049, R-1050).
    sessions: Vec<NaiveDate>,
}

impl Scored {
    /// Reads the proposals of `agent_id`, the stored calendar and the bars,
    /// and selects the scored sessions. No proposal is
    /// `ValidateError::Invalid`, no stored session `ValidateError::Store`, a
    /// failed load of the bars `ValidateError::Data`.
    fn load(store: &Store, cfg: &Config, agent_id: &str) -> Result<Scored, ValidateError> {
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
        let universe = universe_symbols(cfg)?;
        let symbols = bound_symbols(cfg, &universe)?;
        let view = StoreView::load(store, &symbols, &cfg.data.feed, PriceBasis::Adjusted, None)?;
        let sessions = cut_at_missing_bar(&calendar, &view, &symbols, candidates).to_vec();
        Ok(Scored {
            rows,
            first_session,
            primary_seed,
            calendar,
            universe,
            view,
            sessions,
        })
    }

    /// One rebalance per scored session, traded on its next session.
    fn schedule(&self) -> Result<Vec<Rebalance>, ValidateError> {
        self.sessions
            .iter()
            .map(|&session| {
                let Some(next) = self.calendar.next_session(session) else {
                    return Err(ValidateError::Invalid(format!(
                        "no stored session after {session}"
                    )));
                };
                Ok(Rebalance {
                    signal_date: session,
                    trade_date: next,
                })
            })
            .collect()
    }
}

/// The daily returns of `strategy` simulated on `schedule`, one per
/// rebalance: from the signal date of the first to the trade date of the
/// last, with `backtest.initial_capital` and `cost.shadow` (6.12). An empty
/// schedule gives no return.
fn simulated_returns(
    cfg: &Config,
    scored: &Scored,
    schedule: &[Rebalance],
    strategy: &dyn Strategy,
) -> Result<Vec<f64>, ValidateError> {
    let (Some(first), Some(last)) = (schedule.first(), schedule.last()) else {
        return Ok(Vec::new());
    };
    let params = params_from_config(cfg);
    let sim = SimConfig {
        start: first.signal_date,
        end: last.trade_date,
        initial_capital: cfg.backtest.initial_capital,
        cost: cfg.cost.shadow,
        limits: params.limits.clone(),
        universe: scored.universe.clone(),
    };
    let result = run_backtest(
        &sim,
        schedule,
        &shortable_symbols(cfg, &scored.universe),
        strategy,
        &scored.view,
        &scored.calendar,
        &params,
    )?;
    let equity = result
        .equity
        .iter()
        .map(|(_, e)| {
            e.to_f64()
                .ok_or_else(|| ValidateError::Invalid(format!("equity {e} does not fit in f64")))
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok(returns_from_equity(&equity))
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

/// The `[[universe]]` symbols in config order.
fn universe_symbols(cfg: &Config) -> Result<Vec<Symbol>, ValidateError> {
    cfg.universe
        .iter()
        .map(|item| symbol(&item.symbol))
        .collect()
}

/// The symbols of `universe`, the `[[universe]]` symbols in config order,
/// whose entry is shortable.
fn shortable_symbols(cfg: &Config, universe: &[Symbol]) -> BTreeSet<Symbol> {
    cfg.universe
        .iter()
        .zip(universe)
        .filter(|(item, _)| item.shortable)
        .map(|(_, s)| s.clone())
        .collect()
}

/// `universe`, then `strategy.risk_free_symbol` unless the universe holds it:
/// the symbols of the simulation view (6.12).
fn bound_symbols(cfg: &Config, universe: &[Symbol]) -> Result<Vec<Symbol>, ValidateError> {
    let mut symbols = universe.to_vec();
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

/// The dispersion across seeds over the scored sessions (R-851, 6.12 "Seed
/// dispersion").
struct SeedDispersion {
    /// The mean of `seed_l1` over the scored sessions where it is defined;
    /// `None` when there is none.
    l1_mean: Option<f64>,
    /// The scored sessions where `seed_l1` is not defined.
    missing: usize,
}

/// The dispersion of `rows` over the sessions of `scored`. `seed_l1` of a
/// session is defined when the primary seed and at least one other stored
/// seed hold a `valid` row on it. A `valid` row whose allocation is absent or
/// cannot be read is `ValidateError::Invalid`.
fn seed_dispersion(
    rows: &[ProposalRow],
    primary_seed: i64,
    scored: &[NaiveDate],
) -> Result<SeedDispersion, ValidateError> {
    let per_session = scored
        .iter()
        .map(|&session| session_l1(rows, primary_seed, session))
        .collect::<Result<Vec<Option<Decimal>>, ValidateError>>()?;
    let defined: Vec<Decimal> = per_session.into_iter().flatten().collect();
    let missing = scored.len() - defined.len();
    if defined.is_empty() {
        return Ok(SeedDispersion {
            l1_mean: None,
            missing,
        });
    }
    let total: Decimal = defined.iter().sum();
    let mean = total / Decimal::from(defined.len());
    let Some(l1_mean) = mean.to_f64() else {
        return Err(ValidateError::Invalid(format!(
            "seed dispersion {mean} does not fit in f64"
        )));
    };
    Ok(SeedDispersion {
        l1_mean: Some(l1_mean),
        missing,
    })
}

/// `seed_l1` of `session`: the mean, over the other seeds with a `valid` row
/// on it, of the L1 distance of their allocation to that of the `valid`
/// primary-seed row. `None` without a `valid` primary-seed row or without a
/// `valid` row of another seed.
fn session_l1(
    rows: &[ProposalRow],
    primary_seed: i64,
    session: NaiveDate,
) -> Result<Option<Decimal>, ValidateError> {
    let valid: Vec<&ProposalRow> = rows
        .iter()
        .filter(|r| r.session == session && r.status == "valid")
        .collect();
    let Some(primary) = valid.iter().find(|r| r.seed == primary_seed) else {
        return Ok(None);
    };
    let primary = stored_allocation(primary)?;
    let distances = valid
        .iter()
        .filter(|r| r.seed != primary_seed)
        .map(|r| Ok(l1_distance(&primary, &stored_allocation(r)?)))
        .collect::<Result<Vec<Decimal>, ValidateError>>()?;
    if distances.is_empty() {
        return Ok(None);
    }
    let total: Decimal = distances.iter().sum();
    Ok(Some(total / Decimal::from(distances.len())))
}

/// The allocation of a `valid` row, read by `proposal::from_json`.
fn stored_allocation(row: &ProposalRow) -> Result<Allocation, ValidateError> {
    let Some(json) = &row.allocation_json else {
        return Err(ValidateError::Invalid(format!(
            "valid proposal of seed {} on {} has no allocation",
            row.seed, row.session
        )));
    };
    from_json(json).map_err(|e| {
        ValidateError::Invalid(format!(
            "allocation of seed {} on {}: {e}",
            row.seed, row.session
        ))
    })
}

/// The sum of the absolute differences of `a` and `b` over the strategy
/// fractions and the cash; a strategy absent from one side is 0 there.
fn l1_distance(a: &Allocation, b: &Allocation) -> Decimal {
    let ids: BTreeSet<&String> = a.weights.keys().chain(b.weights.keys()).collect();
    let fractions: Decimal = ids
        .into_iter()
        .map(|id| {
            let x = a.weights.get(id).copied().unwrap_or(Decimal::ZERO);
            let y = b.weights.get(id).copied().unwrap_or(Decimal::ZERO);
            (x - y).abs()
        })
        .sum();
    fractions + (a.cash - b.cash).abs()
}
