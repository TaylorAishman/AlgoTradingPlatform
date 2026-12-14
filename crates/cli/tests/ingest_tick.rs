//! R-767 (D-124, D-130): `trader ingest tick` runs one tick and prints one line per source.

mod common;

use chrono::{TimeZone, Utc};
use common::sources::SourceServer;
use common::{stderr, stdout};
use pt_store::db::Store;
use pt_store::pit::{RecordKind, RecordQuery};
use std::process::{Command, Output};

const BODY: &str = r#"{"synthetic":true,"observations":[{"id":"a1","realtime":"2024-03-01","date":"2024-02-01","value":"3.1"},{"id":"a2","realtime":"2024-03-01","date":"2024-03-01","value":7}]}"#;

const BASE: &str = "[ingest]\nuser_agent = \"pt-test/1.0\"\n\n[[universe]]\nsymbol = \"SPY\"\nasset_class = \"equity\"\nshortable = true\n";

const SOURCE: &str = "\n[[sources]]\nname = \"fred\"\ntransport = \"http\"\nhost = \"https://data.example.invalid\"\nrequest = \"/observations\"\nformat = \"json_rows\"\nrecord_kind = \"observation\"\nrows = \"/observations\"\nfields = { external_id = \"/id\", published_at = \"/realtime\", date = \"/date\", value = \"/value\" }\n";

const LINE: &str =
    "fred fetched=1 not_due=0 payloads=1 records=2 duplicates=0 rejected=0 errors=0\n";

struct Env {
    dir: tempfile::TempDir,
    home: tempfile::TempDir,
}

fn env(stage: &str, extra: &str, with_source: bool) -> Env {
    let dir = tempfile::tempdir().unwrap();
    let home = tempfile::tempdir().unwrap();
    let source = if with_source { SOURCE } else { "" };
    let text = format!(
        "{BASE}{extra}{source}\n[run]\ndb_path = \"{}\"\noutput_dir = \"{}\"\n",
        dir.path().join("t.sqlite").display(),
        dir.path().join("reports").display()
    );
    std::fs::write(dir.path().join("cfg.toml"), text).unwrap();
    std::fs::write(
        home.path().join("owner.toml"),
        format!("stage = \"{stage}\"\n"),
    )
    .unwrap();
    Env { dir, home }
}

fn tick(e: &Env, url: &str) -> Output {
    Command::new(env!("CARGO_BIN_EXE_trader"))
        .arg("--config")
        .arg(e.dir.path().join("cfg.toml"))
        .args(["ingest", "tick"])
        .current_dir(e.dir.path())
        .env("HOME", e.home.path())
        .env("PT_OWNER_FILE", e.home.path().join("owner.toml"))
        .env("PT_SOURCE_URL_FRED", url)
        .env_remove("PT_CONFIG")
        .env_remove("PT_SECRETS_FILE")
        .output()
        .unwrap()
}

#[test]
fn tick_prints_one_counted_line_and_exits_zero() {
    // R-767
    let server = SourceServer::start(200, BODY);
    let e = env("ingest", "", true);
    let out = tick(&e, &server.url);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert_eq!(stdout(&out), LINE);
    assert_eq!(server.requests(), 1);
    let store = Store::open(&e.dir.path().join("t.sqlite")).unwrap();
    let q = RecordQuery {
        kind: RecordKind::Observation,
        entity: None,
        cut: Utc.with_ymd_and_hms(2100, 1, 1, 0, 0, 0).unwrap(),
        available_from: None,
        limit: 10,
    };
    let rows = store.records_before(&q).unwrap();
    let ids: Vec<&str> = rows.iter().map(|r| r.external_id.as_str()).collect();
    assert_eq!(ids, ["a1", "a2"]);
    let published = Utc.with_ymd_and_hms(2024, 3, 2, 4, 59, 59).unwrap();
    assert!(rows.iter().all(|r| r.source == "fred"
        && r.kind == RecordKind::Observation
        && r.published_at == Some(published)
        && r.backfilled
        && r.payload_sha256 == rows[0].payload_sha256));
}

#[test]
fn server_error_counts_one_error_and_exits_one() {
    // R-767
    let server = SourceServer::start(500, "synthetic failure");
    let out = tick(&env("ingest", "", true), &server.url);
    assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
    let text = stdout(&out);
    assert!(text.starts_with("fred "), "{text}");
    assert!(
        text.contains(" records=0 ") && text.ends_with(" errors=1\n"),
        "{text}"
    );
    assert_eq!(text.lines().count(), 1);
}

#[test]
fn backtest_stage_exits_four_and_sends_no_request() {
    // R-767
    let server = SourceServer::start(200, BODY);
    let out = tick(&env("backtest", "", true), &server.url);
    assert_eq!(out.status.code(), Some(4), "{}", stderr(&out));
    assert_eq!(stdout(&out), "");
    assert_eq!(server.requests(), 0);
}

#[test]
fn tick_runs_when_ingest_is_disabled() {
    // R-767
    let server = SourceServer::start(200, BODY);
    let e = env("ingest", "", true);
    let cfg = e.dir.path().join("cfg.toml");
    let text = std::fs::read_to_string(&cfg).unwrap();
    std::fs::write(
        &cfg,
        text.replace("[ingest]\n", "[ingest]\nenabled = false\n"),
    )
    .unwrap();
    let out = tick(&e, &server.url);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert_eq!(stdout(&out), LINE);
}

#[test]
fn non_loopback_source_url_exits_one_and_sends_no_request() {
    // R-767
    let server = SourceServer::start(200, BODY);
    let out = tick(&env("ingest", "", true), "https://example.com");
    assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
    assert_eq!(stdout(&out), "");
    assert_eq!(server.requests(), 0);
}

#[test]
fn no_source_prints_nothing_and_exits_zero() {
    // R-767, edge row: no source gives no line
    let out = tick(&env("ingest", "", false), "http://127.0.0.1:9");
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert_eq!(stdout(&out), "");
}
