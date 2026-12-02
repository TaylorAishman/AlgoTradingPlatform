//! R-588: `trader capture --out <dir>` writes the capture at stage `ingest` or later.
//! Arch 6.2 gives the output line `<file> <status> <records or ->`. The exit rule goes by
//! file name (`bars_` entries never change the exit code); the positions-500 case is R68.

mod common;

use common::live::{env, Env};
use common::{stderr, stdout};
use std::process::{Command, Output};

const KEY_ID: &str = "fake-key-id";
const KEY_SECRET: &str = "fake-secret";

/// The live fixture with the stage rewritten and the mock seeded as in R-584:
/// one position, one order and one fill on top of the sessions, asset and bars.
fn seeded(stage: &str) -> Env {
    let e = env();
    std::fs::write(&e.owner, format!("stage = \"{stage}\"\n")).unwrap();
    e.mock.seed_foreign_order("cap-order-1", "SPY", "buy", 5);
    e.mock.fill("cap-order-1", 5, "100");
    e.mock.deny_feed("iex");
    e
}

fn command(e: &Env) -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_trader"));
    cmd.arg("--config")
        .arg(&e.cfg)
        .current_dir(e.dir.path())
        .env("HOME", e.home.path())
        .env("PT_OWNER_FILE", &e.owner)
        .env("PT_ALPACA_TRADING_URL", e.mock.url())
        .env("PT_ALPACA_DATA_URL", e.mock.url())
        .env_remove("PT_CONFIG")
        .env_remove("PT_SECRETS_FILE")
        .env_remove("APCA_API_KEY_ID")
        .env_remove("APCA_API_SECRET_KEY");
    cmd
}

fn with_keys(e: &Env, args: &[&str]) -> Output {
    command(e)
        .args(args)
        .env("APCA_API_KEY_ID", KEY_ID)
        .env("APCA_API_SECRET_KEY", KEY_SECRET)
        .output()
        .unwrap()
}

#[test]
fn capture_at_ingest_prints_the_account_line_first_and_writes_the_files() {
    // R-588, Arch 6.2
    let e = seeded("ingest");
    let out_dir = tempfile::tempdir().unwrap();
    let dir = out_dir.path().to_str().unwrap();
    let out = with_keys(&e, &["capture", "--out", dir]);
    assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr(&out));
    let text = stdout(&out);
    assert_eq!(text.lines().next(), Some("account.json 200 1"), "{text}");
    assert!(out_dir.path().join("account.json").is_file());
    assert!(out_dir.path().join("MANIFEST.json").is_file());
}

#[test]
fn capture_writes_no_fake_key_to_any_file_or_output_line() {
    // R-588 (edge: no key in output)
    let e = seeded("ingest");
    // The account response carries both keys, so an empty scrub list leaks them.
    e.mock.seed_account(&format!("{KEY_ID}-{KEY_SECRET}"));
    let out_dir = tempfile::tempdir().unwrap();
    let dir = out_dir.path().to_str().unwrap();
    let out = with_keys(&e, &["capture", "--out", dir]);
    assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr(&out));
    let text = stdout(&out);
    assert_eq!(text.lines().next(), Some("account.json 200 1"), "{text}");
    for key in [KEY_ID, KEY_SECRET] {
        assert!(!text.contains(key), "output contains {key}");
        let mut seen = 0;
        for entry in std::fs::read_dir(out_dir.path()).unwrap() {
            let path = entry.unwrap().path();
            let body = std::fs::read_to_string(&path).unwrap();
            assert!(!body.contains(key), "{} contains {key}", path.display());
            seen += 1;
        }
        assert!(seen > 0, "no file was written");
    }
}

#[test]
fn capture_at_backtest_stage_exits_four_and_makes_no_request() {
    // R-588 (edge: stage backtest), Arch 6.2
    let e = seeded("backtest");
    let out_dir = tempfile::tempdir().unwrap();
    let dir = out_dir.path().to_str().unwrap();
    let out = with_keys(&e, &["capture", "--out", dir]);
    assert_eq!(out.status.code(), Some(4), "stderr: {}", stderr(&out));
    assert!(e.mock.requests().is_empty(), "{:?}", e.mock.requests());
}

#[test]
fn capture_without_keys_exits_one_and_makes_no_request() {
    // R-588 (edge: without keys)
    let e = seeded("ingest");
    let out_dir = tempfile::tempdir().unwrap();
    let dir = out_dir.path().to_str().unwrap();
    let out = command(&e)
        .args(["capture", "--out", dir])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1), "stderr: {}", stderr(&out));
    assert!(e.mock.requests().is_empty(), "{:?}", e.mock.requests());
}

#[test]
fn capture_without_out_is_a_usage_error_exit_two() {
    // R-588 (edge: without --out)
    let e = seeded("ingest");
    let out = with_keys(&e, &["capture"]);
    assert_eq!(out.status.code(), Some(2), "stderr: {}", stderr(&out));
    let err = stderr(&out);
    assert!(
        err.contains("required") && err.contains("--out"),
        "stderr must name the missing --out argument: {err}"
    );
    assert!(e.mock.requests().is_empty(), "{:?}", e.mock.requests());
}
