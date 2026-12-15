//! R-1048 (D-358, D-129, D-283), proven by R120: the exit code of `trader agent propose` is 0
//! when the stored status of the primary seed is `valid` and 1 otherwise, on a first run and on
//! a run that sends no request.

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

fn expected(a: &str, b: &str) -> Vec<(i64, String)> {
    vec![(1, a.to_string()), (2, b.to_string())]
}

#[test]
fn both_seeds_refused_print_two_invalid_lines_and_exit_one() {
    // R-1048 (1): the final reply `x` for seed 1 and for seed 2.
    let e = setup("dry_run", true, None);
    e.mock.script(&[&reply(X_REPLY), &reply(X_REPLY)]);
    let out = propose(&e);
    assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
    let id = stored_id(&e);
    assert_eq!(stdout(&out), lines(&id, "invalid", "invalid"));
    assert_eq!(statuses(&e, &id), expected("invalid", "invalid"));
    assert_eq!(e.mock.requests().len(), 2);
}

#[test]
fn second_run_with_both_seeds_refused_sends_nothing_and_exits_one() {
    // R-1048 (1): a second run, no further request, the same two lines, exit 1.
    let e = setup("dry_run", true, None);
    e.mock.script(&[&reply(X_REPLY), &reply(X_REPLY)]);
    let first = propose(&e);
    assert_eq!(first.status.code(), Some(1), "{}", stderr(&first));
    let id = stored_id(&e);
    let bundles = Store::open(&e.db).unwrap().bundles(None).unwrap();
    let proposals = Store::open(&e.db).unwrap().proposals(&id).unwrap();
    let second = propose(&e);
    assert_eq!(second.status.code(), Some(1), "{}", stderr(&second));
    assert_eq!(stdout(&second), lines(&id, "invalid", "invalid"));
    assert_eq!(stdout(&second), stdout(&first));
    assert_eq!(e.mock.requests().len(), 2);
    assert_eq!(statuses(&e, &id), expected("invalid", "invalid"));
    assert_eq!(Store::open(&e.db).unwrap().bundles(None).unwrap(), bundles);
    assert_eq!(
        Store::open(&e.db).unwrap().proposals(&id).unwrap(),
        proposals
    );
}

#[test]
fn valid_primary_with_refused_second_seed_exits_zero_on_both_runs() {
    // R-1048 (2): `valid` for seed 1, `x` for seed 2, then a second run.
    let e = setup("dry_run", true, None);
    e.mock.script(&[&reply(VALID), &reply(X_REPLY)]);
    let first = propose(&e);
    assert_eq!(first.status.code(), Some(0), "{}", stderr(&first));
    let id = stored_id(&e);
    assert_eq!(stdout(&first), lines(&id, "valid", "invalid"));
    assert_eq!(e.mock.requests().len(), 2);
    let second = propose(&e);
    assert_eq!(second.status.code(), Some(0), "{}", stderr(&second));
    assert_eq!(stdout(&second), lines(&id, "valid", "invalid"));
    assert_eq!(e.mock.requests().len(), 2);
    assert_eq!(statuses(&e, &id), expected("valid", "invalid"));
}
