//! Read-only execution of tool calls against the store.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::sync::Arc;

use chrono::{DateTime, Duration, NaiveDate, Utc};
use pt_config::config::Config;
use pt_core::types::Symbol;
use pt_core::view::{FeatureName, HistoryView};
use pt_store::db::Store;
use pt_store::pit::{RecordQuery, RecordRow};
use pt_strategy::registry::{self, UniverseKind};
use pt_text::normalize::clean;
use serde_json::{json, Map, Value};

use crate::bundle::{instant_text, UniverseRow};
use crate::context::tool_context;
use crate::error::AgentError;
use crate::store_view::load_inputs;
use crate::toolspec::ToolCall;

/// The `kind` of a `list_strategies` entry, the text of a `universe` row (D-235).
const ETF_KIND: &str = "etf";
const STOCK_KIND: &str = "stock";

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
        _ => Err(AgentError::Tool("tool not available".to_string())),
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

/// The `features` result: the stored rows of feature `name` of `symbol` available before the cut
/// and computed at or before `created_at`, oldest first, each as `{available_at, period, value}`
/// with the `period` cleaned. No row gives `[]`.
fn features(env: &ToolEnv, symbol: &Symbol, name: &FeatureName) -> Result<Value, AgentError> {
    let max_chars = env.cfg.agent.max_text_chars as usize;
    let known = env
        .store
        .features_known(symbol.as_str(), name.as_str(), Some(env.created_at))
        .map_err(|e| AgentError::Store(e.to_string()))?;
    let listed = known
        .iter()
        .filter(|row| row.available_at < env.cut_at)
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
