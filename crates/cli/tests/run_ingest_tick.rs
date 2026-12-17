//! R-760 (D-124, D-160): `trader run` runs the ingest tick before the slot
//! check when `ingest.enabled`, and sends no source request otherwise.

mod common;

use common::live::{env, run, Env};
use common::sources::SourceServer;
use common::{stderr, stdout};
use pt_store::db::Store;
use std::process::{Command, Output};

const BODY: &str = r#"{"synthetic":true,"observations":[{"id":"a1","realtime":"2024-03-01","date":"2024-02-01","value":"3.1"},{"id":"a2","realtime":"2024-03-01","date":"2024-03-01","value":7}]}"#;

const SOURCE: &str = "\n[[sources]]\nname = \"fred\"\ntransport = \"http\"\nhost = \"https://data.example.invalid\"\nrequest = \"/observations\"\nformat = \"json_rows\"\nrecord_kind = \"observation\"\nrows = \"/observations\"\nfields = { external_id = \"/id\", published_at = \"/realtime\", date = \"/date\", value = \"/value\" }\n";

/// The live config with one source, `ingest.enabled` as given.
fn write_config(e: &Env, enabled: bool) {
    let live = std::fs::read_to_string(&e.cfg).unwrap();
    let base = live.split("\n[ingest]").next().unwrap();
    let text =
        format!("{base}\n[ingest]\nenabled = {enabled}\nuser_agent = \"pt-test/1.0\"\n{SOURCE}");
    std::fs::write(&e.cfg, text).unwrap();
}

fn run_with_source(e: &Env, url: &str, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_trader"))
        .arg("--config")
        .arg(&e.cfg)
        .args(args)
        .current_dir(e.dir.path())
        .env("HOME", e.home.path())
        .env("PT_OWNER_FILE", &e.owner)
        .env("APCA_API_KEY_ID", "fake-key-id")
        .env("APCA_API_SECRET_KEY", "fake-secret")
        .env("PT_ALPACA_TRADING_URL", e.mock.url())
        .env("PT_ALPACA_DATA_URL", e.mock.url())
        .env("PT_SOURCE_URL_FRED", url)
        .env_remove("PT_CONFIG")
        .env_remove("PT_SECRETS_FILE")
        .output()
        .unwrap()
}

fn rows(e: &Env, table: &str) -> usize {
    let store = Store::open(&e.dir.path().join("test.sqlite")).unwrap();
    store
        .execute_raw("CREATE TEMP TABLE IF NOT EXISTS row_probe (x INTEGER)")
        .unwrap();
    store.execute_raw("DELETE FROM temp.row_probe").unwrap();
    store
        .execute_raw(&format!("INSERT INTO temp.row_probe SELECT 1 FROM {table}"))
        .unwrap()
}

/// A first run with ingestion off, so the slot is not due afterwards.
fn first_run(e: &Env, server: &SourceServer) {
    write_config(e, false);
    let first = run_with_source(e, &server.url, &["run"]);
    assert_eq!(first.status.code(), Some(0), "stderr: {}", stderr(&first));
    assert_eq!(server.requests(), 0);
    assert_eq!(rows(e, "fetches"), 0);
}

#[test]
fn not_due_run_with_ingest_enabled_ticks_once_and_prints_nothing() {
    // R-760: the tick runs before the slot check
    let server = SourceServer::start(200, BODY);
    let e = env();
    first_run(&e, &server);
    write_config(&e, true);
    let out = run_with_source(&e, &server.url, &["run", "--if-due"]);
    assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr(&out));
    assert_eq!(stdout(&out), "");
    assert!(stderr(&out).contains("not due"), "stderr: {}", stderr(&out));
    assert_eq!(server.requests(), 1);
    assert_eq!(rows(&e, "fetches"), 1);
    assert_eq!(rows(&e, "records"), 2);
    let store = Store::open(&e.dir.path().join("test.sqlite")).unwrap();
    assert_eq!(store.runs().unwrap().len(), 1);
}

#[test]
fn not_due_run_with_ingest_disabled_sends_no_source_request() {
    // R-760: negative case, the switch is off
    let server = SourceServer::start(200, BODY);
    let e = env();
    first_run(&e, &server);
    write_config(&e, false);
    let out = run_with_source(&e, &server.url, &["run", "--if-due"]);
    assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr(&out));
    assert_eq!(stdout(&out), "");
    assert_eq!(server.requests(), 0);
    assert_eq!(rows(&e, "fetches"), 0);
    assert_eq!(rows(&e, "records"), 0);
}

#[test]
fn run_without_a_source_override_still_succeeds_when_ingest_is_disabled() {
    // R-760: the landed fixture without any source section is unchanged
    let e = env();
    let out = run(&e, &["run"]);
    assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr(&out));
    assert_eq!(rows(&e, "fetches"), 0);
}
