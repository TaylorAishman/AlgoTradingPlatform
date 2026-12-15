//! R-972: `propose` answers a tool reply with the messages of Arch 6.9, counts every call toward
//! the hard cap and ends a seed at the cap as `error`, `tool_limit` while the next seed runs
//! (D-281, D-282, D-156, S157-X12; research-llm-agents-eval card).

mod common;

use common::{empty_view, Setup};
use pt_agent::prompt::{data_block, BlockLabel};
use pt_agent::toolspec::definitions;
use serde_json::{json, Value};

const RECORDS_ARGS: &str = r#"{"kind":"observation","days":5,"limit":10}"#;

/// A reply of Arch 6.7 with `content` and the calls `(id, name, arguments)` in order.
fn reply(content: Option<&str>, calls: &[(&str, &str, &str)]) -> String {
    let calls: Vec<Value> = calls
        .iter()
        .map(|(id, name, args)| {
            json!({"id": id, "type": "function", "function": {"name": name, "arguments": args}})
        })
        .collect();
    json!({"choices": [{"message": {"role": "assistant", "content": content, "tool_calls": calls}}],
        "usage": {"prompt_tokens": 0, "completion_tokens": 0}})
    .to_string()
}

fn records_reply(id: &str) -> String {
    reply(None, &[(id, "records", RECORDS_ARGS)])
}

fn setup(seeds: &[u64], limit: u32) -> Setup {
    let mut s = Setup::new();
    s.cfg.model.seeds = seeds.to_vec();
    s.cfg.agent.max_tool_calls = limit;
    s
}

fn script(s: &Setup, replies: &[String]) {
    s.mock
        .script(&replies.iter().map(String::as_str).collect::<Vec<_>>());
}

fn bodies(s: &Setup) -> Vec<Value> {
    s.mock
        .requests()
        .iter()
        .map(|r| serde_json::from_str(r).expect("json"))
        .collect()
}

fn tool_block(json: &str) -> String {
    data_block(BlockLabel("tool"), json)
}

fn tool_message(id: &str, json: &str) -> Value {
    json!({"role": "tool", "tool_call_id": id, "content": tool_block(json)})
}

#[test]
fn a_seed_ended_at_the_cap_does_not_stop_the_next_seed() {
    let s = setup(&[1, 2], 1);
    let second = records_reply("c2");
    script(&s, &[records_reply("c1"), second.clone()]);

    let report = s.propose(&empty_view).expect("propose");

    assert_eq!(
        report.outcomes,
        vec![(1, "error".to_string()), (2, "valid".to_string())]
    );
    let sent = bodies(&s);
    assert_eq!(sent.len(), 3);
    assert!(sent.iter().all(|b| b["tools"] == definitions()));
    let seeds: Vec<&Value> = sent.iter().map(|b| &b["seed"]).collect();
    assert_eq!(seeds, vec![&json!(1), &json!(1), &json!(2)]);
    assert_eq!(sent[2]["messages"].as_array().expect("messages").len(), 2);
    let id = s.agent_id();
    let calls = s.store.model_calls(&id).expect("calls");
    let rows: Vec<(i64, u32, &str)> = calls
        .iter()
        .map(|c| (c.seed, c.turn, c.status.as_str()))
        .collect();
    assert_eq!(rows, vec![(1, 0, "ok"), (1, 1, "ok"), (2, 0, "ok")]);
    assert_eq!(calls[1].response_json.as_deref(), Some(second.as_str()));
    let proposals = s.store.proposals(&id).expect("proposals");
    assert_eq!(proposals.len(), 2);
    assert_eq!(proposals[0].seed, 1);
    assert_eq!(proposals[0].status, "error");
    assert_eq!(proposals[0].reason.as_deref(), Some("tool_limit"));
    assert_eq!(proposals[0].allocation_json, None);
    assert_eq!(proposals[1].seed, 2);
    assert_eq!(proposals[1].status, "valid");
    assert_eq!(proposals[1].reason, None);
    assert_eq!(proposals[0].bundle_sha256, proposals[1].bundle_sha256);
    assert_eq!(proposals[0].allocatable_json, proposals[1].allocatable_json);
}

