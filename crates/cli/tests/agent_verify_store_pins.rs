//! R-1084, R-1085 (D-375; `decisions.md` Q-R56, "Revision 27" A4, A11): the store of
//! `trader agent verify` (a missing `run.db_path` is created, no tool is checked against the
//! registry), pinned as built by R93.

mod common;

use common::agent::{setup, AgentEnv};
use common::{stderr, stdout};
use pt_store::db::Store;

/// Rewrite `from` to `to` in the config of `e`; the config must hold `from` once.
fn rewrite(e: &AgentEnv, from: &str, to: &str) {
    let cfg = e.db.parent().unwrap().join("cfg.toml");
    let text = std::fs::read_to_string(&cfg).unwrap();
    assert_eq!(text.matches(from).count(), 1, "{from}");
    std::fs::write(&cfg, text.replace(from, to)).unwrap();
}

#[test]
fn missing_db_path_is_created_and_verifies_empty() {
    // R-1084: `db_path` in a directory that does not exist.
    let e = setup("dry_run", true, None);
    let fresh = e.db.parent().unwrap().join("fresh").join("t.sqlite");
    assert!(!fresh.parent().unwrap().exists());
    rewrite(
        &e,
        &format!("db_path = \"{}\"", e.db.display()),
        &format!("db_path = \"{}\"", fresh.display()),
    );
    let out = e.trader(&["agent", "verify"]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert_eq!(stdout(&out), "bundles=0 mismatches=0\n");
    assert_eq!(stderr(&out), "");
    assert_eq!(e.mock.requests(), Vec::<String>::new());
    assert!(fresh.is_file(), "{}", fresh.display());
    Store::open(&fresh).expect("the created store opens");
}

#[test]
fn unknown_tool_id_is_not_checked_against_the_registry() {
    // R-1085: `bh-volscaled-v1` rewritten to `nope-v1` in `agent.tools`.
    let e = setup("dry_run", true, None);
    rewrite(
        &e,
        "tools = [\"tsmom-v1\", \"bh-volscaled-v1\"]",
        "tools = [\"tsmom-v1\", \"nope-v1\"]",
    );
    let out = e.trader(&["agent", "verify"]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert_eq!(stdout(&out), "bundles=0 mismatches=0\n");
    assert_eq!(stderr(&out), "");
}
