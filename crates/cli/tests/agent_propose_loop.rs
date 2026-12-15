//! R-859 (D-283; card research-llm-agents-eval), proven by R107: a refused final reply, and a
//! second run for a session that holds its proposals.

mod common;

use common::agent::{setup, AgentEnv};
use common::{stderr, stdout};
use pt_store::db::Store;

/// A 200 body whose message content is `content` (a JSON string literal, already escaped).
fn reply(content: &str) -> String {
    format!(
        r#"{{"choices":[{{"message":{{"role":"assistant","content":"{content}"}}}}],"usage":{{"prompt_tokens":1,"completion_tokens":1}}}}"#
    )
}

const X_REPLY: &str = "x";
const VALID: &str = r#"{\"allocation\":{},\"cash\":\"1\"}"#;

fn propose(e: &AgentEnv) -> std::process::Output {
    e.trader(&["agent", "propose", "--session", "2024-03-01"])
}

fn stored_id(e: &AgentEnv) -> String {
    let bundles = Store::open(&e.db).unwrap().bundles(None).unwrap();
    assert_eq!(bundles.len(), 1);
    bundles[0].agent_id.clone()
}

fn lines(id: &str, a: &str, b: &str) -> String {
    format!("proposal {id} 2024-03-01 seed=1 {a}\nproposal {id} 2024-03-01 seed=2 {b}\n")
}

fn statuses(e: &AgentEnv, id: &str) -> Vec<(i64, String)> {
    let rows = Store::open(&e.db).unwrap().proposals(id).unwrap();
    rows.iter().map(|p| (p.seed, p.status.clone())).collect()
}

#[test]
fn propose_with_an_invalid_final_reply_prints_invalid_and_exits_one() {
    // R-859 (R107): the final reply `x` for seed 1.
    let e = setup("dry_run", true, None);
    e.mock.script(&[&reply(X_REPLY), &reply(VALID)]);
    let out = propose(&e);
    assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
    let id = stored_id(&e);
    assert_eq!(stdout(&out), lines(&id, "invalid", "valid"));
    assert_eq!(
        statuses(&e, &id),
        [(1, "invalid".to_string()), (2, "valid".to_string())]
    );
    assert_eq!(e.mock.requests().len(), 2);
}

#[test]
fn second_propose_prints_the_stored_statuses_and_sends_nothing() {
    // R-859 (R107): a second run for that session.
    let e = setup("dry_run", true, None);
    e.mock.script(&[&reply(X_REPLY), &reply(VALID)]);
    let first = propose(&e);
    assert_eq!(first.status.code(), Some(1), "{}", stderr(&first));
    let id = stored_id(&e);
    let bundles_first = Store::open(&e.db).unwrap().bundles(None).unwrap();
    let proposals_first = Store::open(&e.db).unwrap().proposals(&id).unwrap();
    let second = propose(&e);
    assert_eq!(second.status.code(), Some(1), "{}", stderr(&second));
    assert_eq!(stdout(&second), lines(&id, "invalid", "valid"));
    assert_eq!(stdout(&second), stdout(&first));
    assert_eq!(e.mock.requests().len(), 2);
    assert_eq!(
        statuses(&e, &id),
        [(1, "invalid".to_string()), (2, "valid".to_string())]
    );
    // One bundle and two proposals after the second run, each row as the first run stored it.
    let bundles = Store::open(&e.db).unwrap().bundles(None).unwrap();
    assert_eq!(bundles.len(), 1);
    assert_eq!(bundles, bundles_first);
    assert_eq!(bundles[0].agent_id, id);
    assert_eq!(bundles[0].session.to_string(), "2024-03-01");
    let proposals = Store::open(&e.db).unwrap().proposals(&id).unwrap();
    assert_eq!(proposals.len(), 2);
    assert_eq!(proposals, proposals_first);
    for p in &proposals {
        assert_eq!(p.agent_id, id);
        assert_eq!(p.session.to_string(), "2024-03-01");
        assert_eq!(p.bundle_sha256, bundles[0].sha256);
    }
}

#[test]
fn refused_reply_for_seed_two_prints_valid_then_invalid_and_exits_zero() {
    // R-859 (R107): the valid allocation for seed 1, the final reply `x` for seed 2.
    let e = setup("dry_run", true, None);
    e.mock.script(&[&reply(VALID), &reply(X_REPLY)]);
    let out = propose(&e);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    let id = stored_id(&e);
    assert_eq!(stdout(&out), lines(&id, "valid", "invalid"));
    assert_eq!(
        statuses(&e, &id),
        [(1, "valid".to_string()), (2, "invalid".to_string())]
    );
    assert_eq!(e.mock.requests().len(), 2);
}
