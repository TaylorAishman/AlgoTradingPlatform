//! R-858 (D-131, S2-R33): `trader agent doctor` tests the configured server against Arch 6.7.

mod common;

use common::agent::setup;
use common::{stderr, stdout};
use serde_json::Value;

/// A 200 body whose message asks for one tool call.
const TOOL_REPLY: &str = r#"{"choices":[{"message":{"role":"assistant","content":null,"tool_calls":[{"id":"c1","type":"function","function":{"name":"universe","arguments":"{}"}}]}}],"usage":{"prompt_tokens":1,"completion_tokens":1}}"#;
/// A 200 body whose message is a final text reply.
const FINAL_REPLY: &str = r#"{"choices":[{"message":{"role":"assistant","content":"done"}}],"usage":{"prompt_tokens":1,"completion_tokens":1}}"#;

fn model_with(endpoint: &str) -> String {
    format!(
        "endpoint = \"{endpoint}\"\nname = \"m\"\nweights_sha256 = \"{}\"\ntraining_cutoff = \"2024-01-31\"\ntemperature = 0.7\nseeds = [1, 2]\nmax_tokens = 512\n",
        "a".repeat(64)
    )
}

#[test]
fn doctor_prints_ok_and_sends_one_tool_definition_and_a_seed() {
    // R-858: a tool reply then a final reply; the first request holds one tool definition and `seed`.
    let e = setup("ingest", true, None);
    e.mock.script(&[TOOL_REPLY, FINAL_REPLY]);
    let out = e.trader(&["agent", "doctor"]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert_eq!(stdout(&out), "ok\n");
    assert_eq!(stderr(&out), "");
    let first: Value = serde_json::from_str(&e.mock.requests()[0]).unwrap();
    let tools = first["tools"].as_array().expect("tools array");
    assert_eq!(tools.len(), 1);
    let offered = pt_agent::toolspec::definitions();
    assert!(
        offered.as_array().unwrap().contains(&tools[0]),
        "{}",
        tools[0]
    );
    assert!(first["seed"].is_i64(), "{first}");
}

#[test]
fn doctor_reports_a_reply_that_is_not_json_as_malformed() {
    // R-858: the first reply is not JSON.
    let e = setup("ingest", true, None);
    e.mock.script(&["not json"]);
    let out = e.trader(&["agent", "doctor"]);
    assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
    assert_eq!(stdout(&out), "malformed reply\n");
    assert_eq!(e.mock.requests().len(), 1);
}

#[test]
fn doctor_refuses_an_endpoint_that_is_not_loopback_and_sends_nothing() {
    // R-858: a non-loopback endpoint; the mock of this env records nothing.
    let e = setup("ingest", true, Some(&model_with("https://api.example.com")));
    let out = e.trader(&["agent", "doctor"]);
    assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
    assert_eq!(stdout(&out), "endpoint not allowed\n");
    assert_eq!(e.mock.requests(), Vec::<String>::new());
}
