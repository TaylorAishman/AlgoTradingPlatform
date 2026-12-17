//! Read-only execution of tool calls against the store.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::sync::Arc;

use chrono::{DateTime, Datelike, Duration, NaiveDate, Utc};
use pt_config::config::Config;
use pt_core::types::Symbol;
use pt_core::view::{FeatureName, HistoryView};
use pt_stats::changepoint::{bocpd, BocpdParams};
use pt_store::db::Store;
use pt_store::pit::{FeatureRow, RecordQuery, RecordRow};
use pt_strategy::estimate::{estimate_risk, VolParams};
use pt_strategy::registry::{self, UniverseKind};
use pt_text::normalize::clean;
use rust_decimal::prelude::ToPrimitive;
use rust_decimal::Decimal;
use serde_json::{json, Map, Value};

use crate::bundle::{instant_text, UniverseRow};
use crate::context::tool_context;
use crate::error::AgentError;
use crate::store_view::{known_by, load_inputs};
use crate::toolspec::ToolCall;

/// The `kind` of a `list_strategies` entry, the text of a `universe` row (D-235).
const ETF_KIND: &str = "etf";
const STOCK_KIND: &str = "stock";

/// The most rows a `features` answer holds, the latest, one per stored period; the bound of
/// `bars` (R-1020, D-335).
const FEATURE_ROWS: usize = 252;
/// The answer of `vol_state` and `regime` for a symbol without the closes they need (R-758,
/// R-737).
const NO_BARS: &str = "no bars";
/// The closes `vol_state` reads for one month: 31 days and the close before the first (Arch 6.8).
const MONTH_CLOSES: usize = 32;
/// `rv_month` scales the month's J returns to 22 sessions, then annualises by 12 (Arch 6.8).
const MONTH_SESSIONS: f64 = 22.0;
const MONTHS_PER_YEAR: f64 = 12.0;
/// The closes `regime` reads: 504 daily returns and the close before the first (R-737).
const REGIME_CLOSES: usize = 505;
/// The tail mass of `regime`'s run-length distribution (D-152, R-737).
const REGIME_TAIL_MASS: f64 = 0.0001;

/// What a tool reads: the store, the config and the market view, as of one bundle (Arch 6.6).
pub struct ToolEnv<'a> {
    pub store: &'a Store,
    pub cfg: &'a Config,
    pub view: &'a dyn HistoryView,
    pub allocatable: &'a BTreeSet<String>,
    pub session: NaiveDate,
    pub cut_at: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
}

impl fmt::Debug for ToolEnv<'_> {
    // `HistoryView` is not `Debug`: the view is left out.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ToolEnv")
            .field("store", self.store)
            .field("cfg", self.cfg)
            .field("allocatable", self.allocatable)
            .field("session", &self.session)
            .field("cut_at", &self.cut_at)
            .field("created_at", &self.created_at)
            .finish_non_exhaustive()
    }
}

/// The canonical JSON answer to one tool call; an error is `{"error":"<text>"}`.
pub fn execute(call: &ToolCall, env: &ToolEnv) -> String {
    let answer = match call {
        ToolCall::Records {
            kind,
            entity,
            days,
            limit,
        } => match env
            .cut_at
            .checked_sub_signed(Duration::days(i64::from(*days)))
        {
            Some(from) => records(
                env,
                &RecordQuery {
                    kind: *kind,
                    entity: entity.as_deref(),
                    cut: env.cut_at,
                    available_from: Some(from),
                    limit: *limit,
                },
            ),
            None => Err(AgentError::Tool("days is out of range".to_string())),
        },
        ToolCall::UniverseList => universe(env),
        ToolCall::Bars { symbol, sessions } => Ok(bars(env, symbol, *sessions)),
        ToolCall::Features { symbol, name } => features(env, symbol, name),
        ToolCall::ListStrategies => list_strategies(env),
        ToolCall::StrategySignals { id } => strategy_signals(env, id),
        ToolCall::VolState { symbol } => vol_state(env, symbol),
        ToolCall::Regime { symbol } => regime(env, symbol),
    };
    match answer {
        Ok(value) => value.to_string(),
        Err(e) => json!({ "error": e.to_string() }).to_string(),
    }
}

