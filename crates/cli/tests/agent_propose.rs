//! R-859 (D-125, D-157): `trader agent propose --session <date>` records the proposals of one
//! session and prints one line per seed.

mod common;

use common::agent::{setup, AgentEnv};
use common::{stderr, stdout};
use pt_store::db::Store;

fn propose(e: &AgentEnv, session: &str) -> std::process::Output {
    e.trader(&["agent", "propose", "--session", session])
}

/// The agent ID the store holds, after checking its shape.
fn stored_id(e: &AgentEnv) -> String {
    let bundles = Store::open(&e.db).unwrap().bundles(None).unwrap();
    assert_eq!(bundles.len(), 1);
    let id = bundles[0].agent_id.clone();
    let hex = id.strip_prefix("agent-").expect("agent- prefix");
    assert!(hex.len() == 16 && hex.chars().all(|c| matches!(c, '0'..='9' | 'a'..='f')));
    id
}

fn lines(id: &str, status: [&str; 2]) -> String {
    let [a, b] = status;
    format!("proposal {id} 2024-03-01 seed=1 {a}\nproposal {id} 2024-03-01 seed=2 {b}\n")
}

fn statuses(e: &AgentEnv, id: &str) -> Vec<(i64, String)> {
    let rows = Store::open(&e.db).unwrap().proposals(id).unwrap();
    rows.iter().map(|p| (p.seed, p.status.clone())).collect()
}

#[test]
fn propose_prints_a_valid_line_per_seed_and_exits_zero() {
    // R-859
    let e = setup("dry_run", true, None);
    let out = propose(&e, "2024-03-01");
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    let id = stored_id(&e);
    assert_eq!(stdout(&out), lines(&id, ["valid", "valid"]));
    assert_eq!(
        statuses(&e, &id),
        [(1, "valid".to_string()), (2, "valid".to_string())]
    );
    let calls = Store::open(&e.db).unwrap().model_calls(&id).unwrap();
    assert_eq!(calls.len(), 2);
    assert_eq!(e.mock.requests().len(), 2);
}

#[test]
fn propose_in_stage_ingest_exits_four_and_sends_nothing() {
    // R-859 edge row M
    let e = setup("ingest", true, None);
    let out = propose(&e, "2024-03-01");
    assert_eq!(out.status.code(), Some(4), "{}", stderr(&out));
    assert_eq!(stdout(&out), "");
    assert!(e.mock.requests().is_empty());
    assert!(Store::open(&e.db)
        .unwrap()
        .bundles(None)
        .unwrap()
        .is_empty());
}

#[test]
fn propose_with_the_agent_disabled_exits_one_and_sends_nothing() {
    // R-859
    let e = setup("dry_run", false, None);
    let out = propose(&e, "2024-03-01");
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(stdout(&out), "");
    assert!(
        stderr(&out).contains("agent is not enabled"),
        "{}",
        stderr(&out)
    );
    assert!(e.mock.requests().is_empty());
}

#[test]
fn propose_refuses_a_date_that_is_no_session_or_not_complete() {
    // R-859 edge rows I and T: Saturday 2024-03-02; 2999-01-04 is a stored future session.
    let e = setup("dry_run", true, None);
    for day in ["2024-03-02", "2999-01-04"] {
        let out = propose(&e, day);
        assert_eq!(out.status.code(), Some(1), "{day}: {}", stderr(&out));
        assert_eq!(stdout(&out), "", "{day}");
        assert!(!stderr(&out).is_empty(), "{day}");
    }
    assert!(e.mock.requests().is_empty());
    assert!(Store::open(&e.db)
        .unwrap()
        .bundles(None)
        .unwrap()
        .is_empty());
}

#[test]
fn propose_with_an_incomplete_or_bad_model_section_exits_one_and_prints_nothing() {
    // R-859 edge row I
    let incomplete = setup("dry_run", true, Some("name = \"m\"\n"));
    let out = propose(&incomplete, "2024-03-01");
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(stdout(&out), "");
    assert!(stderr(&out).contains("model.endpoint"), "{}", stderr(&out));
    let bad = format!(
        "endpoint = \"not a url\"\nname = \"m\"\nweights_sha256 = \"{}\"\ntraining_cutoff = \"2024-01-31\"\n",
        "a".repeat(64)
    );
    let e = setup("dry_run", true, Some(&bad));
    let out = propose(&e, "2024-03-01");
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(stdout(&out), "");
    assert!(!stderr(&out).is_empty());
    assert!(e.mock.requests().is_empty());
}
