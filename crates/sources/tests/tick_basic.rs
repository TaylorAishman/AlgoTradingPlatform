//! R-782 (S1-X13, D-130), R-787 (D-124): `tick` stores the fetch row and the payload, extracts and
//! stores the records, reports the counts, and does nothing without a source.

use chrono::{DateTime, TimeDelta, TimeZone, Utc};
use pt_config::config::{parse, Config};
use pt_core::clock::{Clock, FixedClock};
use pt_sources::error::SourcesError;
use pt_sources::tick::{tick, SourceReport, Transports};
use pt_sources::transport::{Fetched, Transport};
use pt_store::db::Store;
use pt_store::pit::{RecordKind, RecordQuery};
use rusqlite::Connection;
use sha2::{Digest, Sha256};

const BODY: &[u8] = include_bytes!("fixtures/sources/observations.json");

const UNIVERSE: &str =
    "[ingest]\nuser_agent = \"pt-test/1.0\"\n\n[[universe]]\nsymbol = \"SPY\"\nasset_class = \"equity\"\nshortable = true\n";

const FIELDS: &str = "format = \"json_rows\"\nrecord_kind = \"observation\"\nrows = \"/observations\"\nfields = { external_id = \"/id\", published_at = \"/realtime\", date = \"/date\", value = \"/value\" }\n";

thread_local!(static GETS: std::cell::Cell<i64> = const { std::cell::Cell::new(0) });

struct Canned(Vec<u8>);

impl Transport for Canned {
    fn get(
        &self,
        _source: &pt_config::sources::SourceCfg,
        _request: &str,
    ) -> Result<Fetched, SourcesError> {
        GETS.with(|g| g.set(g.get() + 1));
        Ok(Fetched {
            status: 200,
            body: self.0.clone(),
        })
    }
}

// One second later per request served, so a reading taken after the request is not `now()`.
impl Clock for Canned {
    fn now_utc(&self) -> DateTime<Utc> {
        now() + TimeDelta::seconds(GETS.with(|g| g.get()))
    }
}

fn now() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2024, 3, 5, 12, 0, 0).unwrap()
}

fn config(sources: &[(&str, &str)]) -> Config {
    let mut text = UNIVERSE.to_string();
    for (name, head) in sources {
        text += &format!("\n[[sources]]\nname = \"{name}\"\n{head}\n{FIELDS}");
    }
    parse(&text).expect("the fixture config parses")
}

fn http_cfg() -> Config {
    config(&[(
        "fred",
        "transport = \"http\"\nhost = \"https://data.example.invalid\"\nrequest = \"/observations\"",
    )])
}

fn tick_http(store: &Store, body: &[u8]) -> Vec<SourceReport> {
    let http = Canned(body.to_vec());
    let t = Transports {
        http: Some(&http),
        alpaca: None,
        file: None,
    };
    tick(store, &http_cfg(), &t, &http).unwrap()
}

fn counts(r: &SourceReport) -> [u32; 7] {
    [
        r.fetched,
        r.not_due,
        r.payloads_new,
        r.records_new,
        r.duplicates,
        r.rejected,
        r.errors,
    ]
}

fn rows(path: &std::path::Path, sql: &str) -> Vec<(i64, Option<String>)> {
    let conn = Connection::open(path).unwrap();
    let mut stmt = conn.prepare(sql).unwrap();
    let mapped = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap();
    mapped.map(|r| r.unwrap()).collect()
}

fn hex(body: &[u8]) -> String {
    let digest = Sha256::digest(body);
    digest.iter().map(|b| format!("{b:02x}")).collect()
}

