//! R-753: `propose` records an invalid output or a model failure as a proposal row, returns `Ok`
//! and leaves the effective allocation (D-157, S154-X27; Arch 6.9; D-270 for `latency_ms` 0).

mod common;

use common::{at, session, Setup};
use pt_agent::run::{propose, ProposeReport};
use pt_core::clock::FixedClock;
use pt_store::agent::{ModelCallRow, ProposalRow};
use serde_json::json;

const VALID_60: &str = r#"{"allocation":{"tsmom-v1":"0.6"},"cash":"0.4"}"#;

fn reply(content: &str) -> String {
    json!({
        "choices": [{"message": {"role": "assistant", "content": content}}],
        "usage": {"prompt_tokens": 0, "completion_tokens": 0}
    })
    .to_string()
}

fn day(text: &str) -> chrono::NaiveDate {
    text.parse().expect("a date")
}

/// A valid 60% `tsmom-v1` proposal of both seeds on 2024-03-01; returns the stored seed-1 row.
fn first_valid(s: &Setup) -> ProposalRow {
    s.mock.script(&[&reply(VALID_60), &reply(VALID_60)]);
    let report = s.propose(&common::empty_view).expect("first propose");
    assert_eq!(
        report.outcomes,
        vec![(1, "valid".to_string()), (2, "valid".to_string())]
    );
    let row = s
        .store
        .effective_allocation(&s.agent_id(), 1, session())
        .expect("read")
        .expect("a valid row");
    assert_eq!(row.session, session());
    assert_eq!(
        row.allocation_json.as_deref(),
        Some(r#"{"allocation":{"bh-volscaled-v1":"0","tsmom-v1":"0.6"},"cash":"0.4"}"#)
    );
    row
}

/// A second `propose` on 2024-03-04 after the mock was queued with the failure.
fn second_day(s: &Setup) -> ProposeReport {
    let clock = FixedClock(at("2024-03-04T22:30:00Z"));
    propose(
        &s.store,
        &s.cfg,
        &s.client,
        &common::empty_view,
        &common::allowlist(),
        day("2024-03-04"),
        &clock,
    )
    .expect("propose returns Ok")
}

fn proposal(s: &Setup, seed: i64, date: &str) -> ProposalRow {
    let rows: Vec<ProposalRow> = s
        .store
        .proposals(&s.agent_id())
        .expect("proposals")
        .into_iter()
        .filter(|p| p.seed == seed && p.session == day(date))
        .collect();
    assert_eq!(rows.len(), 1);
    rows[0].clone()
}

fn call(s: &Setup, seed: i64, date: &str) -> ModelCallRow {
    let rows: Vec<ModelCallRow> = s
        .store
        .model_calls(&s.agent_id())
        .expect("calls")
        .into_iter()
        .filter(|c| c.seed == seed && c.session == day(date))
        .collect();
    assert_eq!(rows.len(), 1);
    rows[0].clone()
}

fn assert_effective_unchanged(s: &Setup, first: &ProposalRow) {
    let now = s
        .store
        .effective_allocation(&s.agent_id(), 1, day("2024-03-04"))
        .expect("read");
    assert_eq!(now.as_ref(), Some(first));
}

#[test]
fn a_final_reply_that_is_not_json_is_stored_invalid_and_keeps_the_effective_allocation() {
    let s = Setup::new();
    let first = first_valid(&s);
    s.mock.script(&[&reply("buy SPY")]);

    let report = second_day(&s);

    assert_eq!(
        report.outcomes,
        vec![(1, "invalid".to_string()), (2, "valid".to_string())]
    );
    let row = proposal(&s, 1, "2024-03-04");
    assert_eq!(row.status, "invalid");
    assert_eq!(row.reason.as_deref(), Some("not_json"));
    assert_eq!(row.allocation_json, None);
    assert_eq!(call(&s, 1, "2024-03-04").status, "ok");
    assert_effective_unchanged(&s, &first);
    assert_eq!(proposal(&s, 2, "2024-03-04").status, "valid");
}

#[test]
fn an_http_500_is_stored_error_http_500_with_an_http_error_call_and_keeps_the_allocation() {
    let s = Setup::new();
    let first = first_valid(&s);
    s.mock.reply_next(500, "{}");

    let report = second_day(&s);

    assert_eq!(
        report.outcomes,
        vec![(1, "error".to_string()), (2, "valid".to_string())]
    );
    let row = proposal(&s, 1, "2024-03-04");
    assert_eq!(row.status, "error");
    assert_eq!(row.reason.as_deref(), Some("http_500"));
    assert_eq!(row.allocation_json, None);
    let logged = call(&s, 1, "2024-03-04");
    assert_eq!(logged.status, "http_error");
    assert_eq!(logged.turn, 0);
    assert_eq!(logged.latency_ms, 0);
    assert_eq!(logged.request_json, s.mock.requests()[2]);
    assert_eq!(call(&s, 2, "2024-03-04").status, "ok");
    assert_effective_unchanged(&s, &first);
}

#[test]
fn a_malformed_reply_is_stored_error_malformed_with_a_malformed_call_and_keeps_the_allocation() {
    let s = Setup::new();
    let first = first_valid(&s);
    s.mock.reply_next(200, "this is not a chat reply");

    let report = second_day(&s);

    assert_eq!(
        report.outcomes,
        vec![(1, "error".to_string()), (2, "valid".to_string())]
    );
    let row = proposal(&s, 1, "2024-03-04");
    assert_eq!(row.status, "error");
    assert_eq!(row.reason.as_deref(), Some("malformed"));
    assert_eq!(row.allocation_json, None);
    let logged = call(&s, 1, "2024-03-04");
    assert_eq!(logged.status, "malformed");
    assert_eq!(logged.latency_ms, 0);
    assert_effective_unchanged(&s, &first);
}
