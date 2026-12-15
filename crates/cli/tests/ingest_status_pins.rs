//! R-1018 (D-331, D-328): `trader ingest status` counts each stored version of a record and
//! no record that is not yet available.

mod common;

use chrono::{DateTime, Utc};
use common::{stderr, stdout};
use pt_store::db::Store;
use pt_store::pit::{FetchLog, NewRecord, PutStats, RecordKind};
use std::collections::BTreeMap;
use std::process::{Command, Output};

const CONFIG_SOURCES: &str = "\n[[sources]]\nname = \"fred\"\ntransport = \"http\"\nhost = \"https://data.example.invalid\"\nrequest = \"/observations\"\nformat = \"json_rows\"\nrecord_kind = \"observation\"\nrows = \"/observations\"\nfields = { external_id = \"/id\", published_at = \"/realtime\", date = \"/date\", value = \"/value\" }\n\n[[sources]]\nname = \"gdelt\"\ntransport = \"http\"\nhost = \"https://data.example.invalid\"\nrequest = \"/events\"\nformat = \"json_rows\"\nrecord_kind = \"headline\"\nrows = \"/observations\"\nfields = { external_id = \"/id\", published_at = \"/realtime\" }\n";

const GDELT_EMPTY: &str = "gdelt last_ok=never records=0 backfilled=0";

struct Env {
    dir: tempfile::TempDir,
    home: tempfile::TempDir,
}

fn env() -> Env {
    let dir = tempfile::tempdir().unwrap();
    let home = tempfile::tempdir().unwrap();
    let text = format!(
        "[ingest]\nuser_agent = \"pt-test/1.0\"\n\n[[universe]]\nsymbol = \"SPY\"\nasset_class = \"equity\"\nshortable = true\n{CONFIG_SOURCES}\n[run]\ndb_path = \"{}\"\noutput_dir = \"{}\"\n",
        dir.path().join("t.sqlite").display(),
        dir.path().join("reports").display()
    );
    std::fs::write(dir.path().join("cfg.toml"), text).unwrap();
    std::fs::write(home.path().join("owner.toml"), "stage = \"ingest\"\n").unwrap();
    Env { dir, home }
}

fn status(e: &Env) -> Output {
    Command::new(env!("CARGO_BIN_EXE_trader"))
        .arg("--config")
        .arg(e.dir.path().join("cfg.toml"))
        .args(["ingest", "status"])
        .current_dir(e.dir.path())
        .env("HOME", e.home.path())
        .env("PT_OWNER_FILE", e.home.path().join("owner.toml"))
        .env_remove("PT_CONFIG")
        .env_remove("PT_SECRETS_FILE")
        .env_remove("PT_SOURCE_URL_FRED")
        .env_remove("PT_SOURCE_URL_GDELT")
        .env_remove("APCA_API_KEY_ID")
        .env_remove("APCA_API_SECRET_KEY")
        .output()
        .unwrap()
}

fn at(text: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(text).unwrap().into()
}

/// One record of the empty entity: (source, kind, external_id, value, published_at, received_at).
type Row<'a> = (
    &'a str,
    RecordKind,
    &'a str,
    &'a str,
    Option<&'a str>,
    &'a str,
);

fn put(store: &Store, row: &Row) -> PutStats {
    let (source, kind, id, value, published, received) = row;
    store
        .put_records(&[NewRecord {
            source: source.to_string(),
            kind: *kind,
            external_id: id.to_string(),
            entity: String::new(),
            published_at: published.map(at),
            received_at: at(received),
            payload_sha256: "0".repeat(64),
            fields: BTreeMap::from([("value".to_string(), value.to_string())]),
        }])
        .unwrap()
}

fn obs<'a>(id: &'a str, value: &'a str, published: &'a str, received: &'a str) -> Row<'a> {
    (
        "fred",
        RecordKind::Observation,
        id,
        value,
        Some(published),
        received,
    )
}

fn first<'a>() -> Row<'a> {
    obs("a1", "3.1", "2024-03-01T00:00:00Z", "2024-03-02T00:00:00Z")
}

fn assert_lines(e: &Env, expected: &str) {
    let out = status(e);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert_eq!(stderr(&out), "");
    assert_eq!(stdout(&out), expected);
}

fn lines(fred: &str, gdelt: &str) -> String {
    format!("{fred}\n{gdelt}\n")
}

