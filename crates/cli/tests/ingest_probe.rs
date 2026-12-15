//! R-856 (D-130, D-276): `trader ingest probe --source <name>` prints the shape of one response.

mod common;

use common::sources::SourceServer;
use common::{stderr, stdout};
use pt_store::db::Store;
use std::process::{Command, Output};

const BODY: &str = r#"{"synthetic":true,"observations":[{"id":"a1","realtime":"2024-03-01","date":"2024-02-01","value":"3.1"},{"id":"a2","realtime":"2024-03-01","date":"2024-03-01","value":7}]}"#;

/// The shape lines of the R-772 body, in byte order: the test sorts the printed lines.
const SHAPE: [&str; 6] = [
    "/observations/0/date: string",
    "/observations/0/id: string",
    "/observations/0/realtime: string",
    "/observations/0/value: string",
    "/observations: array[2]",
    "/synthetic: bool",
];

const CONFIG: &str = "[ingest]\nuser_agent = \"pt-test/1.0\"\n\n[[universe]]\nsymbol = \"SPY\"\nasset_class = \"equity\"\nshortable = true\n\n[[sources]]\nname = \"fred\"\ntransport = \"http\"\nhost = \"https://data.example.invalid\"\nrequest = \"/observations\"\nformat = \"json_rows\"\nrecord_kind = \"observation\"\nrows = \"/observations\"\nfields = { external_id = \"/id\", published_at = \"/realtime\", date = \"/date\", value = \"/value\" }\n";

struct Env {
    dir: tempfile::TempDir,
    home: tempfile::TempDir,
}

/// A second `http` source, `other`, with the mapping of `fred`.
const OTHER: &str = "\n[[sources]]\nname = \"other\"\ntransport = \"http\"\nhost = \"https://data.example.invalid\"\nrequest = \"/observations\"\nformat = \"json_rows\"\nrecord_kind = \"observation\"\nrows = \"/observations\"\nfields = { external_id = \"/id\", published_at = \"/realtime\", date = \"/date\", value = \"/value\" }\n";

fn env() -> Env {
    env_with("ingest", "")
}

