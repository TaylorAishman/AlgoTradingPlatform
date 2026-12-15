//! R-1011 (D-328, D-249): `trader ingest status` prints the latest status-200 fetch of a
//! source under whichever request key `tick` logged it.

mod common;

use chrono::{DateTime, Utc};
use common::sources::SourceServer;
use common::{stderr, stdout};
use pt_store::db::Store;
use pt_store::pit::FetchLog;
use std::process::{Command, Output};

const BODY: &str = r#"{"synthetic":true,"observations":[{"id":"a1","realtime":"2024-03-01","date":"2024-02-01","value":"3.1"},{"id":"a2","realtime":"2024-03-01","date":"2024-03-01","value":7}]}"#;
const FILINGS: &str = r#"{"synthetic":true,"filings":[{"id":"f1","filed":"2024-03-01","who":"AAPL","url":"/doc/1"}]}"#;
const DOC: &str = "# synthetic\nbody text\n";

const FIELDS: &str = "fields = { external_id = \"/id\", published_at = \"/realtime\", date = \"/date\", value = \"/value\" }";

fn json_source(name: &str, request: &str, extra: &str) -> String {
    format!("\n[[sources]]\nname = \"{name}\"\ntransport = \"http\"\nhost = \"https://data.example.invalid\"\nrequest = \"{request}\"\n{extra}format = \"json_rows\"\nrecord_kind = \"observation\"\nrows = \"/observations\"\n{FIELDS}\n")
}

fn fred() -> String {
    json_source(
        "fred",
        "/observations?id={series}",
        "for_each = \"series\"\nseries = [\"A\", \"B\"]\n",
    )
}

fn gdelt() -> String {
    json_source("gdelt", "/events", "")
}

fn bars() -> String {
    json_source("bars", "/bars/{symbol}", "for_each = \"symbol\"\n")
}

fn filings() -> String {
    "\n[[sources]]\nname = \"filings\"\ntransport = \"http\"\nhost = \"https://data.example.invalid\"\nrequest = \"/filings\"\nformat = \"json_rows\"\nrecord_kind = \"filing\"\nrows = \"/filings\"\nfields = { external_id = \"/id\", published_at = \"/filed\", entity = \"/who\", document_url = \"/url\" }\n".to_string()
}

fn docs() -> String {
    "\n[[sources]]\nname = \"docs\"\ntransport = \"http\"\nhost = \"https://data.example.invalid\"\nrequest = \"/doc\"\nfor_each = \"record\"\nof = \"filings\"\nformat = \"document\"\nrecord_kind = \"document\"\n".to_string()
}

struct Env {
    dir: tempfile::TempDir,
    home: tempfile::TempDir,
}

impl Env {
    fn db(&self) -> std::path::PathBuf {
        self.dir.path().join("t.sqlite")
    }
}