/// The records `query` selects, oldest first, each as `{available_at, entity, external_id,
/// fields}` with every text cleaned. A `records` call reads from `days` days before the cut.
fn records(env: &ToolEnv, query: &RecordQuery) -> Result<Value, AgentError> {
    let max_chars = env.cfg.agent.max_text_chars as usize;
    let rows = env
        .store
        .records_before(query)
        .map_err(|e| AgentError::Store(e.to_string()))?;
    let listed = rows
        .iter()
        .map(|row| record_value(row, max_chars))
        .collect::<Result<Vec<Value>, AgentError>>()?;
    Ok(Value::Array(listed))
}

/// One record of a `records` result; field names are kept, field values are cleaned.
fn record_value(row: &RecordRow, max_chars: usize) -> Result<Value, AgentError> {
    let fields: BTreeMap<String, String> = serde_json::from_str(&row.fields_json)
        .map_err(|e| AgentError::Store(format!("fields of record {}: {e}", row.id)))?;
    let cleaned = fields
        .iter()
        .map(|(name, raw)| {
            let text = clean(raw.as_bytes(), max_chars).text;
            (name.clone(), Value::String(text))
        })
        .collect::<Map<String, Value>>();
    Ok(json!({
        "available_at": instant_text(row.available_at),
        "entity": clean(row.entity.as_bytes(), max_chars).text,
        "external_id": clean(row.external_id.as_bytes(), max_chars).text,
        "fields": Value::Object(cleaned),
    }))
}

/// The `universe` section of the bundle: the rows `load_inputs` gives, ordered by symbol then
/// kind, each as `{kind, symbol}`.
fn universe(env: &ToolEnv) -> Result<Value, AgentError> {
    let inputs = load_inputs(
        env.store,
        env.cfg,
        "",
        env.allocatable,
        env.session,
        env.created_at,
    )?;
    let mut rows: Vec<UniverseRow> = inputs.universe;
    rows.sort_by(|a, b| a.symbol.cmp(&b.symbol).then_with(|| a.kind.cmp(&b.kind)));
    let listed = rows
        .into_iter()
        .map(|row| json!({ "kind": row.kind, "symbol": row.symbol }))
        .collect();
    Ok(Value::Array(listed))
}

/// The `bars` result: the latest `sessions` adjusted bars of `symbol` through the session, oldest
/// first, from `env.view`, each as `{close, date, high, low, open, volume}`. No bar gives `[]`.
fn bars(env: &ToolEnv, symbol: &Symbol, sessions: u32) -> Value {
    let listed = env
        .view
        .adj_bars(symbol, env.session, sessions as usize)
        .into_iter()
        .map(|bar| {
            json!({
                "close": bar.close,
                "date": bar.date.to_string(),
                "high": bar.high,
                "low": bar.low,
                "open": bar.open,
                "volume": bar.volume,
            })
        })
        .collect();
    Value::Array(listed)
}

/// The `features` result: of the stored rows of feature `name` of `symbol` available before the
/// cut and computed before `created_at` plus one second (R-1098), per stored `period` the row
/// latest by `available_at`, then `id`; of those the latest `FEATURE_ROWS`; oldest first, each as
/// `{available_at, period, value}` with the `period` cleaned. No row gives `[]` (R-1020, D-335).
fn features(env: &ToolEnv, symbol: &Symbol, name: &FeatureName) -> Result<Value, AgentError> {
    let max_chars = env.cfg.agent.max_text_chars as usize;
    let known_at = known_by(env.created_at)?;
    let known = env
        .store
        .features_known(symbol.as_str(), name.as_str(), Some(known_at))
        .map_err(|e| AgentError::Store(e.to_string()))?;
    // `features_known` returns the rows by `available_at`, then `id`, so the last row inserted
    // for a stored `period` is its latest.
    let latest: BTreeMap<&str, &FeatureRow> = known
        .iter()
        .filter(|row| row.available_at < env.cut_at)
        .fold(BTreeMap::new(), |mut latest, row| {
            latest.insert(row.period.as_str(), row);
            latest
        });
    let mut kept: Vec<&FeatureRow> = latest.into_values().collect();
    kept.sort_by_key(|row| (row.available_at, row.id));
    let dropped = kept.len().saturating_sub(FEATURE_ROWS);
    let listed = kept
        .into_iter()
        .skip(dropped)
        .map(|row| {
            json!({
                "available_at": instant_text(row.available_at),
                "period": clean(row.period.as_bytes(), max_chars).text,
                "value": row.value,
            })
        })
        .collect();
    Ok(Value::Array(listed))
}

