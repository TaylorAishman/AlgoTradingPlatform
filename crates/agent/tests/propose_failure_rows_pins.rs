//! R-1033: the `model_calls` row of a request that ends in a model error holds the request sent,
//! no response, zero token counts, `latency_ms` 0 and the turn of the failed request (D-342,
//! D-270; Arch 6.9 row "The row of a failed call").

mod common;

use common::{empty_view, Setup};
use pt_store::agent::{ModelCallRow, ProposalRow};
use serde_json::Value;

/// The tool reply of R-1033: a call of `records`, 3 prompt and 4 completion tokens.
const TOOL_REPLY: &str = r#"{"choices":[{"message":{"role":"assistant","content":null,"tool_calls":[{"id":"c1","type":"function","function":{"name":"records","arguments":"{\"kind\":\"observation\",\"days\":5,\"limit\":10}"}}]}}],"usage":{"prompt_tokens":3,"completion_tokens":4}}"#;

fn one_seed() -> Setup {
    let mut s = Setup::new();
    s.cfg.model.seeds = vec![1];
    s
}

/// Runs `propose` and returns its outcomes with the rows of the seed, ordered by turn.
fn run(s: &Setup) -> (Vec<(i64, String)>, Vec<ModelCallRow>, Vec<ProposalRow>) {
    let report = s.propose(&empty_view).expect("propose returns Ok");
    let mut calls = s.store.model_calls(&s.agent_id()).expect("calls");
    calls.sort_by_key(|c| c.turn);
    let proposals = s.store.proposals(&s.agent_id()).expect("proposals");
    (report.outcomes, calls, proposals)
}

fn assert_failed_row(row: &ModelCallRow, turn: u32, status: &str) {
    assert_eq!(row.seed, 1);
    assert_eq!(row.turn, turn);
    assert_eq!(row.status, status);
    assert_eq!(row.response_json, None);
    assert_eq!(row.prompt_tokens, 0);
    assert_eq!(row.completion_tokens, 0);
    assert_eq!(row.latency_ms, 0);
}

fn assert_answered_turn_zero(row: &ModelCallRow) {
    assert_eq!(row.seed, 1);
    assert_eq!(row.turn, 0);
    assert_eq!(row.status, "ok");
    assert_eq!(row.response_json.as_deref(), Some(TOOL_REPLY));
    assert_eq!(row.prompt_tokens, 3);
    assert_eq!(row.completion_tokens, 4);
}

fn assert_error_proposal(proposals: &[ProposalRow], reason: &str) {
    assert_eq!(proposals.len(), 1);
    assert_eq!(proposals[0].seed, 1);
    assert_eq!(proposals[0].status, "error");
    assert_eq!(proposals[0].reason.as_deref(), Some(reason));
    assert_eq!(proposals[0].allocation_json, None);
}

#[test]
fn a_status_500_after_a_tool_reply_stores_a_failed_row_at_turn_1() {
    let s = one_seed();
    s.mock.reply_next(200, TOOL_REPLY);
    s.mock.reply_next(500, "{}");

    let (outcomes, calls, proposals) = run(&s);

    assert_eq!(outcomes, vec![(1, "error".to_string())]);
    assert_eq!(calls.len(), 2);
    assert_answered_turn_zero(&calls[0]);
    assert_failed_row(&calls[1], 1, "http_error");
    let requests = s.mock.requests();
    assert_eq!(requests.len(), 2);
    let sent: Value = serde_json::from_str(&requests[1]).expect("a request body");
    let stored: Value =
        serde_json::from_str(&calls[1].request_json).expect("a stored request body");
    assert_eq!(stored, sent);
    assert_eq!(sent["messages"].as_array().expect("messages").len(), 4);
    assert_error_proposal(&proposals, "http_500");
}

#[test]
fn a_body_that_is_no_chat_reply_after_a_tool_reply_is_stored_as_malformed_without_the_body() {
    let s = one_seed();
    s.mock.reply_next(200, TOOL_REPLY);
    s.mock.reply_next(200, "this is not a chat reply");

    let (outcomes, calls, proposals) = run(&s);

    assert_eq!(outcomes, vec![(1, "error".to_string())]);
    assert_eq!(calls.len(), 2);
    assert_answered_turn_zero(&calls[0]);
    assert_failed_row(&calls[1], 1, "malformed");
    assert_error_proposal(&proposals, "malformed");
}

#[test]
fn a_status_404_at_the_first_request_stores_one_failed_row_at_turn_0() {
    let s = one_seed();
    s.mock.reply_next(404, "{\"error\":\"x\"}");

    let (outcomes, calls, proposals) = run(&s);

    assert_eq!(outcomes, vec![(1, "error".to_string())]);
    assert_eq!(calls.len(), 1);
    assert_failed_row(&calls[0], 0, "http_error");
    let requests = s.mock.requests();
    assert_eq!(requests.len(), 1);
    let sent: Value = serde_json::from_str(&requests[0]).expect("a request body");
    let stored: Value =
        serde_json::from_str(&calls[0].request_json).expect("a stored request body");
    assert_eq!(stored, sent);
    assert_error_proposal(&proposals, "http_404");
}