#[test]
fn two_versions_of_a_record_count_twice() {
    // R-1018 (1)
    let e = env();
    let store = Store::open(&e.dir.path().join("t.sqlite")).unwrap();
    let rows = [
        first(),
        obs("a1", "3.2", "2024-03-01T00:00:00Z", "2024-03-03T00:00:00Z"),
    ];
    let stats: Vec<PutStats> = rows.iter().map(|r| put(&store, r)).collect();
    assert!(stats.iter().all(|s| (s.inserted, s.duplicates) == (1, 0)));
    drop(store);
    assert_lines(
        &e,
        &lines("fred last_ok=never records=2 backfilled=0", GDELT_EMPTY),
    );
}

#[test]
fn the_same_content_twice_counts_once() {
    // R-1018 (2)
    let e = env();
    let store = Store::open(&e.dir.path().join("t.sqlite")).unwrap();
    let again = obs("a1", "3.1", "2024-03-01T00:00:00Z", "2024-03-03T00:00:00Z");
    let one = put(&store, &first());
    let two = put(&store, &again);
    assert_eq!((one.inserted, one.duplicates), (1, 0));
    assert_eq!((two.inserted, two.duplicates), (0, 1));
    drop(store);
    assert_lines(
        &e,
        &lines("fred last_ok=never records=1 backfilled=0", GDELT_EMPTY),
    );
}

#[test]
fn a_record_received_in_the_future_is_not_counted() {
    // R-1018 (3)
    let e = env();
    let store = Store::open(&e.dir.path().join("t.sqlite")).unwrap();
    let future = obs("a2", "3.1", "2024-03-01T00:00:00Z", "2999-01-01T00:00:00Z");
    let stats = [put(&store, &first()), put(&store, &future)];
    assert!(stats.iter().all(|s| (s.inserted, s.duplicates) == (1, 0)));
    drop(store);
    assert_lines(
        &e,
        &lines("fred last_ok=never records=1 backfilled=0", GDELT_EMPTY),
    );
}

#[test]
fn a_record_published_in_the_future_is_not_counted() {
    // R-1018 (4)
    let e = env();
    let store = Store::open(&e.dir.path().join("t.sqlite")).unwrap();
    let future = obs("a2", "3.1", "2999-01-01T00:00:00Z", "2024-03-02T00:00:00Z");
    let stats = [put(&store, &first()), put(&store, &future)];
    assert!(stats.iter().all(|s| (s.inserted, s.duplicates) == (1, 0)));
    drop(store);
    assert_lines(
        &e,
        &lines("fred last_ok=never records=1 backfilled=0", GDELT_EMPTY),
    );
}

#[test]
fn backfilled_records_count_and_a_backfilled_future_record_does_not() {
    // R-1018 (5)
    let e = env();
    let store = Store::open(&e.dir.path().join("t.sqlite")).unwrap();
    store
        .log_fetch(&FetchLog {
            source: "fred",
            request_key: "/observations",
            started_at: at("2024-03-02T12:00:00Z"),
            status: 200,
            sha256: None,
            error: None,
        })
        .unwrap();
    let rows = [
        obs("a1", "3.1", "2024-03-01T00:00:00Z", "2024-03-02T12:00:00Z"),
        obs("a1", "3.2", "2024-03-05T00:00:00Z", "2024-03-05T12:00:00Z"),
        obs("a3", "9", "2024-03-01T00:00:00Z", "2999-01-01T00:00:00Z"),
    ];
    let stats: Vec<PutStats> = rows.iter().map(|r| put(&store, r)).collect();
    assert!(stats.iter().all(|s| (s.inserted, s.duplicates) == (1, 0)));
    drop(store);
    assert_lines(
        &e,
        &lines(
            "fred last_ok=2024-03-02T12:00:00.000000000Z records=2 backfilled=1",
            GDELT_EMPTY,
        ),
    );
}

#[test]
fn another_kind_another_source_and_no_publication_are_counted_apart() {
    // R-1018 (6)
    let e = env();
    let store = Store::open(&e.dir.path().join("t.sqlite")).unwrap();
    let (p, r) = ("2024-03-01T00:00:00Z", "2024-03-02T00:00:00Z");
    let rows: [Row; 4] = [
        ("fred", RecordKind::Headline, "h1", "x", Some(p), r),
        ("other", RecordKind::Observation, "o1", "x", Some(p), r),
        ("gdelt", RecordKind::Headline, "g1", "x", Some(p), r),
        ("fred", RecordKind::Observation, "a1", "3.1", None, r),
    ];
    let stats: Vec<PutStats> = rows.iter().map(|row| put(&store, row)).collect();
    assert!(stats.iter().all(|s| (s.inserted, s.duplicates) == (1, 0)));
    drop(store);
    assert_lines(
        &e,
        &lines(
            "fred last_ok=never records=1 backfilled=0",
            "gdelt last_ok=never records=1 backfilled=0",
        ),
    );
}