/// The `list_strategies` result: one `{allocatable, id, kind}` per entry of `agent.tools`,
/// ordered by id; `kind` is `etf` or `stock`, the universe kind of the registry table.
fn list_strategies(env: &ToolEnv) -> Result<Value, AgentError> {
    let mut ids: Vec<&String> = env.cfg.agent.tools.iter().collect();
    ids.sort();
    let listed = ids
        .into_iter()
        .map(|id| {
            let kind = match registry::kind(id) {
                Some(UniverseKind::Etf) => ETF_KIND,
                Some(UniverseKind::Stock) => STOCK_KIND,
                None => {
                    return Err(AgentError::Strategy(format!("unknown strategy \"{id}\"")));
                }
            };
            Ok(json!({
                "allocatable": env.allocatable.contains(id),
                "id": id,
                "kind": kind,
            }))
        })
        .collect::<Result<Vec<Value>, AgentError>>()?;
    Ok(Value::Array(listed))
}

/// The `strategy_signals` result: `{asof, ineligible, signals}` of the registry strategy `id`
/// at the session on `env.view`, passed every `[[universe]]` symbol; `registry::build` keeps
/// those of the strategy's kind (Arch 6.6). A strategy error is the error of the call.
fn strategy_signals(env: &ToolEnv, id: &str) -> Result<Value, AgentError> {
    let calendar = env
        .store
        .calendar()
        .map_err(|e| AgentError::Store(e.to_string()))?;
    let ctx = tool_context(env.cfg, Arc::new(calendar))?;
    let strategy = registry::build(id, &ctx).map_err(|e| AgentError::Strategy(e.to_string()))?;
    let universe = env
        .cfg
        .universe
        .iter()
        .map(|inst| Symbol::new(&inst.symbol).map_err(|e| AgentError::Invalid(e.to_string())))
        .collect::<Result<Vec<Symbol>, AgentError>>()?;
    let set = strategy
        .signals(&universe, env.session, env.view)
        .map_err(|e| AgentError::Strategy(e.to_string()))?;
    let ineligible = set
        .ineligible
        .iter()
        .map(|(symbol, reason)| (symbol.to_string(), Value::String(reason.clone())))
        .collect::<Map<String, Value>>();
    let signals = set
        .signals
        .iter()
        .map(|(symbol, signal)| (symbol.to_string(), json!(signal)))
        .collect::<Map<String, Value>>();
    Ok(json!({
        "asof": set.asof.to_string(),
        "ineligible": Value::Object(ineligible),
        "signals": Value::Object(signals),
    }))
}

/// The `vol_state` result (Arch 6.8, information only, D-141): `ewma`, the `estimate_risk`
/// volatility of `symbol` at the session with the config's `VolParams`; `rv_month` over the
/// returns of the last complete calendar month; `scale_target = sizing.target_vol / ewma`;
/// `scale_inverse_variance = 1 / rv_month^2`. A figure that cannot be formed is `null`. A
/// symbol with no close through the session gives `{"error":"no bars"}`.
fn vol_state(env: &ToolEnv, symbol: &Symbol) -> Result<Value, AgentError> {
    if env.view.adj_closes(symbol, env.session, 1).is_empty() {
        return Ok(json!({ "error": NO_BARS }));
    }
    let risk = estimate_risk(
        std::slice::from_ref(symbol),
        env.session,
        env.view,
        &vol_params(env.cfg)?,
    );
    let ewma = risk.vols.get(symbol).copied();
    let target_vol = env.cfg.sizing.target_vol.to_f64().ok_or_else(|| {
        AgentError::Invalid("sizing.target_vol is not a finite number".to_string())
    })?;
    let rv_month = month_volatility(env, symbol);
    Ok(json!({
        "ewma": finite(ewma),
        "rv_month": finite(rv_month),
        "scale_inverse_variance": finite(rv_month.map(|rv| 1.0 / (rv * rv))),
        "scale_target": finite(ewma.map(|vol| target_vol / vol)),
    }))
}

