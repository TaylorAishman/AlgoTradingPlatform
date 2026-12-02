//! R-636: `trader capture` takes `<today>` from the UTC date of the system clock, read
//! once. The binary runs at stage `ingest` against the mock; the test reads the UTC date
//! before and after the run, also under two extreme `TZ` values.

mod common;

use chrono::{Days, NaiveDate, Utc};
use common::live::{env, Env};
use common::{stderr, stdout};
use std::path::Path;
use std::process::{Command, Output};

fn run_capture(e: &Env, dir: &Path, tz: Option<&str>) -> Output {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_trader"));
    cmd.arg("--config")
        .arg(&e.cfg)
        .args(["capture", "--out"])
        .arg(dir)
        .current_dir(e.dir.path())
        .env("HOME", e.home.path())
        .env("PT_OWNER_FILE", &e.owner)
        .env("PT_ALPACA_TRADING_URL", e.mock.url())
        .env("PT_ALPACA_DATA_URL", e.mock.url())
        .env("APCA_API_KEY_ID", "fake-key-id")
        .env("APCA_API_SECRET_KEY", "fake-secret")
        .env_remove("PT_CONFIG")
        .env_remove("PT_SECRETS_FILE");
    match tz {
        Some(v) => cmd.env("TZ", v),
        None => cmd.env_remove("TZ"),
    };
    cmd.output().unwrap()
}

fn fmt(d: NaiveDate) -> String {
    d.format("%Y-%m-%d").to_string()
}

fn minus(d: NaiveDate, n: u64) -> NaiveDate {
    d.checked_sub_days(Days::new(n)).unwrap()
}

/// The live fixture at stage `ingest` with one order, one fill and the iex feed denied,
/// as in R-588 (the same setup as `seeded()` in `capture_full.rs`).
fn seeded() -> Env {
    let e = env();
    std::fs::write(&e.owner, "stage = \"ingest\"\n").unwrap();
    e.mock.seed_foreign_order("cap-order-1", "SPY", "buy", 5);
    e.mock.fill("cap-order-1", 5, "100");
    e.mock.deny_feed("iex");
    e
}

/// Run once and assert the whole acceptance check of R-636.
fn check_today(tz: Option<&str>) {
    let e = seeded();
    let out_dir = tempfile::tempdir().unwrap();
    let d0 = Utc::now().date_naive();
    let out = run_capture(&e, out_dir.path(), tz);
    let d1 = Utc::now().date_naive();
    assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr(&out));
    assert_eq!(stdout(&out).lines().count(), 11);

    let manifest: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(out_dir.path().join("MANIFEST.json")).unwrap(),
    )
    .unwrap();
    let captured = manifest["captured_on"].as_str().unwrap().to_string();
    assert!(
        captured == fmt(d0) || captured == fmt(d1),
        "captured_on {captured} is neither {} nor {}",
        fmt(d0),
        fmt(d1)
    );
    let c = NaiveDate::parse_from_str(&captured, "%Y-%m-%d").unwrap();

    let reqs = e.mock.requests();
    let cal: Vec<_> = reqs.iter().filter(|r| r.path == "/v2/calendar").collect();
    assert_eq!(cal.len(), 1, "{reqs:?}");
    assert_eq!(
        cal[0].query,
        format!("start={}&end={}", fmt(minus(c, 30)), fmt(c))
    );

    let want = format!("start={}&end={}", fmt(minus(c, 14)), fmt(minus(c, 1)));
    let bars: Vec<_> = reqs
        .iter()
        .filter(|r| r.path == "/v2/stocks/bars")
        .collect();
    assert_eq!(bars.len(), 4, "{reqs:?}");
    for r in bars {
        assert!(r.query.contains(&want), "{} lacks {want}", r.query);
    }
}

#[test]
fn capture_dates_follow_the_utc_clock() {
    // R-636
    check_today(None);
}

#[test]
fn capture_dates_follow_utc_under_tz_kiritimati() {
    // R-636 (edge: TZ), UTC+14
    check_today(Some("Pacific/Kiritimati"));
}

#[test]
fn capture_dates_follow_utc_under_tz_gmt_plus_12() {
    // R-636 (edge: TZ), UTC-12
    check_today(Some("Etc/GMT+12"));
}

fn count(hay: &str, needle: &str) -> usize {
    hay.matches(needle).count()
}

#[test]
fn cmd_capture_reads_the_utc_clock_exactly_once() {
    // R-636 source scan; the needle is assembled so this file does not hold it
    let src = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/src/cmd_capture.rs"))
        .unwrap();
    let needle = ["Utc", "::", "now", "()"].concat();
    assert_eq!(count(&src, &needle), 1);
}

#[test]
fn data_capture_never_reads_a_clock() {
    // R-636 source scan
    let src = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../data/src/capture.rs"
    ))
    .unwrap();
    for needle in [
        ["Utc", "::", "now"].concat(),
        ["Local", "::", "now"].concat(),
        ["System", "Time"].concat(),
    ] {
        assert_eq!(count(&src, &needle), 0, "found {needle}");
    }
}
