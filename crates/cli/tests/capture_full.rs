//! R-588: the full output and the exit codes of `trader capture`. Arch 6.2 fixes the
//! file order and the line format `<file> <status> <records or ->`. The stage, key and
//! missing `--out` cases are pinned in `capture.rs`.

mod common;

use common::live::{env, Env};
use common::{stderr, stdout};
use std::path::Path;
use std::process::{Command, Output};

const KEY_ID: &str = "fake-key-id";
const KEY_SECRET: &str = "fake-secret";

/// The eleven response files in the request order of Arch 6.2.
const FILES: [&str; 11] = [
    "account.json",
    "clock.json",
    "calendar.json",
    "asset.json",
    "positions.json",
    "orders.json",
    "activities.json",
    "bars_sip_raw.json",
    "bars_sip_all.json",
    "bars_iex_raw.json",
    "bars_iex_all.json",
];

/// The live fixture at stage `ingest` with one order, one fill and the iex feed denied.
fn seeded() -> Env {
    let e = env();
    std::fs::write(&e.owner, "stage = \"ingest\"\n").unwrap();
    e.mock.seed_foreign_order("cap-order-1", "SPY", "buy", 5);
    e.mock.fill("cap-order-1", 5, "100");
    e.mock.deny_feed("iex");
    e
}

fn capture_into(e: &Env, dir: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_trader"))
        .arg("--config")
        .arg(&e.cfg)
        .args(["capture", "--out"])
        .arg(dir)
        .current_dir(e.dir.path())
        .env("HOME", e.home.path())
        .env("PT_OWNER_FILE", &e.owner)
        .env("PT_ALPACA_TRADING_URL", e.mock.url())
        .env("PT_ALPACA_DATA_URL", e.mock.url())
        .env("APCA_API_KEY_ID", KEY_ID)
        .env("APCA_API_SECRET_KEY", KEY_SECRET)
        .env_remove("PT_CONFIG")
        .env_remove("PT_SECRETS_FILE")
        .output()
        .unwrap()
}

fn file_names(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    names
}

fn twelve_sorted() -> Vec<String> {
    let mut want: Vec<String> = FILES.iter().map(|s| s.to_string()).collect();
    want.push("MANIFEST.json".to_string());
    want.sort();
    want
}

#[test]
fn capture_prints_eleven_lines_in_arch_order_and_writes_twelve_files() {
    // R-588, Arch 6.2
    let e = seeded();
    let out_dir = tempfile::tempdir().unwrap();
    let out = capture_into(&e, out_dir.path());
    assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr(&out));
    let text = stdout(&out);
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 11, "{text}");
    let names: Vec<&str> = lines.iter().map(|l| l.split(' ').next().unwrap()).collect();
    assert_eq!(names, FILES, "{text}");
    for (i, want) in [
        (0, "account.json 200 1"),
        (1, "clock.json 200 1"),
        (3, "asset.json 200 1"),
        (4, "positions.json 200 1"),
        (5, "orders.json 200 1"),
        (6, "activities.json 200 1"),
        (9, "bars_iex_raw.json 403 -"),
        (10, "bars_iex_all.json 403 -"),
    ] {
        assert_eq!(lines[i], want, "{text}");
    }
    for i in [2, 7, 8] {
        let parts: Vec<&str> = lines[i].split(' ').collect();
        assert_eq!(parts.len(), 3, "{}", lines[i]);
        assert_eq!(parts[1], "200", "{}", lines[i]);
        assert!(parts[2].parse::<u64>().is_ok(), "{}", lines[i]);
    }
    assert_eq!(file_names(out_dir.path()), twelve_sorted());
}

#[test]
fn capture_leaks_neither_fake_key_into_any_file_or_line() {
    // R-588 (edge: no key in output)
    let e = seeded();
    e.mock.seed_account(&format!("{KEY_ID}-{KEY_SECRET}"));
    let out_dir = tempfile::tempdir().unwrap();
    let out = capture_into(&e, out_dir.path());
    assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr(&out));
    let text = stdout(&out);
    assert_eq!(text.lines().count(), 11, "{text}");
    for key in [KEY_ID, KEY_SECRET] {
        assert!(!text.contains(key), "output contains {key}");
        for name in file_names(out_dir.path()) {
            let body = std::fs::read_to_string(out_dir.path().join(&name)).unwrap();
            assert!(!body.contains(key), "{name} contains {key}");
        }
    }
}

#[test]
fn capture_with_positions_rejected_404_exits_one_with_eleven_lines() {
    // R-588 (edge: positions 404)
    let e = seeded();
    e.mock.reject_next("GET", "/v2/positions", 1, 404);
    let out_dir = tempfile::tempdir().unwrap();
    let out = capture_into(&e, out_dir.path());
    assert_eq!(out.status.code(), Some(1), "stderr: {}", stderr(&out));
    let text = stdout(&out);
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 11, "{text}");
    assert_eq!(lines[4], "positions.json 404 -", "{text}");
    assert_eq!(file_names(out_dir.path()), twelve_sorted());
}

#[test]
fn capture_with_clock_body_not_json_exits_zero_and_keeps_the_bytes() {
    // R-588 (edge: clock not json), Arch 6.2 (file format)
    let e = seeded();
    e.mock.reply_next("GET", "/v2/clock", 200, "not json");
    let out_dir = tempfile::tempdir().unwrap();
    let out = capture_into(&e, out_dir.path());
    assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr(&out));
    let text = stdout(&out);
    assert_eq!(text.lines().nth(1), Some("clock.json 200 -"), "{text}");
    let body = std::fs::read_to_string(out_dir.path().join("clock.json")).unwrap();
    assert_eq!(body, "not json");
}

#[test]
fn capture_creates_a_missing_out_directory_with_twelve_files() {
    // R-588 (edge: --out names a directory that does not exist)
    let e = seeded();
    let base = tempfile::tempdir().unwrap();
    let dir = base.path().join("a").join("b");
    let out = capture_into(&e, &dir);
    assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr(&out));
    assert_eq!(file_names(&dir), twelve_sorted());
}

#[test]
fn capture_with_out_naming_a_file_exits_one_without_output_or_request() {
    // R-588 (edge: --out names an existing file)
    let e = seeded();
    let base = tempfile::tempdir().unwrap();
    let file = base.path().join("plain.txt");
    std::fs::write(&file, "keep me").unwrap();
    let out = capture_into(&e, &file);
    assert_eq!(out.status.code(), Some(1), "stderr: {}", stderr(&out));
    assert_eq!(stdout(&out), "");
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "keep me");
    assert!(e.mock.requests().is_empty(), "{:?}", e.mock.requests());
}

#[test]
fn capture_twice_into_the_same_directory_leaves_exactly_twelve_files() {
    // R-588 (edge: second run)
    let e = seeded();
    let out_dir = tempfile::tempdir().unwrap();
    let first = capture_into(&e, out_dir.path());
    assert_eq!(first.status.code(), Some(0), "stderr: {}", stderr(&first));
    let second = capture_into(&e, out_dir.path());
    assert_eq!(second.status.code(), Some(0), "stderr: {}", stderr(&second));
    assert_eq!(stdout(&second).lines().count(), 11);
    assert_eq!(file_names(out_dir.path()), twelve_sorted());
}