/// The `regime` result (Arch 6.8, D-152): the `bocpd` run-length summary of the simple returns
/// of the last 505 closes of `symbol` through the session, with `tools.bocpd_lambda`,
/// `tools.bocpd_a`, `tools.bocpd_b` and tail mass 0.0001. Fewer than 2 closes give
/// `{"error":"no bars"}`.
fn regime(env: &ToolEnv, symbol: &Symbol) -> Result<Value, AgentError> {
    let closes = env.view.adj_closes(symbol, env.session, REGIME_CLOSES);
    if closes.len() < 2 {
        return Ok(json!({ "error": NO_BARS }));
    }
    let returns: Vec<f64> = closes
        .windows(2)
        .map(|pair| pair[1].1 / pair[0].1 - 1.0)
        .collect();
    let tools = &env.cfg.tools;
    let params = BocpdParams {
        lambda: decimal_f64(tools.bocpd_lambda, "tools.bocpd_lambda")?,
        a: decimal_f64(tools.bocpd_a, "tools.bocpd_a")?,
        b: decimal_f64(tools.bocpd_b, "tools.bocpd_b")?,
        tail_mass: REGIME_TAIL_MASS,
    };
    let summary = bocpd(&returns, &params).map_err(|e| AgentError::Invalid(e.to_string()))?;
    Ok(json!({
        "expected_run_length": summary.expected_run_length,
        "map_run_length": summary.map_run_length,
        "n": summary.n,
        "p_run_under_5": summary.p_run_under_5,
        "predictive_vol": summary.predictive_vol,
    }))
}

/// The config decimal `value` as an `f64`; `key` names it in the error.
fn decimal_f64(value: Decimal, key: &str) -> Result<f64, AgentError> {
    value
        .to_f64()
        .ok_or_else(|| AgentError::Invalid(format!("{key} is not a finite number")))
}

/// The `VolParams` of `[strategy]`, mapped as `tool_context` maps them. `tool_context` is not
/// called: it needs the stored calendar, which `vol_state` does not read.
fn vol_params(cfg: &Config) -> Result<VolParams, AgentError> {
    let strategy = &cfg.strategy;
    let min_obs = usize::try_from(strategy.vol_min_obs).map_err(|_| {
        AgentError::Invalid("strategy.vol_min_obs does not fit a count".to_string())
    })?;
    let max_obs = usize::try_from(strategy.vol_max_obs).map_err(|_| {
        AgentError::Invalid("strategy.vol_max_obs does not fit a count".to_string())
    })?;
    Ok(VolParams {
        com_days: f64::from(strategy.vol_com_days),
        annualization: f64::from(strategy.vol_annualization),
        min_obs,
        max_obs,
    })
}

/// `sqrt(12 * (22 / J) * sum r_j^2)` over the J daily returns dated in the calendar month before
/// the session's month; a return's previous close may lie in the month before. `None` when J < 2.
fn month_volatility(env: &ToolEnv, symbol: &Symbol) -> Option<f64> {
    let month_start = env.session.with_day(1)?;
    let last_day = month_start.pred_opt()?;
    let first_day = last_day.with_day(1)?;
    let closes = env.view.adj_closes(symbol, last_day, MONTH_CLOSES);
    let mut count: u32 = 0;
    let mut sum_squares = 0.0;
    for pair in closes.windows(2) {
        let (date, close) = pair[1];
        if date >= first_day {
            let r = close / pair[0].1 - 1.0;
            sum_squares += r * r;
            count += 1;
        }
    }
    if count < 2 {
        return None;
    }
    let j = f64::from(count);
    Some((MONTHS_PER_YEAR * (MONTH_SESSIONS / j) * sum_squares).sqrt())
}

/// A figure written as a JSON number, or `null` when it is absent, zero-divided or not finite.
fn finite(value: Option<f64>) -> Value {
    match value {
        Some(x) if x.is_finite() => json!(x),
        _ => Value::Null,
    }
}
