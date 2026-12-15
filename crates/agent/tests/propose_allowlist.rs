//! R-755: `propose` offers for allocation only the tools in the owner allowlist (D-127, S2-R27;
//! research-llm-agents-eval card; Arch 6.9 "Allocatable set").

mod common;

use common::{empty_view, session, Setup};
use pt_agent::error::AgentError;
use pt_agent::prompt::{data_block, BlockLabel};
use pt_agent::run::{propose, ProposeReport};
use serde_json::{json, Value};

const TSMOM_ONLY: &str = r#"{"allocation":{"tsmom-v1":"0.6"},"cash":"0.4"}"#;
const BENCHMARK_ONLY: &str = r#"{"allocation":{"bh-volscaled-v1":"0.6"},"cash":"0.4"}"#;
const ALL_CASH: &str = r#"{"allocation":{},"cash":"1"}"#;

fn reply(content: &str) -> String {
    json!({
        "choices": [{"message": {"role": "assistant", "content": content}}],
        "usage": {"prompt_tokens": 0, "completion_tokens": 0}
    })
    .to_string()
}

fn signals_call_reply() -> String {
    let call = json!({"id": "c1", "type": "function", "function": {
        "name": "strategy_signals", "arguments": r#"{"id":"bh-volscaled-v1"}"#}});
    json!({"choices": [{"message": {"role": "assistant", "content": null, "tool_calls": [call]}}],
        "usage": {"prompt_tokens": 0, "completion_tokens": 0}})
    .to_string()
}

/// One seed, so each scripted reply is one turn of that seed.
fn one_seed() -> Setup {
    let mut s = Setup::new();
    s.cfg.model.seeds = vec![1];
    s.store
        .put_sessions(&[session()])
        .expect("the calendar is stored");
    s
}

fn propose_with(s: &Setup, allowlist: &[&str]) -> Result<ProposeReport, AgentError> {
    let allowlist: Vec<String> = allowlist.iter().map(|id| id.to_string()).collect();
    propose(
        &s.store,
        &s.cfg,
        &s.client,
        &empty_view,
        &allowlist,
        session(),
        &s.clock,
    )
}

fn first_user_message(s: &Setup) -> String {
    let request: Value = serde_json::from_str(&s.mock.requests()[0]).expect("json");
    request["messages"][1]["content"]
        .as_str()
        .expect("user text")
        .to_string()
}

#[test]
fn the_user_message_offers_only_the_allowlisted_tool() {
    let s = one_seed();
    s.mock.script(&[&reply(TSMOM_ONLY)]);

    let report = propose_with(&s, &["tsmom-v1"]).expect("propose");

    assert_eq!(report.outcomes, vec![(1, "valid".to_string())]);
    let user = first_user_message(&s);
    assert!(
        user.ends_with(&data_block(BlockLabel("allocatable"), r#"["tsmom-v1"]"#)),
        "{user}"
    );
}

#[test]
fn an_allocation_to_a_tool_outside_the_allowlist_is_invalid_unknown_strategy() {
    let s = one_seed();
    s.mock.script(&[&reply(BENCHMARK_ONLY)]);

    let report = propose_with(&s, &["tsmom-v1"]).expect("propose");

    assert_eq!(report.outcomes, vec![(1, "invalid".to_string())]);
    let rows = s.store.proposals(&s.agent_id()).expect("proposals");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].status, "invalid");
    assert_eq!(rows[0].reason.as_deref(), Some("unknown_strategy"));
    assert_eq!(rows[0].allocation_json, None);
}

#[test]
fn strategy_signals_of_a_tool_outside_the_allowlist_is_still_answered() {
    let s = one_seed();
    s.mock.script(&[&signals_call_reply()]);

    let report = propose_with(&s, &["tsmom-v1"]).expect("propose");

    assert_eq!(report.outcomes, vec![(1, "valid".to_string())]);
    let request: Value = serde_json::from_str(&s.mock.requests()[1]).expect("json");
    let content = request["messages"][3]["content"].as_str().expect("text");
    let inner = content
        .strip_prefix("<<<DATA tool>>>\n")
        .and_then(|c| c.strip_suffix("\n<<<END tool>>>"))
        .expect("a tool block");
    let answer: Value = serde_json::from_str(inner).expect("json");
    assert!(answer.get("error").is_none(), "{answer}");
    assert_eq!(answer["asof"], json!("2024-03-01"));
}

#[test]
fn the_stored_allocatable_set_is_the_allowlisted_tools() {
    let s = one_seed();
    s.mock.script(&[&reply(TSMOM_ONLY)]);

    propose_with(&s, &["tsmom-v1"]).expect("propose");

    let rows = s.store.proposals(&s.agent_id()).expect("proposals");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].allocatable_json, r#"["tsmom-v1"]"#);
    assert_eq!(rows[0].status, "valid");
}

#[test]
fn a_tool_missing_from_the_config_is_not_offered_even_when_allowlisted() {
    let s = one_seed();
    s.mock.script(&[&reply(TSMOM_ONLY)]);

    propose_with(&s, &["tsmom-v1", "gpa-v1"]).expect("propose");

    let rows = s.store.proposals(&s.agent_id()).expect("proposals");
    assert_eq!(rows[0].allocatable_json, r#"["tsmom-v1"]"#);
}

#[test]
fn an_empty_allowlist_accepts_only_all_cash() {
    let s = one_seed();
    s.mock.script(&[&reply(TSMOM_ONLY)]);

    let refused = propose_with(&s, &[]).expect("propose");

    assert_eq!(refused.outcomes, vec![(1, "invalid".to_string())]);
    let rows = s.store.proposals(&s.agent_id()).expect("proposals");
    assert_eq!(rows[0].reason.as_deref(), Some("unknown_strategy"));
    assert_eq!(rows[0].allocatable_json, "[]");
    let user = first_user_message(&s);
    assert!(
        user.ends_with(&data_block(BlockLabel("allocatable"), "[]")),
        "{user}"
    );

    let s = one_seed();
    s.mock.script(&[&reply(ALL_CASH)]);
    let accepted = propose_with(&s, &[]).expect("propose");
    assert_eq!(accepted.outcomes, vec![(1, "valid".to_string())]);
}

#[test]
fn an_allowlist_holding_every_config_tool_offers_both_and_accepts_either() {
    let s = one_seed();
    s.mock.script(&[&reply(BENCHMARK_ONLY)]);
    assert_eq!(common::allowlist(), vec!["tsmom-v1", "bh-volscaled-v1"]);

    let report = s.propose(&empty_view).expect("propose");

    assert_eq!(report.outcomes, vec![(1, "valid".to_string())]);
    let rows = s.store.proposals(&s.agent_id()).expect("proposals");
    assert_eq!(
        rows[0].allocatable_json,
        r#"["bh-volscaled-v1","tsmom-v1"]"#
    );
}
