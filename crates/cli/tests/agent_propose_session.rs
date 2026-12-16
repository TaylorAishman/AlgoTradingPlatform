//! R-876 (D-125, D-283): `trader agent propose` without `--session` chooses the last stored
//! session that lies in the past (`decision_session`) and refuses when there is none.

mod common;

use chrono::NaiveDate;
use common::agent::{setup, AgentEnv};
use common::{stderr, stdout};
use pt_store::db::Store;

/// Replaces the stored calendar of the environment by `days`.
fn restore(e: &AgentEnv, days: &[&str]) {
    std::fs::remove_file(&e.db).unwrap();
    let sessions: Vec<NaiveDate> = days.iter().map(|d| d.parse().unwrap()).collect();
    Store::open(&e.db).unwrap().put_sessions(&sessions).unwrap();
}

fn assert_no_completed_session(e: &AgentEnv) {
    let out = e.trader(&["agent", "propose"]);
    assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
    assert_eq!(stdout(&out), "");
    assert!(
        stderr(&out).contains("no completed session"),
        "{}",
        stderr(&out)
    );
    assert!(e.mock.requests().is_empty());
    assert!(Store::open(&e.db)
        .unwrap()
        .bundles(None)
        .unwrap()
        .is_empty());
}

#[test]
fn propose_without_session_uses_the_last_completed_stored_session() {
    // R-876: stored 2024-02-29, 2024-03-01 and 2999-01-04; the choice is 2024-03-01.
    let e = setup("dry_run", true, None);
    let out = e.trader(&["agent", "propose"]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    let bundles = Store::open(&e.db).unwrap().bundles(None).unwrap();
    assert_eq!(bundles.len(), 1);
    let id = bundles[0].agent_id.clone();
    assert_eq!(
        stdout(&out),
        format!("proposal {id} 2024-03-01 seed=1 valid\nproposal {id} 2024-03-01 seed=2 valid\n")
    );
    assert_eq!(e.mock.requests().len(), 2);
}

#[test]
fn propose_without_session_and_without_a_stored_session_exits_one() {
    // R-876 edge row: a store without a stored session.
    let e = setup("dry_run", true, None);
    restore(&e, &[]);
    assert_no_completed_session(&e);
}

#[test]
fn propose_without_session_and_only_a_future_session_exits_one() {
    // R-876 edge row: the only stored session is 2999-01-04, whose cut is after now.
    let e = setup("dry_run", true, None);
    restore(&e, &["2999-01-04"]);
    assert_no_completed_session(&e);
}

#[test]
fn propose_with_a_value_that_is_no_calendar_date_still_exits_two() {
    // R-876: `--session` keeps its parse.
    let e = setup("dry_run", true, None);
    let out = e.trader(&["agent", "propose", "--session", "not-a-date"]);
    assert_eq!(out.status.code(), Some(2), "{}", stderr(&out));
    assert_eq!(stdout(&out), "");
    assert!(e.mock.requests().is_empty());
}

#[test]
fn propose_with_a_session_ignores_the_default_choice() {
    // R-876: with `--session 2024-02-29` that session, not 2024-03-01, is recorded.
    let e = setup("dry_run", true, None);
    let out = e.trader(&["agent", "propose", "--session", "2024-02-29"]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    let text = stdout(&out);
    assert_eq!(text.lines().count(), 2, "{text}");
    assert!(
        text.lines().all(|l| l.contains(" 2024-02-29 seed=")),
        "{text}"
    );
}