#[test]
fn one_tick_stores_fetch_payload_and_records_and_reports_counts() {
    // R-782, S1-X13, D-130
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("pit.db");
    let store = Store::open(&path).unwrap();
    let reports = tick_http(&store, BODY);
    assert_eq!(reports.len(), 1);
    assert_eq!(reports[0].name, "fred");
    assert_eq!(counts(&reports[0]), [1, 0, 1, 2, 0, 0, 0]);
    let hash = hex(BODY);
    let fetches = rows(&path, "SELECT status, sha256 FROM fetches");
    assert_eq!(fetches, vec![(200, Some(hash.clone()))]);
    assert_eq!(store.payload(&hash).unwrap(), Some(BODY.to_vec()));
    let q = RecordQuery {
        kind: RecordKind::Observation,
        entity: None,
        cut: Utc.with_ymd_and_hms(2024, 3, 6, 0, 0, 0).unwrap(),
        available_from: None,
        limit: 10,
    };
    let got = store.records_before(&q).unwrap();
    let ids: Vec<&str> = got.iter().map(|r| r.external_id.as_str()).collect();
    assert_eq!(ids, ["a1", "a2"]);
    assert!(got
        .iter()
        .all(|r| r.payload_sha256 == hash && r.received_at == now()));
}

#[test]
fn body_that_is_not_json_keeps_payload_and_fetch_row_and_counts_one_error() {
    // R-782 and edge row "not JSON: errors 1, payload kept"
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("pit.db");
    let store = Store::open(&path).unwrap();
    let body = b"<html>not json</html>".to_vec();
    let reports = tick_http(&store, &body);
    assert_eq!(counts(&reports[0]), [1, 0, 1, 0, 0, 0, 1]);
    let hash = hex(&body);
    assert_eq!(store.payload(&hash).unwrap(), Some(body));
    let sql = "SELECT status, coalesce(error, sha256) FROM fetches";
    assert_eq!(rows(&path, sql), vec![(200, Some(hash))]);
    assert_eq!(
        rows(&path, "SELECT COUNT(*), NULL FROM records"),
        vec![(0, None)]
    );
}

#[test]
fn empty_array_body_stores_the_payload_and_no_record() {
    // R-782 edge row "empty array body: records_new 0"
    let store = Store::open_in_memory().unwrap();
    let reports = tick_http(&store, br#"{"observations":[]}"#);
    assert_eq!(counts(&reports[0]), [1, 0, 1, 0, 0, 0, 0]);
}

#[test]
fn each_transport_kind_is_served_by_its_own_transport() {
    // R-782 edge row "three transports"
    let store = Store::open_in_memory().unwrap();
    // Three bodies of 2, 1 and 0 rows, so a kind sent to the wrong transport changes the counts.
    let c = Canned(BODY.to_vec());
    let one =
        br#"{"observations":[{"id":"n1","realtime":"2024-03-01","date":"2024-03-01","value":1}]}"#;
    let a = Canned(one.to_vec());
    let f = Canned(br#"{"observations":[]}"#.to_vec());
    let cfg = config(&[
        (
            "web",
            "transport = \"http\"\nhost = \"https://data.example.invalid\"\nrequest = \"/o\"",
        ),
        ("news", "transport = \"alpaca\"\nrequest = \"/v1beta1/o\""),
        ("disk", "transport = \"file\"\nrequest = \"o.json\""),
    ]);
    let t = Transports {
        http: Some(&c),
        alpaca: Some(&a),
        file: Some(&f),
    };
    let reports = tick(&store, &cfg, &t, &FixedClock(now())).unwrap();
    let names: Vec<&str> = reports.iter().map(|r| r.name.as_str()).collect();
    assert_eq!(names, ["web", "news", "disk"]);
    assert_eq!(counts(&reports[0]), [1, 0, 1, 2, 0, 0, 0]);
    assert_eq!(counts(&reports[1]), [1, 0, 1, 1, 0, 0, 0]);
    assert_eq!(counts(&reports[2]), [1, 0, 1, 0, 0, 0, 0]);
}

#[test]
fn tick_with_no_source_returns_an_empty_list_and_writes_no_row() {
    // R-787, D-124
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("pit.db");
    let store = Store::open(&path).unwrap();
    let cfg = config(&[]);
    let t = Transports {
        http: None,
        alpaca: None,
        file: None,
    };
    let reports = tick(&store, &cfg, &t, &FixedClock(now())).unwrap();
    assert!(reports.is_empty());
    for table in ["fetches", "payloads", "records"] {
        let sql = format!("SELECT COUNT(*), NULL FROM {table}");
        assert_eq!(rows(&path, &sql), vec![(0, None)], "{table}");
    }
}
