//! R-1073 (D-371): `trader agent propose` without `--session` refuses a store without a stored
//! session, and a store whose every stored session is incomplete, with the one message
//! `no completed session in the stored calendar`.

mod common;

use std::process::Output;

use chrono::NaiveDate;
use common::agent::{setup, AgentEnv};
use common::{stderr, stdout};
use pt_store::db::Store;

const MESSAGE: &str = "no completed session in the stored calendar";

/// Replaces the stored calendar of the environment by `days`.
fn restore(e: &AgentEnv, days: &[&str]) {
    std::fs::remove_file(&e.db).unwrap();
    let sessions: Vec<NaiveDate> = days.iter().map(|d| d.parse().unwrap()).collect();
    Store::open(&e.db).unwrap().put_sessions(&sessions).unwrap();
}

/// Checks a refusal line and returns its `message`: one line of standard error that is a JSON
/// object with `level` `error`, `message` and `ts`.
fn refusal_message(out: &Output) -> String {
    let err = stderr(out);
    assert!(err.ends_with('\n'), "{err:?}");
    assert_eq!(err.lines().count(), 1, "{err:?}");
    let v: serde_json::Value = serde_json::from_str(err.trim_end()).expect("one JSON line");
    let obj = v.as_object().expect("a JSON object");
    assert_eq!(obj["level"], "error", "{err}");
    assert!(obj["ts"].is_string(), "{err}");
    obj["message"].as_str().expect("message").to_string()
}

fn assert_refused(e: &AgentEnv) {
    let out = e.trader(&["agent", "propose"]);
    assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
    assert_eq!(stdout(&out), "");
    assert_eq!(refusal_message(&out), MESSAGE);
    assert!(e.mock.requests().is_empty());
    assert!(Store::open(&e.db)
        .unwrap()
        .bundles(None)
        .unwrap()
        .is_empty());
}

#[test]
fn propose_without_session_and_without_a_stored_session_gives_the_exact_message() {
    // R-1073 (1): the calendar is empty.
    let e = setup("dry_run", true, None);
    restore(&e, &[]);
    assert_refused(&e);
}

#[test]
fn propose_without_session_and_only_a_future_session_gives_the_exact_message() {
    // R-1073 (2): every stored session lies after now.
    let e = setup("dry_run", true, None);
    restore(&e, &["2999-01-04"]);
    assert_refused(&e);
}
