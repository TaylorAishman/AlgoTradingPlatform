//! R-745: `parse_call` accepts only the tools and arguments of Arch 6.6 (S157-X09, S9-D108, D-156).

use std::collections::BTreeSet;

use pt_agent::error::AgentError;
use pt_agent::toolspec::{parse_call, ToolCall, ToolLimits};
use pt_core::types::Symbol;
use pt_core::view::FeatureName;
use pt_store::pit::RecordKind;

fn parse(name: &str, args: &str) -> Result<ToolCall, AgentError> {
    let tools = vec!["tsmom-v1".to_string()];
    let symbols = BTreeSet::from([Symbol::new("SPY").expect("symbol")]);
    parse_call(
        name,
        args,
        &ToolLimits {
            tools: &tools,
            symbols: &symbols,
            stocks: &symbols,
        },
    )
}

fn ok(name: &str, args: &str) -> ToolCall {
    match parse(name, args) {
        Ok(call) => call,
        Err(e) => panic!("{name} {args} refused: {e}"),
    }
}

fn refused(name: &str, args: &str) {
    match parse(name, args) {
        Err(AgentError::Tool(reason)) => {
            assert!(!reason.is_empty(), "{name} {args}: empty reason");
        }
        Err(other) => panic!("{name} {args}: wrong variant {other:?}"),
        Ok(_) => panic!("{name} {args} was accepted"),
    }
}

#[test]
fn bars_with_a_universe_symbol_and_valid_sessions_parses() {
    let ToolCall::Bars { symbol, sessions } = ok("bars", r#"{"symbol":"SPY","sessions":5}"#) else {
        panic!("not Bars");
    };
    assert_eq!(symbol.as_str(), "SPY");
    assert_eq!(sessions, 5);
    let ToolCall::Bars { sessions, .. } = ok("bars", r#"{"symbol":"SPY","sessions":252}"#) else {
        panic!("not Bars");
    };
    assert_eq!(sessions, 252);
    let ToolCall::Bars { sessions, .. } = ok("bars", r#"{"sessions":1,"symbol":"SPY"}"#) else {
        panic!("not Bars");
    };
    assert_eq!(sessions, 1);
}

#[test]
fn bars_refuses_bad_sessions_symbols_keys_and_argument_shapes() {
    for args in [
        r#"{"symbol":"SPY","sessions":0}"#,
        r#"{"symbol":"SPY","sessions":253}"#,
        r#"{"symbol":"SPY","sessions":-1}"#,
        r#"{"symbol":"SPY","sessions":"5"}"#,
        r#"{"symbol":"SPY","sessions":5.5}"#,
        r#"{"symbol":"QQQ","sessions":5}"#,
        r#"{"symbol":"spy","sessions":5}"#,
        r#"{"symbol":5,"sessions":5}"#,
        r#"{"symbol":"SPY","sessions":5,"extra":1}"#,
        r#"{"symbol":"SPY"}"#,
        r#"{"sessions":5}"#,
        "{}",
        "[]",
        "5",
        "null",
        "not json",
        "",
    ] {
        refused("bars", args);
    }
}

