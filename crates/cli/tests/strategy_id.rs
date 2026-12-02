//! R-590: `run`, `report` and `signoff report` refuse a config whose
//! `strategy.id` is not the running strategy's id (`tsmom-v1`); `config check`
//! and `flatten` do not care. Digest item: `pt_strategy::tsmom::ID`.

mod common;

use common::live::{env, posts, run, Env};
use common::{stderr, stdout};

fn set_id(e: &Env, id: &str) {
    let text = std::fs::read_to_string(&e.cfg).unwrap();
    assert!(text.contains("[strategy]\n"));
    let text = text.replacen("[strategy]\n", &format!("[strategy]\nid = \"{id}\"\n"), 1);
    std::fs::write(&e.cfg, text).unwrap();
}

fn run_rows(e: &Env) -> usize {
    let db = e.dir.path().join("test.sqlite");
    if !db.exists() {
        return 0;
    }
    pt_store::db::Store::open(&db)
        .unwrap()
        .runs()
        .unwrap()
        .len()
}

fn assert_refused_run(id: &str) {
    let e = env();
    set_id(&e, id);
    let out = run(&e, &["run"]);
    assert_eq!(out.status.code(), Some(1), "stderr: {}", stderr(&out));
    let err = stderr(&out);
    let last = err
        .lines()
        .rfind(|l| !l.trim().is_empty())
        .expect("a stderr line");
    let v: serde_json::Value = serde_json::from_str(last)
        .unwrap_or_else(|_| panic!("last stderr line is not JSON: {last}"));
    let msg = v["message"].as_str().expect("message field");
    assert!(msg.contains("strategy.id"), "{msg}");
    assert!(msg.contains("tsmom-v1"), "{msg}");
    assert!(
        e.mock.requests().is_empty(),
        "requests: {:?}",
        e.mock.requests()
    );
    assert_eq!(run_rows(&e), 0);
}

#[test]
fn run_refuses_a_foreign_strategy_id_before_any_request_or_run_row() {
    // R-590
    assert_refused_run("other");
}

#[test]
fn run_refuses_an_empty_strategy_id() {
    // R-590 edge row: id = ""
    assert_refused_run("");
}

#[test]
fn report_refuses_a_foreign_strategy_id_and_writes_no_file() {
    // R-590
    for id in ["other", ""] {
        let e = env();
        set_id(&e, id);
        let out = run(&e, &["report"]);
        assert_eq!(out.status.code(), Some(1), "stderr: {}", stderr(&out));
        assert!(
            !e.dir.path().join("reports").exists(),
            "report directory written for id {id:?}"
        );
    }
}

#[test]
fn signoff_report_refuses_a_foreign_strategy_id_and_writes_no_file() {
    // R-590
    for id in ["other", ""] {
        let e = env();
        set_id(&e, id);
        let out = run(&e, &["signoff", "report"]);
        assert_eq!(out.status.code(), Some(1), "stderr: {}", stderr(&out));
        assert!(
            !e.dir.path().join("reports").exists(),
            "report directory written for id {id:?}"
        );
    }
}

#[test]
fn config_check_and_flatten_accept_a_foreign_strategy_id() {
    // R-590
    let e = env();
    set_id(&e, "other");
    let out = run(&e, &["config", "check"]);
    assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr(&out));
    let out = run(&e, &["flatten", "--yes"]);
    assert_eq!(
        out.status.code(),
        Some(0),
        "stdout: {} stderr: {}",
        stdout(&out),
        stderr(&out)
    );
    assert!(posts(&e).is_empty(), "POSTs: {:?}", posts(&e));
}

#[test]
fn the_running_strategy_id_changes_nothing() {
    // R-590
    let e = env();
    set_id(&e, "tsmom-v1");
    let out = run(&e, &["run"]);
    assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr(&out));
    assert_eq!(posts(&e).len(), 2, "POSTs: {:?}", posts(&e));
    let out = run(&e, &["report"]);
    assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr(&out));
    assert!(e.dir.path().join("reports").join("status.json").exists());
    let out = run(&e, &["signoff", "report"]);
    assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr(&out));
    assert!(e.dir.path().join("reports").join("signoff.md").exists());
}