#[test]
fn a_limit_of_zero_ends_the_seed_with_tool_limit_after_one_request() {
    let s = setup(&[1], 0);
    script(&s, &[records_reply("c1")]);

    let report = s.propose(&empty_view).expect("propose");

    assert_eq!(report.outcomes, vec![(1, "error".to_string())]);
    assert_eq!(s.mock.requests().len(), 1);
    let id = s.agent_id();
    let proposals = s.store.proposals(&id).expect("proposals");
    assert_eq!(proposals.len(), 1);
    assert_eq!(proposals[0].status, "error");
    assert_eq!(proposals[0].reason.as_deref(), Some("tool_limit"));
    assert_eq!(proposals[0].allocation_json, None);
    let calls = s.store.model_calls(&id).expect("calls");
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].status, "ok");
}

#[test]
fn content_beside_calls_an_id_with_a_space_and_spaced_arguments_are_sent_back_as_scripted() {
    let s = setup(&[1], 5);
    let spaced = r#"{"kind": "observation", "days": 5, "limit": 10}"#;
    script(
        &s,
        &[reply(
            Some("thinking"),
            &[("x 1", "records", spaced), ("x 1", "submit_order", "{}")],
        )],
    );

    let report = s.propose(&empty_view).expect("propose");

    assert_eq!(report.outcomes, vec![(1, "valid".to_string())]);
    let sent = bodies(&s);
    assert_eq!(sent.len(), 2);
    let first = sent[0]["messages"].as_array().expect("messages");
    let second = sent[1]["messages"].as_array().expect("messages");
    assert_eq!(second.len(), 5);
    assert_eq!(second[..2], first[..]);
    assert_eq!(
        second[2],
        json!({"role": "assistant", "content": "thinking", "tool_calls": [
            {"id": "x 1", "type": "function", "function": {"name": "records", "arguments": spaced}},
            {"id": "x 1", "type": "function", "function": {"name": "submit_order", "arguments": "{}"}}]})
    );
    assert_eq!(second[3]["role"], "tool");
    assert_eq!(second[3]["tool_call_id"], "x 1");
    assert_eq!(
        second[4],
        tool_message("x 1", r#"{"error":"tool call refused: unknown tool"}"#)
    );
}

#[test]
fn the_risk_free_symbol_and_a_zero_window_are_refused_in_call_order() {
    let s = setup(&[1], 5);
    script(
        &s,
        &[reply(
            None,
            &[
                ("c1", "bars", r#"{"symbol":"BIL","sessions":5}"#),
                ("c2", "bars", r#"{"symbol":"TLT","sessions":0}"#),
            ],
        )],
    );

    let report = s.propose(&empty_view).expect("propose");

    assert_eq!(report.outcomes, vec![(1, "valid".to_string())]);
    let sent = bodies(&s);
    let second = sent[1]["messages"].as_array().expect("messages");
    assert_eq!(second.len(), 5);
    assert_eq!(
        second[3],
        tool_message(
            "c1",
            r#"{"error":"tool call refused: symbol is not in the universe"}"#
        )
    );
    assert_eq!(
        second[4],
        tool_message(
            "c2",
            r#"{"error":"tool call refused: sessions must be an integer from 1 to 252"}"#
        )
    );
}

#[test]
fn refused_calls_count_toward_the_cap_so_a_third_call_ends_the_seed() {
    let s = setup(&[1], 2);
    let refused = reply(
        None,
        &[("c1", "submit_order", "{}"), ("c2", "submit_order", "{}")],
    );
    script(&s, &[refused, records_reply("c3")]);

    let report = s.propose(&empty_view).expect("propose");

    assert_eq!(report.outcomes, vec![(1, "error".to_string())]);
    let sent = bodies(&s);
    assert_eq!(sent.len(), 2);
    assert_eq!(sent[1]["messages"].as_array().expect("messages").len(), 5);
    let id = s.agent_id();
    let proposals = s.store.proposals(&id).expect("proposals");
    assert_eq!(proposals[0].status, "error");
    assert_eq!(proposals[0].reason.as_deref(), Some("tool_limit"));
}

#[test]
fn a_reply_of_three_refused_calls_above_a_limit_of_two_runs_none_and_sends_no_more() {
    let s = setup(&[1], 2);
    script(
        &s,
        &[reply(
            None,
            &[
                ("c1", "submit_order", "{}"),
                ("c2", "submit_order", "{}"),
                ("c3", "submit_order", "{}"),
            ],
        )],
    );

    let report = s.propose(&empty_view).expect("propose");

    assert_eq!(report.outcomes, vec![(1, "error".to_string())]);
    assert_eq!(s.mock.requests().len(), 1);
    let id = s.agent_id();
    let proposals = s.store.proposals(&id).expect("proposals");
    assert_eq!(proposals[0].reason.as_deref(), Some("tool_limit"));
    assert_eq!(proposals[0].allocation_json, None);
}
