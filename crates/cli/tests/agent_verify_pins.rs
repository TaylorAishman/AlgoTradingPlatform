//! R-1081, R-1082 (D-369, D-371; `decisions.md` Q-R54, "Revision 26" A10): the config errors of
//! `trader agent verify` (a config that cannot be loaded, no minimum stage, the disabled agent),
//! pinned as built by R93.

mod common;

use common::agent::setup;
use common::{stderr, stdout, trader};
use std::process::Output;

/// The `message` of the one JSON `error` line of standard error.
fn error_message(out: &Output) -> String {
    let err = stderr(out);
    assert!(err.ends_with('\n'), "{err:?}");
    assert_eq!(err.lines().count(), 1, "{err:?}");
    let v: serde_json::Value = serde_json::from_str(err.trim_end()).expect("one JSON line");
    assert_eq!(v["level"], "error", "{err}");
    v["message"].as_str().expect("message").to_string()
}

#[test]
fn missing_config_file_exits_one_with_one_json_error_line() {
    // R-1081 (1): the message starts with `config <dir>/missing.toml`.
    let dir = tempfile::tempdir().unwrap();
    let missing = dir.path().join("missing.toml");
    let out = trader(&["--config", missing.to_str().unwrap(), "agent", "verify"]);
    assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
    assert_eq!(stdout(&out), "");
    let message = error_message(&out);
    assert!(
        message.starts_with(&format!("config {}", missing.display())),
        "{message}"
    );
}

#[test]
fn zero_max_tokens_exits_one_naming_the_key() {
    // R-1081 (2): `max_tokens = 512` rewritten to `max_tokens = 0`, at stage `dry_run`.
    let probe = setup("dry_run", true, None);
    let model = format!(
        "endpoint = \"{}\"\nname = \"m\"\nweights_sha256 = \"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\"\ntraining_cutoff = \"2024-01-31\"\ntemperature = 0.7\nseeds = [1, 2]\nmax_tokens = 0\n",
        probe.mock.url()
    );
    let e = setup("dry_run", true, Some(&model));
    let out = e.trader(&["agent", "verify"]);
    assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
    assert_eq!(stdout(&out), "");
    let message = error_message(&out);
    assert!(message.contains("model.max_tokens"), "{message}");
}

#[test]
fn verify_runs_at_stage_backtest_and_records_no_request() {
    // R-1081 (3): no minimum stage; the empty store has no bundle.
    let e = setup("backtest", true, None);
    let out = e.trader(&["agent", "verify"]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert_eq!(stdout(&out), "bundles=0 mismatches=0\n");
    assert_eq!(e.mock.requests(), Vec::<String>::new());
}

#[test]
fn disabled_agent_with_an_empty_model_verifies_clean() {
    // R-1082 (1): the config is read as given, an empty `[model]` included.
    let e = setup("dry_run", false, Some(""));
    let out = e.trader(&["agent", "verify"]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert_eq!(stdout(&out), "bundles=0 mismatches=0\n");
    assert_eq!(stderr(&out), "");
}

#[test]
fn enabled_agent_with_an_empty_model_is_refused_naming_the_endpoint() {
    // R-1082 (2): the same config with the agent enabled.
    let e = setup("dry_run", true, Some(""));
    let out = e.trader(&["agent", "verify"]);
    assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
    assert_eq!(stdout(&out), "");
    let message = error_message(&out);
    assert!(message.contains("model.endpoint"), "{message}");
}