/// The config of `fred` followed by `extra`, and an owner file at `stage`.
fn env_with(stage: &str, extra: &str) -> Env {
    let dir = tempfile::tempdir().unwrap();
    let home = tempfile::tempdir().unwrap();
    let text = format!(
        "{CONFIG}{extra}\n[run]\ndb_path = \"{}\"\noutput_dir = \"{}\"\n",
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

/// Runs `trader ingest probe --source <source>` with no Alpaca key in the environment.
fn probe(e: &Env, source: &str, url: Option<&str>) -> Output {
    match url {
        Some(url) => probe_with(e, source, &[("PT_SOURCE_URL_FRED", url)]),
        None => probe_with(e, source, &[]),
    }
}

/// Runs `trader ingest probe --source <source>` with the given environment overrides.
fn probe_with(e: &Env, source: &str, overrides: &[(&str, &str)]) -> Output {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_trader"));
    cmd.arg("--config")
        .arg(e.dir.path().join("cfg.toml"))
        .args(["ingest", "probe", "--source", source])
        .current_dir(e.dir.path())
        .env("HOME", e.home.path())
        .env("PT_OWNER_FILE", e.home.path().join("owner.toml"))
        .env_remove("PT_CONFIG")
        .env_remove("PT_SECRETS_FILE")
        .env_remove("APCA_API_KEY_ID")
        .env_remove("APCA_API_SECRET_KEY")
        .envs(overrides.iter().copied());
    cmd.output().unwrap()
}

/// The row count of `table`, through the temporary table of Arch 6.2 (D-238).
fn rows(e: &Env, table: &str) -> usize {
    let store = Store::open(&e.dir.path().join("t.sqlite")).unwrap();
    store
        .execute_raw("CREATE TEMP TABLE IF NOT EXISTS row_probe (x INTEGER)")
        .unwrap();
    store.execute_raw("DELETE FROM temp.row_probe").unwrap();
    store
        .execute_raw(&format!("INSERT INTO temp.row_probe SELECT 1 FROM {table}"))
        .unwrap()
}

#[test]
fn probe_prints_the_shape_lines_without_a_value_and_needs_no_key() {
    // R-856: the body of R-772; the environment holds no Alpaca key and no secrets file
    let server = SourceServer::start(200, BODY);
    let e = env();
    let out = probe(&e, "fred", Some(&server.url));
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    let text = stdout(&out);
    let mut lines: Vec<&str> = text.lines().collect();
    lines.sort_unstable();
    assert_eq!(lines, SHAPE, "{text}");
    assert!(!text.contains("3.1"), "{text}");
    assert_eq!(server.requests(), 1);
}

#[test]
fn probe_stores_no_fetch_payload_or_record() {
    // R-856: the store has no fetches, payloads or records row afterwards
    let server = SourceServer::start(200, BODY);
    let e = env();
    let out = probe(&e, "fred", Some(&server.url));
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert_eq!(rows(&e, "fetches"), 0);
    assert_eq!(rows(&e, "payloads"), 0);
    assert_eq!(rows(&e, "records"), 0);
}

#[test]
fn probe_sends_a_request_every_time_it_runs() {
    // R-856, Arch 6.4 "probe, exact": no store, so no due check
    let server = SourceServer::start(200, BODY);
    let e = env();
    assert_eq!(probe(&e, "fred", Some(&server.url)).status.code(), Some(0));
    assert_eq!(probe(&e, "fred", Some(&server.url)).status.code(), Some(0));
    assert_eq!(server.requests(), 2);
}

#[test]
fn unknown_source_exits_one_naming_the_source_and_sends_nothing() {
    // R-856: an unknown --source
    let server = SourceServer::start(200, BODY);
    let e = env();
    let out = probe(&e, "nosuch", Some(&server.url));
    assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
    assert!(stderr(&out).contains("nosuch"), "{}", stderr(&out));
    assert_eq!(stdout(&out), "");
    assert_eq!(server.requests(), 0);
}

#[test]
fn failed_request_exits_one_with_its_status_and_stores_nothing() {
    // R-856: a failed request exits 1 with its status
    let server = SourceServer::start(503, "synthetic failure");
    let e = env();
    let out = probe(&e, "fred", Some(&server.url));
    assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
    assert!(stderr(&out).contains("503"), "{}", stderr(&out));
    assert_eq!(stdout(&out), "");
    assert_eq!(rows(&e, "fetches"), 0);
}

#[test]
fn body_that_is_not_json_exits_one_and_prints_nothing() {
    // R-856, Arch 6.4 "probe, exact": a body that is not JSON is a Shape error
    let server = SourceServer::start(200, "not json");
    let e = env();
    let out = probe(&e, "fred", Some(&server.url));
    assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
    assert_eq!(stdout(&out), "");
}

#[test]
fn empty_source_url_override_exits_one_before_any_request() {
    // R-856 reads PT_SOURCE_URL_<NAME> as tick does (R-968, R-969): the empty
    // override of `fred` refuses the probe of `other`, whose override is valid
    let server = SourceServer::start(200, BODY);
    let e = env_with("ingest", OTHER);
    let out = probe_with(
        &e,
        "other",
        &[
            ("PT_SOURCE_URL_FRED", ""),
            ("PT_SOURCE_URL_OTHER", server.url.as_str()),
        ],
    );
    assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
    assert_eq!(stdout(&out), "");
    assert_eq!(server.requests(), 0);
}

#[test]
fn backtest_stage_exits_four_and_sends_no_request() {
    // R-856: the minimum stage of `ingest probe` is `ingest`
    let server = SourceServer::start(200, BODY);
    let e = env_with("backtest", "");
    let out = probe(&e, "fred", Some(&server.url));
    assert_eq!(out.status.code(), Some(4), "{}", stderr(&out));
    assert_eq!(stdout(&out), "");
    assert_eq!(server.requests(), 0);
}
