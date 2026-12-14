//! R-783 (S1-R65): a repeated due `tick` over an unchanged body adds no payload and no record;
//! a changed row is stored as a new version next to the old one.

use std::cell::RefCell;

use chrono::{DateTime, TimeZone, Utc};
use pt_config::config::{parse, Config};
use pt_config::sources::SourceCfg;
use pt_core::clock::FixedClock;
use pt_sources::error::SourcesError;
use pt_sources::tick::{tick, SourceReport, Transports};
use pt_sources::transport::{Fetched, Transport};
use pt_store::db::Store;
use rusqlite::Connection;

const FIRST_BODY: &str = r#"{"observations":[{"id":"a1","realtime":"2024-03-01","value":1},{"id":"a2","realtime":"2024-03-01","value":2}]}"#;
const CHANGED_BODY: &str = r#"{"observations":[{"id":"a1","realtime":"2024-03-01","value":9},{"id":"a2","realtime":"2024-03-01","value":2}]}"#;

const CONFIG: &str = "[ingest]\nuser_agent = \"pt-test/1.0\"\n\n[[universe]]\nsymbol = \"SPY\"\nasset_class = \"equity\"\nshortable = true\n\n[[sources]]\nname = \"fred\"\ntransport = \"http\"\nhost = \"https://data.example.invalid\"\nrequest = \"/observations\"\nmin_interval_minutes = 60\nformat = \"json_rows\"\nrecord_kind = \"observation\"\nrows = \"/observations\"\nfields = { external_id = \"/id\", published_at = \"/realtime\", value = \"/value\" }\n";

/// Answers every request with status 200 and the body it currently holds.
struct Serving {
    held: RefCell<String>,
}

impl Transport for Serving {
    fn get(&self, _source: &SourceCfg, _request: &str) -> Result<Fetched, SourcesError> {
        Ok(Fetched {
            status: 200,
            body: self.held.borrow().as_bytes().to_vec(),
        })
    }
}

fn config() -> Config {
    parse(CONFIG).expect("the fixture config parses")
}

fn at(hour: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2024, 3, 5, hour, 0, 0).unwrap()
}

/// One tick at `hour`:00 on 2024-03-05; returns the report of the only source.
fn tick_at(store: &Store, transport: &Serving, hour: u32) -> SourceReport {
    let transports = Transports {
        http: Some(transport),
        alpaca: None,
        file: None,
    };
    let mut reports = tick(store, &config(), &transports, &FixedClock(at(hour))).unwrap();
    reports.remove(0)
}

/// The counts of R-783 as (payloads_new, records_new, duplicates).
fn counts(report: &SourceReport) -> [u32; 3] {
    [report.payloads_new, report.records_new, report.duplicates]
}

fn count_rows(path: &std::path::Path, sql: &str) -> i64 {
    Connection::open(path)
        .unwrap()
        .query_row(sql, [], |r| r.get(0))
        .unwrap()
}

#[test]
fn a_second_due_tick_over_the_same_body_reports_two_duplicates_and_stores_nothing() {
    // R-783 acceptance: `payloads_new 0, records_new 0, duplicates 2`; S1-R65
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("pit.db");
    let store = Store::open(&path).unwrap();
    let transport = Serving {
        held: RefCell::new(FIRST_BODY.to_string()),
    };
    assert_eq!(counts(&tick_at(&store, &transport, 10)), [1, 2, 0]);
    let repeat = tick_at(&store, &transport, 11);
    assert_eq!(repeat.fetched, 1);
    assert_eq!(counts(&repeat), [0, 0, 2]);
    assert_eq!(count_rows(&path, "SELECT COUNT(*) FROM payloads"), 1);
    assert_eq!(count_rows(&path, "SELECT COUNT(*) FROM records"), 2);
}

#[test]
fn a_changed_value_adds_one_payload_and_one_record_version_and_keeps_the_old_one() {
    // R-783 acceptance: `payloads_new 1, records_new 1, duplicates 1`; both versions of `a1`
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("pit.db");
    let store = Store::open(&path).unwrap();
    let transport = Serving {
        held: RefCell::new(FIRST_BODY.to_string()),
    };
    tick_at(&store, &transport, 10);
    *transport.held.borrow_mut() = CHANGED_BODY.to_string();
    assert_eq!(counts(&tick_at(&store, &transport, 11)), [1, 1, 1]);
    assert_eq!(count_rows(&path, "SELECT COUNT(*) FROM payloads"), 2);
    assert_eq!(count_rows(&path, "SELECT COUNT(*) FROM records"), 3);
    let a1_versions = "SELECT COUNT(DISTINCT content_sha256) FROM records WHERE external_id = 'a1'";
    assert_eq!(count_rows(&path, a1_versions), 2);
}
