//! Tool definitions and the parsing of tool calls.

use std::collections::BTreeSet;

use pt_core::types::Symbol;
use pt_core::view::FeatureName;
use pt_store::pit::RecordKind;
use serde_json::{Map, Value};

use crate::error::{AgentError, ToolError};

/// The feature names a `features` call may ask for (architecture 6.4).
const FEATURE_NAMES: [&str; 3] = ["gpa", "sim_cosine", "sestm_score"];

/// The longest `entity` a `records` call may name.
const MAX_ENTITY_CHARS: usize = 32;

/// One tool call of the model, with arguments inside the limits of architecture 6.6.
#[derive(Debug, Clone, PartialEq)]
pub enum ToolCall {
    ListStrategies,
    StrategySignals {
        id: String,
    },
    Bars {
        symbol: Symbol,
        sessions: u32,
    },
    Records {
        kind: RecordKind,
        entity: Option<String>,
        days: u32,
        limit: u32,
    },
    Features {
        symbol: Symbol,
        name: FeatureName,
    },
    Regime {
        symbol: Symbol,
    },
    VolState {
        symbol: Symbol,
    },
    UniverseList,
}

/// What a tool call may name: the configured strategy tools and the universe symbols.
#[derive(Debug, Clone, Copy)]
pub struct ToolLimits<'a> {
    pub tools: &'a [String],
    pub symbols: &'a BTreeSet<Symbol>,
}

/// Parse one tool call; a call outside the tools and limits of architecture 6.6 is `AgentError::Tool`.
pub fn parse_call(
    name: &str,
    arguments_json: &str,
    limits: &ToolLimits,
) -> Result<ToolCall, ToolError> {
    let args = object(arguments_json)?;
    match name {
        "list_strategies" => {
            keys(&args, &[], &[])?;
            Ok(ToolCall::ListStrategies)
        }
        "universe" => {
            keys(&args, &[], &[])?;
            Ok(ToolCall::UniverseList)
        }
        "strategy_signals" => {
            keys(&args, &["id"], &[])?;
            let id = text(&args, "id")?;
            if !limits.tools.iter().any(|tool| tool == id) {
                return Err(refused("id is not a configured strategy tool"));
            }
            Ok(ToolCall::StrategySignals { id: id.to_string() })
        }
        "bars" => {
            keys(&args, &["symbol", "sessions"], &[])?;
            Ok(ToolCall::Bars {
                symbol: symbol(&args, limits)?,
                sessions: bounded(&args, "sessions", 252)?,
            })
        }
        "records" => {
            keys(&args, &["kind", "days", "limit"], &["entity"])?;
            Ok(ToolCall::Records {
                kind: record_kind(&args)?,
                entity: entity(&args)?,
                days: bounded(&args, "days", 365)?,
                limit: bounded(&args, "limit", 50)?,
            })
        }
        "features" => {
            keys(&args, &["symbol", "name"], &[])?;
            let symbol = symbol(&args, limits)?;
            let name = text(&args, "name")?;
            if !FEATURE_NAMES.contains(&name) {
                return Err(refused("name is not a known feature"));
            }
            let name = FeatureName::new(name).map_err(|e| refused(&e.to_string()))?;
            Ok(ToolCall::Features { symbol, name })
        }
        "regime" => {
            keys(&args, &["symbol"], &[])?;
            Ok(ToolCall::Regime {
                symbol: symbol(&args, limits)?,
            })
        }
        "vol_state" => {
            keys(&args, &["symbol"], &[])?;
            Ok(ToolCall::VolState {
                symbol: symbol(&args, limits)?,
            })
        }
        _ => Err(refused("unknown tool")),
    }
}

fn refused(reason: &str) -> AgentError {
    AgentError::Tool(reason.to_string())
}

/// The arguments as a JSON object; any other JSON value, or no JSON, is refused.
fn object(arguments_json: &str) -> Result<Map<String, Value>, ToolError> {
    match serde_json::from_str::<Value>(arguments_json) {
        Ok(Value::Object(map)) => Ok(map),
        _ => Err(refused("arguments are not a JSON object")),
    }
}

/// Refuse a missing required key and a key that is neither required nor optional.
fn keys(args: &Map<String, Value>, required: &[&str], optional: &[&str]) -> Result<(), ToolError> {
    if let Some(key) = required.iter().find(|key| !args.contains_key(**key)) {
        return Err(refused(&format!("missing argument {key}")));
    }
    let known = |key: &str| required.contains(&key) || optional.contains(&key);
    if args.keys().any(|key| !known(key)) {
        return Err(refused("unknown argument"));
    }
    Ok(())
}

fn text<'a>(args: &'a Map<String, Value>, key: &str) -> Result<&'a str, ToolError> {
    args.get(key)
        .and_then(Value::as_str)
        .ok_or_else(|| refused(&format!("{key} must be a string")))
}

/// An integer argument from 1 to `max`.
fn bounded(args: &Map<String, Value>, key: &str, max: u32) -> Result<u32, ToolError> {
    let value = args.get(key).and_then(Value::as_u64);
    match value.and_then(|v| u32::try_from(v).ok()) {
        Some(v) if (1..=max).contains(&v) => Ok(v),
        _ => Err(refused(&format!(
            "{key} must be an integer from 1 to {max}"
        ))),
    }
}

fn symbol(args: &Map<String, Value>, limits: &ToolLimits) -> Result<Symbol, ToolError> {
    let text = text(args, "symbol")?;
    match Symbol::new(text) {
        Ok(symbol) if limits.symbols.contains(&symbol) => Ok(symbol),
        _ => Err(refused("symbol is not in the universe")),
    }
}

fn record_kind(args: &Map<String, Value>) -> Result<RecordKind, ToolError> {
    match RecordKind::parse(text(args, "kind")?) {
        Some(kind) if kind != RecordKind::Document => Ok(kind),
        _ => Err(refused("kind is not a readable record kind")),
    }
}

/// The optional `entity`: at most 32 characters of `A-Z a-z 0-9 . _ -`.
fn entity(args: &Map<String, Value>) -> Result<Option<String>, ToolError> {
    if !args.contains_key("entity") {
        return Ok(None);
    }
    let entity = text(args, "entity")?;
    let allowed = |c: char| c.is_ascii_alphanumeric() || c == '.' || c == '_' || c == '-';
    if entity.chars().count() > MAX_ENTITY_CHARS || !entity.chars().all(allowed) {
        return Err(refused(
            "entity must be at most 32 characters of A-Z a-z 0-9 . _ -",
        ));
    }
    Ok(Some(entity.to_string()))
}
