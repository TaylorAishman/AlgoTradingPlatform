//! R-965: `parse_call` refuses a `features` call for a symbol that `[[stocks]]` does not name
//! (D-272, S157-X09; research-llm-agents-eval card; Arch 6.6).

mod common;

use std::collections::BTreeSet;

use common::{empty_view, Setup};
use pt_agent::error::AgentError;
use pt_agent::toolspec::{parse_call, ToolCall, ToolLimits};
use pt_core::types::Symbol;
use serde_json::{json, Value};

fn set(names: &[&str]) -> BTreeSet<Symbol> {
    names
        .iter()
        .map(|n| Symbol::new(n).expect("symbol"))
        .collect()
}

fn parse(name: &str, args: &str, stocks: &[&str]) -> Result<ToolCall, AgentError> {
    let tools = vec!["tsmom-v1".to_string()];
    let symbols = set(&["AAPL", "MSFT", "SPY"]);
    let stocks = set(stocks);
    parse_call(
        name,
        args,
        &ToolLimits {
            tools: &tools,
            symbols: &symbols,
            stocks: &stocks,
        },
    )
}

fn refused_with(name: &str, args: &str, stocks: &[&str], reason: &str) {
    match parse(name, args, stocks) {
        Err(AgentError::Tool(got)) => assert_eq!(got, reason, "{name} {args}"),
        Err(other) => panic!("{name} {args}: wrong variant {other:?}"),
        Ok(call) => panic!("{name} {args} was accepted as {call:?}"),
    }
}

#[test]
fn features_for_a_stock_parses() {
    let call = parse("features", r#"{"symbol":"AAPL","name":"gpa"}"#, &["AAPL"]).expect("accepted");
    let ToolCall::Features { symbol, name } = call else {
        panic!("not Features");
    };
    assert_eq!(symbol.as_str(), "AAPL");
    assert_eq!(name.as_str(), "gpa");
}

#[test]
fn features_for_a_universe_symbol_that_is_no_stock_is_refused() {
    let reason = "symbol is not a stock";
    refused_with(
        "features",
        r#"{"symbol":"SPY","name":"gpa"}"#,
        &["AAPL"],
        reason,
    );
    refused_with(
        "features",
        r#"{"symbol":"MSFT","name":"gpa"}"#,
        &["AAPL"],
        reason,
    );
    refused_with("features", r#"{"symbol":"SPY","name":"gpa"}"#, &[], reason);
}

#[test]
fn the_universe_check_comes_before_the_stock_check_and_the_name_check_after_it() {
    refused_with(
        "features",
        r#"{"symbol":"QQQ","name":"gpa"}"#,
        &["QQQ"],
        "symbol is not in the universe",
    );
    refused_with(
        "features",
        r#"{"symbol":"SPY","name":"close"}"#,
        &["AAPL"],
        "symbol is not a stock",
    );
    refused_with(
        "features",
        r#"{"symbol":"SPY","name":5}"#,
        &["AAPL"],
        "symbol is not a stock",
    );
    refused_with(
        "features",
        r#"{"symbol":"AAPL","name":"close"}"#,
        &["AAPL"],
        "name is not a known feature",
    );
}

#[test]
fn bars_regime_and_vol_state_need_no_stock() {
    let bars = parse("bars", r#"{"symbol":"SPY","sessions":5}"#, &[]).expect("bars");
    let ToolCall::Bars { symbol, sessions } = bars else {
        panic!("not Bars");
    };
    assert_eq!((symbol.as_str(), sessions), ("SPY", 5));
    let regime = parse("regime", r#"{"symbol":"SPY"}"#, &[]).expect("regime");
    let ToolCall::Regime { symbol } = regime else {
        panic!("not Regime");
    };
    assert_eq!(symbol.as_str(), "SPY");
    let vol = parse("vol_state", r#"{"symbol":"SPY"}"#, &[]).expect("vol_state");
    let ToolCall::VolState { symbol } = vol else {
        panic!("not VolState");
    };
    assert_eq!(symbol.as_str(), "SPY");
}

#[test]
fn propose_returns_the_stock_refusal_to_the_model_and_the_seed_goes_on() {
    // The agent config has no `[[stocks]]`.
    let mut s = Setup::new();
    s.cfg.model.seeds = vec![1];
    let args = r#"{"symbol":"SPY","name":"gpa"}"#;
    let reply =
        json!({"choices": [{"message": {"role": "assistant", "content": null, "tool_calls": [
        {"id": "c1", "type": "function", "function": {"name": "features", "arguments": args}}]}}],
        "usage": {"prompt_tokens": 0, "completion_tokens": 0}})
        .to_string();
    s.mock.script(&[&reply]);

    let report = s.propose(&empty_view).expect("propose");

    assert_eq!(report.outcomes, vec![(1, "valid".to_string())]);
    let requests = s.mock.requests();
    assert_eq!(requests.len(), 2);
    let second: Value = serde_json::from_str(&requests[1]).expect("json");
    let message = &second["messages"][3];
    assert_eq!(message["role"], "tool");
    assert_eq!(
        message["content"],
        "<<<DATA tool>>>\n{\"error\":\"tool call refused: symbol is not a stock\"}\n<<<END tool>>>"
    );
    let proposals = s.store.proposals(&s.agent_id()).expect("proposals");
    assert_eq!(proposals[0].status, "valid");
}
