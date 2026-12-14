//! R-781 (D-124, D-249): `tick` fetches a request only when `last_fetch_ok` of the source and the
//! request key is older than `min_interval_minutes`; a failed fetch is retried at the next tick.

use std::cell::Cell;

use chrono::{DateTime, TimeZone, Utc};
use pt_config::config::{parse, Config};
use pt_config::sources::SourceCfg;
use pt_core::clock::FixedClock;
use pt_sources::error::SourcesError;
use pt_sources::tick::{tick, SourceReport, Transports};
use pt_sources::transport::{Fetched, Transport};
use pt_store::db::Store;
use rusqlite::Connection;

const BODY: &str = r#"{"observations":[{"id":"a1","realtime":"2024-03-01"}]}"#;

const CONFIG: &str = "[ingest]\nuser_agent = \"pt-test/1.0\"\n\n[[universe]]\nsymbol = \"SPY\"\nasset_class = \"equity\"\nshortable = true\n\n[[sources]]\nname = \"fred\"\ntransport = \"http\"\nhost = \"https://data.example.invalid\"\nrequest = \"/observations\"\nmin_interval_minutes = 60\nformat = \"json_rows\"\nrecord_kind = \"observation\"\nrows = \"/observations\"\nfields = { external_id = \"/id\", published_at = \"/realtime\" }\n";

/// Serves one status and counts the requests it receives.
struct Counting {
    status: Cell<u16>,
    sent: Cell<u32>,
}

impl Transport for Counting {
    fn get(&self, _source: &SourceCfg, _request: &str) -> Result<Fetched, SourcesError> {
        self.sent.set(self.sent.get() + 1);
        Ok(Fetched {
            status: self.status.get(),
            body: BODY.as_bytes().to_vec(),
        })
    }
}

fn config() -> Config {
    parse(CONFIG).expect("the fixture config parses")
}

fn at(hour: u32, minute: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2024, 3, 5, hour, minute, 0).unwrap()
}

fn serving(status: u16) -> Counting {
    Counting {
        status: Cell::new(status),
        sent: Cell::new(0),
    }
}

/// One tick of `cfg` at `instant` through `transport`.
fn tick_at(store: &Store, transport: &Counting, instant: DateTime<Utc>) -> Vec<SourceReport> {
    let transports = Transports {
        http: Some(transport),
        alpaca: None,
        file: None,
    };
    tick(store, &config(), &transports, &FixedClock(instant)).unwrap()
}

fn fetched_and_not_due(reports: &[SourceReport]) -> [u32; 2] {
    [reports[0].fetched, reports[0].not_due]
}

#[test]
fn ticks_inside_the_interval_send_nothing_and_the_tick_at_the_interval_fetches() {
    // R-781 acceptance: 10:00 fetches; 10:15 and 10:59 are not due; 11:00 (exactly) is due
    let store = Store::open_in_memory().unwrap();
    let transport = serving(200);
    let first = tick_at(&store, &transport, at(10, 0));
    assert_eq!(fetched_and_not_due(&first), [1, 0]);
    assert_eq!(transport.sent.get(), 1);
    let quarter = tick_at(&store, &transport, at(10, 15));
    assert_eq!(fetched_and_not_due(&quarter), [0, 1]);
    let last_minute = tick_at(&store, &transport, at(10, 59));
    assert_eq!(fetched_and_not_due(&last_minute), [0, 1]);
    assert_eq!(transport.sent.get(), 1);
    let due = tick_at(&store, &transport, at(11, 0));
    assert_eq!(fetched_and_not_due(&due), [1, 0]);
    assert_eq!(transport.sent.get(), 2);
}

#[test]
fn a_not_due_tick_reports_zero_in_every_other_count() {
    // R-781 edge row "repeated tick in the interval sends nothing"
    let store = Store::open_in_memory().unwrap();
    let transport = serving(200);
    tick_at(&store, &transport, at(10, 0));
    let report = &tick_at(&store, &transport, at(10, 15))[0];
    let expected = SourceReport {
        name: "fred".to_string(),
        fetched: 0,
        not_due: 1,
        payloads_new: 0,
        records_new: 0,
        duplicates: 0,
        rejected: 0,
        errors: 0,
    };
    assert_eq!(report, &expected);
}

#[test]
fn a_fetch_that_returned_500_is_fetched_again_at_the_next_tick() {
    // R-781 edge row "failed fetch is retried"
    let store = Store::open_in_memory().unwrap();
    let transport = serving(500);
    let failed = tick_at(&store, &transport, at(10, 0));
    assert_eq!(fetched_and_not_due(&failed), [1, 0]);
    assert_eq!(failed[0].errors, 1);
    let retried = tick_at(&store, &transport, at(10, 1));
    assert_eq!(fetched_and_not_due(&retried), [1, 0]);
    assert_eq!(transport.sent.get(), 2);
}

#[test]
fn the_due_check_reads_the_fetch_rows_keyed_by_the_request_text() {
    // R-781, D-249: every `fetches` row holds the request text in `request_key`
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("pit.db");
    let store = Store::open(&path).unwrap();
    let transport = serving(200);
    tick_at(&store, &transport, at(10, 0));
    tick_at(&store, &transport, at(10, 15));
    tick_at(&store, &transport, at(11, 0));
    let conn = Connection::open(&path).unwrap();
    let mut stmt = conn
        .prepare("SELECT request_key FROM fetches ORDER BY started_at")
        .unwrap();
    let keys: Vec<String> = stmt
        .query_map([], |r| r.get(0))
        .unwrap()
        .map(|k| k.unwrap())
        .collect();
    assert_eq!(keys, ["/observations", "/observations"]);
    assert_eq!(
        store.last_fetch_ok("fred", "/observations").unwrap(),
        Some(at(11, 0))
    );
}
