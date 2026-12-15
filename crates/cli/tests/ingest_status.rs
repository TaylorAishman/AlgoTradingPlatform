//! R-855 (D-124, D-276): `trader ingest status` prints one line per configured source.

mod common;

use chrono::{DateTime, Utc};
use common::sources::SourceServer;
use common::{stderr, stdout};
use pt_store::db::Store;
use std::process::{Command, Output};

const BODY: &str = r#"{"synthetic":true,"observations":[{"id":"a1","realtime":"2024-03-01","date":"2024-02-01","value":"3.1"},{"id":"a2","realtime":"2024-03-01","date":"2024-03-01","value":7}]}"#;

const BASE: &str = "[ingest]\nuser_agent = \"pt-test/1.0\"\n\n[[universe]]\nsymbol = \"SPY\"\nasset_class = \"equity\"\nshortable = true\n";

fn source(name: &str) -> String {
    format!("\n[[sources]]\nname = \"{name}\"\ntransport = \"http\"\nhost = \"https://data.example.invalid\"\nrequest = \"/observations\"\nformat = \"json_rows\"\nrecord_kind = \"observation\"\nrows = \"/observations\"\nfields = {{ external_id = \"/id\", published_at = \"/realtime\", date = \"/date\", value = \"/value\" }}\n")
}

struct Env {
    dir: tempfile::TempDir,
    home: tempfile::TempDir,
}

fn env(names: &[&str]) -> Env {
    let dir = tempfile::tempdir().unwrap();
    let home = tempfile::tempdir().unwrap();
    let sources: String = names.iter().map(|n| source(n)).collect();
    let text = format!(
        "{BASE}{sources}\n[run]\ndb_path = \"{}\"\noutput_dir = \"{}\"\n",
        dir.path().join("t.sqlite").display(),
        dir.path().join("reports").display()
    );
    std::fs::write(dir.path().join("cfg.toml"), text).unwrap();
    std::fs::write(home.path().join("owner.toml"), "stage = \"ingest\"\n").unwrap();
    Env { dir, home }
}

fn run(e: &Env, sub: &str, urls: &[(&str, &str)]) -> Output {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_trader"));
    cmd.arg("--config")
        .arg(e.dir.path().join("cfg.toml"))
        .args(["ingest", sub])
        .current_dir(e.dir.path())
        .env("HOME", e.home.path())
        .env("PT_OWNER_FILE", e.home.path().join("owner.toml"))
        .env_remove("PT_CONFIG")
        .env_remove("PT_SECRETS_FILE")
        .env_remove("APCA_API_KEY_ID")
        .env_remove("APCA_API_SECRET_KEY");
    for (name, url) in urls {
        cmd.env(format!("PT_SOURCE_URL_{}", name.to_uppercase()), url);
    }
    cmd.output().unwrap()
}

#[test]
fn status_after_tick_prints_last_ok_two_records_and_two_backfilled() {
    // R-855 (D-276)
    let server = SourceServer::start(200, BODY);
    let e = env(&["fred"]);
    let tick = run(&e, "tick", &[("fred", &server.url)]);
    assert_eq!(tick.status.code(), Some(0), "{}", stderr(&tick));
    let out = run(&e, "status", &[]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    let text = stdout(&out);
    let line = text.strip_suffix('\n').expect("newline-terminated");
    let rest = line.strip_prefix("fred last_ok=").expect(line);
    let (instant, tail) = rest.split_once(' ').expect(line);
    assert_eq!(tail, "records=2 backfilled=2");
    let shown: DateTime<Utc> = DateTime::parse_from_rfc3339(instant).expect(instant).into();
    let store = Store::open(&e.dir.path().join("t.sqlite")).unwrap();
    let stored = store.last_fetch_ok("fred", "/observations").unwrap();
    assert_eq!(Some(shown), stored);
    assert_eq!(text.lines().count(), 1);
    assert_eq!(server.requests(), 1, "status must send no request");
}

#[test]
fn source_without_a_fetch_prints_never_and_zero_counts() {
    // R-855
    let out = run(&env(&["fred"]), "status", &[]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert_eq!(stdout(&out), "fred last_ok=never records=0 backfilled=0\n");
}

#[test]
fn failed_fetch_leaves_source_at_never() {
    // R-855: a status 500 fetch is not a successful fetch
    let server = SourceServer::start(500, "synthetic failure");
    let e = env(&["fred"]);
    let tick = run(&e, "tick", &[("fred", &server.url)]);
    assert_eq!(tick.status.code(), Some(1), "{}", stderr(&tick));
    let out = run(&e, "status", &[]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert_eq!(stdout(&out), "fred last_ok=never records=0 backfilled=0\n");
}

#[test]
fn two_sources_print_one_line_each_in_config_order() {
    // R-855: one line per configured source; only fred was fetched
    let server = SourceServer::start(200, BODY);
    let e = env(&["fred", "gdelt"]);
    let other = SourceServer::start(500, "synthetic failure");
    let tick = run(&e, "tick", &[("fred", &server.url), ("gdelt", &other.url)]);
    assert_eq!(tick.status.code(), Some(1), "{}", stderr(&tick));
    let out = run(&e, "status", &[]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    let text = stdout(&out);
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 2, "{text}");
    assert!(
        lines[0].starts_with("fred last_ok=") && lines[0].ends_with(" records=2 backfilled=2"),
        "{text}"
    );
    assert!(!lines[0].contains("last_ok=never"), "{text}");
    assert_eq!(lines[1], "gdelt last_ok=never records=0 backfilled=0");
}

#[test]
fn no_source_prints_nothing_and_exits_zero() {
    // R-855, edge row: no source gives no line
    let out = run(&env(&[]), "status", &[]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert_eq!(stdout(&out), "");
}
