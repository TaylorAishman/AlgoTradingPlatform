//! R-752: `propose` executes tool calls in order up to the limit (D-156, D-273, D-275,
//! S157-X12; research-llm-agents-eval card; Arch 6.6, 6.9).

mod common;

use std::collections::BTreeMap;

use common::{empty_view, Setup};
use pt_agent::prompt::{data_block, BlockLabel};
use pt_agent::toolspec::definitions;
use pt_store::pit::{NewRecord, RecordKind};
use serde_json::{json, Value};

const RECORDS_ARGS: &str = r#"{"kind":"observation","days":5,"limit":10}"#;
const RECORDS_JSON: &str = r#"[{"available_at":"2024-02-29T15:00:00Z","entity":"VIXCLS","external_id":"o1","fields":{"date":"2024-02-29","value":"13.5"}}]"#;

/// A reply of the model that calls the tools `(id, name, arguments)` in order.
fn tool_reply(calls: &[(&str, &str, &str)]) -> String {
    let calls: Vec<Value> = calls
        .iter()
        .map(|(id, name, args)| {
            json!({"id": id, "type": "function", "function": {"name": name, "arguments": args}})
        })
        .collect();
    json!({"choices": [{"message": {"role": "assistant", "content": null, "tool_calls": calls}}],
        "usage": {"prompt_tokens": 0, "completion_tokens": 0}})
    .to_string()
}

fn one_seed_with_observation() -> Setup {
    let mut s = Setup::new();
    s.cfg.model.seeds = vec![1];
    let record = NewRecord {
        source: "fred".into(),
        kind: RecordKind::Observation,
        external_id: "o1".into(),
        entity: "VIXCLS".into(),
        published_at: None,
        received_at: common::at("2024-02-29T15:00:00Z"),
        payload_sha256: "p".into(),
        fields: BTreeMap::from([
            ("date".to_string(), "2024-02-29".to_string()),
            ("value".to_string(), "13.5".to_string()),
        ]),
    };
    s.store.put_records(&[record]).expect("record stored");
    s
}

fn bodies(s: &Setup) -> Vec<Value> {
    let requests = s.mock.requests();
    requests
        .iter()
        .map(|r| serde_json::from_str(r).expect("json"))
        .collect()
}

fn tool_message(id: &str, json: &str) -> Value {
    json!({"role": "tool", "tool_call_id": id, "content": data_block(BlockLabel("tool"), json)})
}

#[test]
fn a_records_call_then_a_final_reply_sends_the_result_and_stores_a_valid_proposal() {
    let s = one_seed_with_observation();
    s.mock
        .script(&[&tool_reply(&[("c1", "records", RECORDS_ARGS)])]);

    let report = s.propose(&empty_view).expect("propose");

    assert_eq!(report.outcomes, vec![(1, "valid".to_string())]);
    let sent = bodies(&s);
    assert_eq!(sent.len(), 2);
    for request in &sent {
        assert_eq!(request["tools"], definitions());
    }
    let first = sent[0]["messages"].as_array().expect("messages");
    let second = sent[1]["messages"].as_array().expect("messages");
    assert_eq!(second.len(), 4);
    assert_eq!(second[..2], first[..]);
    assert_eq!(
        second[2],
        json!({"role": "assistant", "content": null, "tool_calls": [
            {"id": "c1", "type": "function", "function": {"name": "records", "arguments": RECORDS_ARGS}}]})
    );
    assert_eq!(second[3], tool_message("c1", RECORDS_JSON));
    let id = s.agent_id();
    let calls = s.store.model_calls(&id).expect("calls");
    let turns: Vec<(u32, &str)> = calls.iter().map(|c| (c.turn, c.status.as_str())).collect();
    assert_eq!(turns, vec![(0, "ok"), (1, "ok")]);
    assert_eq!(calls[1].request_json, s.mock.requests()[1]);
    let proposals = s.store.proposals(&id).expect("proposals");
    assert_eq!(proposals.len(), 1);
    assert_eq!(proposals[0].status, "valid");
    assert_eq!(proposals[0].reason, None);
}

