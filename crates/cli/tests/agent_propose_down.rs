//! R-1041 (D-340, D-283): `trader agent propose` against a model server that cannot be reached
//! prints one `error` line per seed, exits 1, logs nothing, and records every seed once.

mod common;

use std::net::TcpListener;

use common::agent::{setup, AgentEnv};
use common::{stderr, stdout};
use pt_store::db::Store;

const SESSION: &str = "2024-03-01";

/// A `[model]` body whose endpoint is a closed loopback port.
fn closed_port_model() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    drop(listener);
    format!(
        "endpoint = \"http://127.0.0.1:{port}\"\nname = \"m\"\nweights_sha256 = \"{}\"\ntraining_cutoff = \"2024-01-31\"\ntemperature = 0.7\nseeds = [1, 2]\nmax_tokens = 512\n",
        "a".repeat(64)
    )
}

fn propose(e: &AgentEnv) -> std::process::Output {
    e.trader(&["agent", "propose", "--session", SESSION])
}

/// The one stored agent ID, after checking its shape: `agent-` and 16 lower-case hex digits.
fn stored_id(e: &AgentEnv) -> String {
    let bundles = Store::open(&e.db).unwrap().bundles(None).unwrap();
    assert_eq!(bundles.len(), 1);
    let id = bundles[0].agent_id.clone();
    let hex = id.strip_prefix("agent-").expect("agent- prefix");
    assert!(hex.len() == 16 && hex.chars().all(|c| matches!(c, '0'..='9' | 'a'..='f')));
    id
}

/// Asserts exit 1, the two `error` lines, an empty standard error and the three row counts.
fn assert_recorded(e: &AgentEnv, out: &std::process::Output) {
    assert_eq!(out.status.code(), Some(1), "{}", stderr(out));
    let id = stored_id(e);
    assert_eq!(
        stdout(out),
        format!("proposal {id} {SESSION} seed=1 error\nproposal {id} {SESSION} seed=2 error\n")
    );
    assert_eq!(stderr(out), "");
    let store = Store::open(&e.db).unwrap();
    assert_eq!(store.bundles(None).unwrap().len(), 1);
    let calls = store.model_calls(&id).unwrap();
    let call_rows: Vec<(i64, String)> = calls.iter().map(|c| (c.seed, c.status.clone())).collect();
    assert_eq!(
        call_rows,
        [(1, "http_error".to_string()), (2, "http_error".to_string())]
    );
    let proposals = store.proposals(&id).unwrap();
    let rows: Vec<(i64, String, Option<String>)> = proposals
        .iter()
        .map(|p| (p.seed, p.status.clone(), p.reason.clone()))
        .collect();
    assert_eq!(
        rows,
        [
            (1, "error".to_string(), Some("transport".to_string())),
            (2, "error".to_string(), Some("transport".to_string()))
        ]
    );
}

#[test]
fn propose_to_a_closed_port_prints_an_error_line_per_seed_and_records_both() {
    // R-1041 (1), D-340
    let e = setup("dry_run", true, Some(&closed_port_model()));
    let out = propose(&e);
    assert_recorded(&e, &out);
    assert!(e.mock.requests().is_empty());
}

#[test]
fn propose_again_to_a_closed_port_prints_the_same_lines_and_adds_no_row() {
    // R-1041 (2), D-340: the seeds are recorded, so nothing is sent a second time.
    let e = setup("dry_run", true, Some(&closed_port_model()));
    let first = propose(&e);
    assert_recorded(&e, &first);
    let second = propose(&e);
    assert_recorded(&e, &second);
    assert_eq!(stdout(&second), stdout(&first));
    assert!(e.mock.requests().is_empty());
}
