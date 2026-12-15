//! R-1030: `propose` records a model request that fails in transport as a `model_calls` row of
//! status `http_error` and a proposal `error` with the reason `transport`, returns `Ok` and runs
//! the next seed (D-340, D-157, S154-X27; `decisions.md` Q-R44).

mod common;

use std::net::TcpListener;
use std::time::Duration;

use common::{at, session, Setup};
use pt_agent::error::AgentError;
use pt_agent::run::{propose, ProposeReport};
use pt_core::clock::FixedClock;
use pt_model::client::ModelClient;
use pt_store::agent::{ModelCallRow, ProposalRow};
use serde_json::{json, Value};

const VALID_60: &str = r#"{"allocation":{"tsmom-v1":"0.6"},"cash":"0.4"}"#;

fn reply(content: &str) -> String {
    json!({
        "choices": [{"message": {"role": "assistant", "content": content}}],
        "usage": {"prompt_tokens": 0, "completion_tokens": 0}
    })
    .to_string()
}

/// A client on a port that was bound and then released, so connecting is refused.
fn closed_client(s: &Setup) -> ModelClient {
    let port = TcpListener::bind("127.0.0.1:0")
        .expect("bind")
        .local_addr()
        .expect("addr")
        .port();
    ModelClient::new(
        &format!("http://127.0.0.1:{port}"),
        &s.cfg.model.path,
        Duration::from_secs(5),
    )
    .expect("a loopback client")
}

fn run(
    s: &Setup,
    client: &ModelClient,
    day: &str,
    clock: &FixedClock,
) -> Result<ProposeReport, AgentError> {
    propose(
        &s.store,
        &s.cfg,
        client,
        &common::empty_view,
        &common::allowlist(),
        day.parse().expect("a date"),
        clock,
    )
}

fn outcomes(report: &ProposeReport) -> Vec<(i64, String)> {
    report.outcomes.clone()
}

fn expected_errors() -> Vec<(i64, String)> {
    vec![(1, "error".to_string()), (2, "error".to_string())]
}

fn calls(s: &Setup) -> Vec<ModelCallRow> {
    let mut rows = s.store.model_calls(&s.agent_id()).expect("calls");
    rows.sort_by_key(|c| (c.session, c.seed, c.turn));
    rows
}

fn proposals(s: &Setup) -> Vec<ProposalRow> {
    let mut rows = s.store.proposals(&s.agent_id()).expect("proposals");
    rows.sort_by_key(|p| (p.session, p.seed));
    rows
}

#[test]
fn a_closed_port_is_recorded_for_every_seed_and_propose_returns_ok() {
    let s = Setup::new();
    let closed = closed_client(&s);

    let report = run(&s, &closed, "2024-03-01", &s.clock)
        .expect("a transport failure is recorded, not returned");

    assert_eq!(outcomes(&report), expected_errors());
    let bundles = s.store.bundles(Some(&s.agent_id())).expect("bundles");
    assert_eq!(bundles.len(), 1);
    let hash = &bundles[0].sha256;
    let logged = calls(&s);
    assert_eq!(logged.len(), 2);
    for (row, seed) in logged.iter().zip([1_i64, 2]) {
        assert_eq!(row.seed, seed);
        assert_eq!(row.session, session());
        assert_eq!(row.turn, 0);
        assert_eq!(row.status, "http_error");
        assert_eq!(row.response_json, None);
        assert_eq!(row.prompt_tokens, 0);
        assert_eq!(row.completion_tokens, 0);
        assert_eq!(row.latency_ms, 0);
        assert_eq!(&row.bundle_sha256, hash);
        let request: Value = serde_json::from_str(&row.request_json).expect("a JSON request");
        assert_eq!(request["seed"], json!(seed));
        assert_eq!(request["messages"].as_array().map(Vec::len), Some(2));
    }
    let stored = proposals(&s);
    assert_eq!(stored.len(), 2);
    for (row, seed) in stored.iter().zip([1_i64, 2]) {
        assert_eq!(row.seed, seed);
        assert_eq!(row.status, "error");
        assert_eq!(row.reason.as_deref(), Some("transport"));
        assert_eq!(row.allocation_json, None);
        assert_eq!(row.allocatable_json, r#"["bh-volscaled-v1","tsmom-v1"]"#);
        assert_eq!(&row.bundle_sha256, hash);
    }
}

#[test]
fn a_second_run_after_a_transport_failure_sends_nothing_and_stores_nothing_more() {
    let s = Setup::new();
    let closed = closed_client(&s);
    run(&s, &closed, "2024-03-01", &s.clock).expect("first run is Ok");
    let (bundles, logged, stored) = (
        s.store.bundles(Some(&s.agent_id())).expect("bundles"),
        calls(&s),
        proposals(&s),
    );

    let report = s
        .propose(&common::empty_view)
        .expect("the second run is Ok");

    assert_eq!(outcomes(&report), expected_errors());
    assert_eq!(s.mock.requests(), Vec::<String>::new());
    assert_eq!(s.store.bundles(Some(&s.agent_id())).expect("b"), bundles);
    assert_eq!(calls(&s), logged);
    assert_eq!(proposals(&s), stored);
}

#[test]
fn a_transport_failure_after_a_valid_session_keeps_the_earlier_effective_allocation() {
    let s = Setup::new();
    s.mock.script(&[&reply(VALID_60), &reply(VALID_60)]);
    let first = run(&s, &s.client, "2024-03-01", &s.clock).expect("first");
    assert_eq!(
        outcomes(&first),
        vec![(1, "valid".to_string()), (2, "valid".to_string())]
    );
    let closed = closed_client(&s);

    let report = run(
        &s,
        &closed,
        "2024-03-04",
        &FixedClock(at("2024-03-04T22:30:00Z")),
    )
    .expect("a transport failure is recorded, not returned");

    assert_eq!(outcomes(&report), expected_errors());
    let effective = s
        .store
        .effective_allocation(&s.agent_id(), 1, "2024-03-04".parse().expect("a date"))
        .expect("read")
        .expect("a valid row");
    assert_eq!(effective.session, session());
    assert_eq!(effective.status, "valid");
    assert_eq!(
        effective.allocation_json.as_deref(),
        Some(r#"{"allocation":{"bh-volscaled-v1":"0","tsmom-v1":"0.6"},"cash":"0.4"}"#)
    );
}