fn env(sources: &[String], stage: &str) -> Env {
    let dir = tempfile::tempdir().unwrap();
    let home = tempfile::tempdir().unwrap();
    let text = format!(
        "[ingest]\nuser_agent = \"pt-test/1.0\"\n\n[[universe]]\nsymbol = \"SPY\"\nasset_class = \"equity\"\nshortable = true\n{}\n[run]\ndb_path = \"{}\"\noutput_dir = \"{}\"\n",
        sources.concat(),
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
    urls.iter().for_each(|(name, url)| {
        cmd.env(format!("PT_SOURCE_URL_{}", name.to_uppercase()), url);
    });
    cmd.output().unwrap()
}

fn at(text: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(text).unwrap().into()
}

/// The `<instant>` of a status line `<name> last_ok=<instant> <tail>`, and the tail.
fn split_line(line: &str, name: &str) -> (DateTime<Utc>, String) {
    let rest = line.strip_prefix(&format!("{name} last_ok=")).expect(line);
    let (instant, tail) = rest.split_once(' ').expect(line);
    (
        DateTime::parse_from_rfc3339(instant).expect(instant).into(),
        tail.to_string(),
    )
}

fn status_lines(e: &Env) -> Vec<String> {
    let out = run(e, "status", &[]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    stdout(&out).lines().map(str::to_string).collect()
}

fn tick_ok(e: &Env, urls: &[(&str, &str)]) {
    let out = run(e, "tick", urls);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
}

fn seed(e: &Env, rows: &[(&str, &str, &str, u16)]) {
    let store = Store::open(&e.db()).unwrap();
    rows.iter().for_each(|(source, key, started, status)| {
        store
            .log_fetch(&FetchLog {
                source,
                request_key: key,
                started_at: at(started),
                status: *status,
                sha256: None,
                error: None,
            })
            .unwrap();
    });
}

const SEEDED: [(&str, &str, &str, u16); 4] = [
    ("fred", "/observations?id=A", "2024-03-01T15:00:00Z", 200),
    (
        "fred",
        "/observations?id=B",
        "2024-03-01T15:00:05.000000001Z",
        200,
    ),
    ("fred", "/observations?id=A", "2024-03-01T16:00:00Z", 500),
    ("other", "/x", "2024-03-02T00:00:00Z", 200),
];

#[test]
fn series_source_status_reads_the_latest_fetch_over_both_keys() {
    // R-1011 (1)
    let server = SourceServer::start(200, BODY);
    let e = env(&[fred()], "ingest");
    tick_ok(&e, &[("fred", &server.url)]);
    assert_eq!(server.requests(), 2);
    let lines = status_lines(&e);
    assert_eq!(lines.len(), 1, "{lines:?}");
    let (shown, tail) = split_line(&lines[0], "fred");
    assert_eq!(tail, "records=2 backfilled=2");
    let store = Store::open(&e.db()).unwrap();
    let a = store
        .last_fetch_ok("fred", "/observations?id=A")
        .unwrap()
        .unwrap();
    let b = store
        .last_fetch_ok("fred", "/observations?id=B")
        .unwrap()
        .unwrap();
    assert_eq!(Some(shown), store.last_source_fetch_ok("fred").unwrap());
    assert_eq!(shown, a.max(b));
    assert_eq!(
        store
            .last_fetch_ok("fred", "/observations?id={series}")
            .unwrap(),
        None
    );
    assert_eq!(server.requests(), 2, "status must send no request");
}

#[test]
fn symbol_source_status_reads_the_fetch_of_its_symbol_key() {
    // R-1011 (2)
    let server = SourceServer::start(200, BODY);
    let e = env(&[bars()], "ingest");
    tick_ok(&e, &[("bars", &server.url)]);
    let lines = status_lines(&e);
    assert_eq!(lines.len(), 1, "{lines:?}");
    let (shown, tail) = split_line(&lines[0], "bars");
    assert_eq!(tail, "records=2 backfilled=2");
    let store = Store::open(&e.db()).unwrap();
    assert_eq!(
        Some(shown),
        store.last_fetch_ok("bars", "/bars/SPY").unwrap()
    );
}

#[test]
fn record_source_status_reads_the_fetch_of_its_document_key() {
    // R-1011 (3)
    let first = SourceServer::start(200, FILINGS);
    let second = SourceServer::start(200, DOC);
    let e = env(&[filings(), docs()], "ingest");
    tick_ok(&e, &[("filings", &first.url), ("docs", &second.url)]);
    assert_eq!((first.requests(), second.requests()), (1, 1));
    let lines = status_lines(&e);
    assert_eq!(lines.len(), 2, "{lines:?}");
    let (i1, t1) = split_line(&lines[0], "filings");
    let (i2, t2) = split_line(&lines[1], "docs");
    assert_eq!(
        (t1.as_str(), t2.as_str()),
        ("records=1 backfilled=1", "records=1 backfilled=1")
    );
    let store = Store::open(&e.db()).unwrap();
    assert_eq!(
        Some(i1),
        store.last_fetch_ok("filings", "/filings").unwrap()
    );
    assert_eq!(Some(i2), store.last_fetch_ok("docs", "/doc/1").unwrap());
    assert_eq!(Some(i2), store.last_source_fetch_ok("docs").unwrap());
}

#[test]
fn stored_fetches_print_the_latest_status_200_instant_to_the_nanosecond() {
    // R-1011 (4): a later status 500 and another source's row are not read
    let e = env(&[fred(), gdelt()], "ingest");
    seed(&e, &SEEDED);
    let out = run(&e, "status", &[]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert_eq!(
        stdout(&out),
        "fred last_ok=2024-03-01T15:00:05.000000001Z records=0 backfilled=0\ngdelt last_ok=never records=0 backfilled=0\n"
    );
}

#[test]
fn fetch_under_a_key_the_config_no_longer_produces_still_counts() {
    // R-1011 (5)
    let e = env(&[fred(), gdelt()], "ingest");
    seed(&e, &[("fred", "/gone", "2024-03-01T14:00:00Z", 200)]);
    assert_eq!(
        status_lines(&e),
        [
            "fred last_ok=2024-03-01T14:00:00.000000000Z records=0 backfilled=0",
            "gdelt last_ok=never records=0 backfilled=0"
        ]
    );
}

#[test]
fn status_at_stage_backtest_prints_the_same_lines() {
    // R-1011 (6): the command has no minimum stage
    let e = env(&[fred(), gdelt()], "backtest");
    seed(&e, &[("fred", "/gone", "2024-03-01T14:00:00Z", 200)]);
    assert_eq!(
        status_lines(&e),
        [
            "fred last_ok=2024-03-01T14:00:00.000000000Z records=0 backfilled=0",
            "gdelt last_ok=never records=0 backfilled=0"
        ]
    );
}
