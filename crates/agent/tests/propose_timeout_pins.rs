//! R-1032: `propose` records a model request that times out as a `model_calls` row of status
//! `timeout` and a proposal `error` with the reason `timeout`, returns `Ok` and runs the next
//! seed (D-342, D-157). Tier T3: the stall is real time, so the test is `#[ignore]` and holds no
//! sleep, no `.elapsed()` and no bound in time.

mod common;

use std::time::Duration;

use common::Setup;
use pt_model::client::ModelClient;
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

#[test]
#[ignore = "tier T3: a client timeout of 2 s against a stall of 10 s"]
fn a_stalled_reply_is_stored_as_a_timeout_error_and_the_next_seed_runs() {
    let mut s = Setup::new();
    s.client = ModelClient::new(
        &s.cfg.model.endpoint,
        &s.cfg.model.path,
        Duration::from_secs(2),
    )
    .expect("a loopback client");
    s.mock.script(&[&reply(VALID_60), &reply(VALID_60)]);
    s.mock.stall_next(10_000);

    let report = s.propose(&common::empty_view).expect("propose returns Ok");

    assert_eq!(
        report.outcomes,
        vec![(1, "error".to_string()), (2, "valid".to_string())]
    );
    assert_eq!(s.mock.requests().len(), 2);

    let calls: Vec<ModelCallRow> = s.store.model_calls(&s.agent_id()).expect("calls");
    assert_eq!(calls.len(), 2);
    let stalled = calls.iter().find(|c| c.seed == 1).expect("a seed 1 call");
    assert_eq!(stalled.turn, 0);
    assert_eq!(stalled.status, "timeout");
    assert_eq!(stalled.response_json, None);
    assert_eq!(stalled.prompt_tokens, 0);
    assert_eq!(stalled.completion_tokens, 0);
    assert_eq!(stalled.latency_ms, 0);
    let next = calls.iter().find(|c| c.seed == 2).expect("a seed 2 call");
    assert_eq!(next.status, "ok");

    let proposals: Vec<ProposalRow> = s.store.proposals(&s.agent_id()).expect("proposals");
    assert_eq!(proposals.len(), 2);
    let failed = proposals
        .iter()
        .find(|p| p.seed == 1)
        .expect("a seed 1 row");
    assert_eq!(failed.status, "error");
    assert_eq!(failed.reason.as_deref(), Some("timeout"));
    assert_eq!(failed.allocation_json, None);
    let valid = proposals
        .iter()
        .find(|p| p.seed == 2)
        .expect("a seed 2 row");
    assert_eq!(valid.status, "valid");
}