#[test]
fn refused_calls_get_error_tool_messages_in_call_order_and_the_seed_goes_on() {
    let s = one_seed_with_observation();
    s.mock.script(&[&tool_reply(&[
        ("c1", "bars", r#"{"symbol":"SPY","sessions":0}"#),
        ("c2", "submit_order", "{}"),
    ])]);

    let report = s.propose(&empty_view).expect("propose");

    assert_eq!(report.outcomes, vec![(1, "valid".to_string())]);
    let sent = bodies(&s);
    assert_eq!(sent.len(), 2);
    let second = sent[1]["messages"].as_array().expect("messages");
    assert_eq!(second.len(), 5);
    let refused = r#"{"error":"tool call refused: sessions must be an integer from 1 to 252"}"#;
    assert_eq!(
        second[3]["content"],
        format!("<<<DATA tool>>>\n{refused}\n<<<END tool>>>")
    );
    assert_eq!(second[3], tool_message("c1", refused));
    let unknown = r#"{"error":"tool call refused: unknown tool"}"#;
    assert_eq!(second[4], tool_message("c2", unknown));
    let id = s.agent_id();
    assert_eq!(s.store.model_calls(&id).expect("calls").len(), 2);
    assert_eq!(
        s.store.proposals(&id).expect("proposals")[0].status,
        "valid"
    );
}

#[test]
fn a_call_that_execute_fails_gets_the_display_text_of_its_error() {
    let s = one_seed_with_observation();
    // The record parses when the bundle is built and no longer when the tool reads it.
    s.store
        .execute_raw("DROP TRIGGER records_no_update")
        .expect("drop");
    s.store
        .execute_raw(
            "CREATE TRIGGER corrupt AFTER INSERT ON bundles BEGIN \
             UPDATE records SET fields_json = 'x'; END",
        )
        .expect("trigger");
    s.mock
        .script(&[&tool_reply(&[("c1", "records", RECORDS_ARGS)])]);

    let report = s.propose(&empty_view).expect("propose");

    assert_eq!(report.outcomes, vec![(1, "valid".to_string())]);
    let sent = bodies(&s);
    let content = sent[1]["messages"][3]["content"].as_str().expect("text");
    let inner = content
        .strip_prefix("<<<DATA tool>>>\n")
        .and_then(|c| c.strip_suffix("\n<<<END tool>>>"))
        .expect("a tool block");
    let error: Value = serde_json::from_str(inner).expect("json");
    let text = error["error"].as_str().expect("an error text");
    assert!(
        text.starts_with("store error: fields of record 1: "),
        "{text}"
    );
    assert_eq!(error.as_object().expect("an object").len(), 1);
}

#[test]
fn a_second_tool_reply_with_a_limit_of_one_ends_the_seed_with_tool_limit() {
    let mut s = one_seed_with_observation();
    s.cfg.agent.max_tool_calls = 1;
    let call = tool_reply(&[("c1", "records", RECORDS_ARGS)]);
    s.mock.script(&[&call, &call]);

    let report = s.propose(&empty_view).expect("propose");

    assert_eq!(report.outcomes, vec![(1, "error".to_string())]);
    assert_eq!(s.mock.requests().len(), 2);
    let id = s.agent_id();
    let calls = s.store.model_calls(&id).expect("calls");
    assert_eq!(calls.iter().map(|c| c.turn).collect::<Vec<_>>(), vec![0, 1]);
    let proposals = s.store.proposals(&id).expect("proposals");
    assert_eq!(proposals.len(), 1);
    assert_eq!(proposals[0].status, "error");
    assert_eq!(proposals[0].reason.as_deref(), Some("tool_limit"));
    assert_eq!(proposals[0].allocation_json, None);
}

#[test]
fn a_tool_reply_with_a_limit_of_zero_ends_the_seed_with_error_and_runs_no_tool() {
    run_batches(0, &[1], "error", 1);
}

/// Runs one seed with `limit` over `replies` of `n` records calls each; checks the outcome, the
/// one proposal row and the request count, and returns the messages of the last request.
fn run_batches(limit: u32, replies: &[usize], outcome: &str, requests: usize) -> Value {
    let mut s = one_seed_with_observation();
    s.cfg.agent.max_tool_calls = limit;
    let ids = ["c1", "c2", "c3"];
    let script: Vec<String> = replies
        .iter()
        .map(|&n| {
            tool_reply(
                &ids[..n]
                    .iter()
                    .map(|id| (*id, "records", RECORDS_ARGS))
                    .collect::<Vec<_>>(),
            )
        })
        .collect();
    s.mock
        .script(&script.iter().map(String::as_str).collect::<Vec<_>>());
    let report = s.propose(&empty_view).expect("propose");
    assert_eq!(report.outcomes, vec![(1, outcome.to_string())]);
    let id = s.agent_id();
    let calls = s.store.model_calls(&id).expect("calls");
    assert_eq!(calls.len(), requests);
    assert!(calls.iter().all(|c| c.status == "ok"));
    let proposals = s.store.proposals(&id).expect("proposals");
    assert_eq!(proposals.len(), 1);
    assert_eq!(proposals[0].status, outcome);
    let reason = (outcome == "error").then_some("tool_limit");
    assert_eq!(proposals[0].reason.as_deref(), reason);
    assert_eq!(proposals[0].allocation_json.is_none(), outcome == "error");
    let sent = bodies(&s);
    assert_eq!(sent.len(), requests);
    sent[requests - 1]["messages"].clone()
}

#[test]
fn a_reply_with_more_calls_than_the_limit_runs_none_of_them() {
    run_batches(1, &[3], "error", 1);
}

#[test]
fn a_second_batch_that_would_pass_the_limit_ends_the_seed_with_tool_limit() {
    let second = run_batches(3, &[2, 2], "error", 2);
    assert_eq!(second[3], tool_message("c1", RECORDS_JSON));
    assert_eq!(second[4], tool_message("c2", RECORDS_JSON));
}

#[test]
fn a_reply_with_exactly_the_limit_of_calls_runs_them_all() {
    let second = run_batches(2, &[2], "valid", 2);
    assert_eq!(second.as_array().expect("messages").len(), 5);
    assert_eq!(second[4], tool_message("c2", RECORDS_JSON));
}