#[test]
fn unknown_tool_names_are_refused() {
    refused("submit_order", "{}");
    refused("Bars", r#"{"symbol":"SPY","sessions":5}"#);
    refused("", "{}");
}

#[test]
fn strategy_signals_accepts_only_a_configured_tool_id() {
    let ToolCall::StrategySignals { id } = ok("strategy_signals", r#"{"id":"tsmom-v1"}"#) else {
        panic!("not StrategySignals");
    };
    assert_eq!(id, "tsmom-v1");
    refused("strategy_signals", r#"{"id":"erc-v1"}"#);
    refused("strategy_signals", "{}");
    refused("strategy_signals", r#"{"id":"tsmom-v1","x":1}"#);
}

#[test]
fn records_parses_in_bounds_arguments() {
    let ToolCall::Records {
        kind,
        entity,
        days,
        limit,
    } = ok("records", r#"{"kind":"headline","days":7,"limit":50}"#)
    else {
        panic!("not Records");
    };
    assert_eq!(
        (kind, entity, days, limit),
        (RecordKind::Headline, None, 7, 50)
    );
    let name = "A".repeat(32);
    let args = format!(r#"{{"kind":"filing","entity":"{name}","days":365,"limit":1}}"#);
    let ToolCall::Records {
        kind,
        entity,
        days,
        limit,
    } = ok("records", &args)
    else {
        panic!("not Records");
    };
    assert_eq!(
        (kind, entity, days, limit),
        (RecordKind::Filing, Some(name), 365, 1)
    );
    let ToolCall::Records { entity, .. } = ok(
        "records",
        r#"{"kind":"event","entity":"a.B_c-9","days":1,"limit":1}"#,
    ) else {
        panic!("not Records");
    };
    assert_eq!(entity.as_deref(), Some("a.B_c-9"));
}

#[test]
fn records_refuses_out_of_bound_arguments() {
    let long = format!(
        r#"{{"kind":"headline","entity":"{}","days":7,"limit":5}}"#,
        "A".repeat(33)
    );
    for args in [
        r#"{"kind":"headline","days":7,"limit":51}"#,
        r#"{"kind":"headline","days":7,"limit":0}"#,
        r#"{"kind":"headline","days":366,"limit":5}"#,
        r#"{"kind":"headline","days":0,"limit":5}"#,
        r#"{"kind":"document","days":7,"limit":5}"#,
        r#"{"kind":"bogus","days":7,"limit":5}"#,
        r#"{"kind":"headline","entity":"x'; DROP","days":7,"limit":5}"#,
        r#"{"kind":"headline","entity":"a b","days":7,"limit":5}"#,
        r#"{"days":7,"limit":5}"#,
        r#"{"kind":"headline","limit":5}"#,
        r#"{"kind":"headline","days":7}"#,
        r#"{"kind":"headline","days":7,"limit":5,"x":1}"#,
        r#"{"kind":"headline","days":"7","limit":5}"#,
        long.as_str(),
    ] {
        refused("records", args);
    }
}

#[test]
fn symbol_tools_and_argument_free_tools_parse_exactly() {
    assert!(matches!(
        ok("list_strategies", "{}"),
        ToolCall::ListStrategies
    ));
    assert!(matches!(ok("universe", "{}"), ToolCall::UniverseList));
    let ToolCall::Regime { symbol } = ok("regime", r#"{"symbol":"SPY"}"#) else {
        panic!("not Regime");
    };
    assert_eq!(symbol.as_str(), "SPY");
    let ToolCall::VolState { symbol } = ok("vol_state", r#"{"symbol":"SPY"}"#) else {
        panic!("not VolState");
    };
    assert_eq!(symbol.as_str(), "SPY");
    let ToolCall::Features { symbol, name } = ok("features", r#"{"symbol":"SPY","name":"gpa"}"#)
    else {
        panic!("not Features");
    };
    assert_eq!(symbol.as_str(), "SPY");
    assert_eq!(name, FeatureName::new("gpa").expect("name"));
}

#[test]
fn symbol_tools_and_argument_free_tools_refuse_bad_arguments() {
    refused("list_strategies", r#"{"x":1}"#);
    refused("universe", r#"{"x":1}"#);
    refused("universe", "[]");
    for tool in ["regime", "vol_state"] {
        refused(tool, r#"{"symbol":"QQQ"}"#);
        refused(tool, r#"{"symbol":"spy"}"#);
        refused(tool, "{}");
        refused(tool, r#"{"symbol":"SPY","x":1}"#);
    }
    refused("features", r#"{"symbol":"QQQ","name":"gpa"}"#);
    refused("features", r#"{"symbol":"SPY","name":"Bad Name"}"#);
    refused("features", r#"{"symbol":"SPY"}"#);
    refused("features", "{}");
}
