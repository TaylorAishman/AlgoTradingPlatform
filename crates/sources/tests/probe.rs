//! R-788 (D-130): `probe` returns the shape of the first response of a source and stores nothing.
//! Cards: none; the body is that of R-772 and the expected text is `shape` of it.

use std::cell::RefCell;

use chrono::{DateTime, TimeZone, Utc};
use pt_config::config::{parse, Config};
use pt_config::sources::SourceCfg;
use pt_core::clock::FixedClock;
use pt_sources::error::SourcesError;
use pt_sources::extract::shape;
use pt_sources::tick::{probe, Transports};
use pt_sources::transport::{Fetched, Transport};
use pt_store::db::Store;
use rusqlite::Connection;

const BODY: &str = r#"{"synthetic":true,"observations":[{"id":"a1","realtime":"2024-03-01","date":"2024-02-01","value":"3.1"},{"id":"a2","realtime":"2024-03-01","date":"2024-03-01","value":7}]}"#;

/// Records each request and answers `status` with `BODY`.
struct Recording {
    status: u16,
    sent: RefCell<Vec<String>>,
}

impl Transport for Recording {
    fn get(&self, _source: &SourceCfg, request: &str) -> Result<Fetched, SourcesError> {
        self.sent.borrow_mut().push(request.to_string());
        Ok(Fetched {
            status: self.status,
            body: BODY.as_bytes().to_vec(),
        })
    }
}

fn recording(status: u16) -> Recording {
    Recording {
        status,
        sent: RefCell::new(Vec::new()),
    }
}

fn config(for_each: &str, extra: &str) -> Config {
    let text = format!("[ingest]\nuser_agent = \"pt-test/1.0\"\n\n[[universe]]\nsymbol = \"SPY\"\nasset_class = \"equity\"\nshortable = true\n\n[[sources]]\nname = \"s\"\ntransport = \"http\"\nhost = \"https://data.example.invalid\"\nrequest = \"/s?id={{series}}&from={{from}}&to={{to}}\"\nfor_each = \"{for_each}\"\nlookback_days = 7\nmin_interval_minutes = 60\nformat = \"json_rows\"\nrecord_kind = \"observation\"\nrows = \"/observations\"\nfields = {{ external_id = \"/id\", published_at = \"/realtime\" }}\n{extra}");
    parse(&text).expect("the fixture config parses")
}

fn noon() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2024, 3, 5, 12, 0, 0).unwrap()
}

fn probe_of(cfg: &Config, transport: &Recording, name: &str) -> Result<String, SourcesError> {
    let transports = Transports {
        http: Some(transport),
        alpaca: None,
        file: None,
    };
    probe(cfg, &transports, name, &FixedClock(noon()))
}

/// The number of rows of `table` in the database at `path`.
fn rows_in(path: &std::path::Path, table: &str) -> i64 {
    Connection::open(path)
        .unwrap()
        .query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |r| r.get(0))
        .unwrap()
}

#[test]
fn returns_the_shape_of_the_first_response() {
    // R-788: the result equals `shape(body)`
    let cfg = config("series", "series = [\"A\"]\n");
    let text = probe_of(&cfg, &recording(200), "s").unwrap();
    assert_eq!(text, shape(BODY.as_bytes()).unwrap());
}

#[test]
fn writes_no_row_to_fetches_payloads_or_records() {
    // R-788: the store opened beside the probe stays empty
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("pit.db");
    let _store = Store::open(&path).unwrap();
    let cfg = config("series", "series = [\"A\"]\n");
    probe_of(&cfg, &recording(200), "s").unwrap();
    let counts = ["fetches", "payloads", "records"].map(|table| rows_in(&path, table));
    assert_eq!(counts, [0, 0, 0]);
}

#[test]
fn an_unknown_source_is_unknown_source_and_sends_nothing() {
    // R-788
    let cfg = config("series", "series = [\"A\"]\n");
    let transport = recording(200);
    let result = probe_of(&cfg, &transport, "nope");
    assert_eq!(result, Err(SourcesError::UnknownSource("nope".to_string())));
    assert!(transport.sent.borrow().is_empty());
}

#[test]
fn a_404_response_is_status_404() {
    // R-788
    let cfg = config("series", "series = [\"A\"]\n");
    let result = probe_of(&cfg, &recording(404), "s");
    assert_eq!(result, Err(SourcesError::Status(404)));
}

#[test]
fn a_series_source_sends_only_the_request_of_its_first_series() {
    // R-788, R-785: 12:00Z is New York 2024-03-05; lookback 7 days
    let cfg = config("series", "series = [\"A\", \"B\"]\n");
    let transport = recording(200);
    probe_of(&cfg, &transport, "s").unwrap();
    assert_eq!(
        *transport.sent.borrow(),
        ["/s?id=A&from=2024-02-27&to=2024-03-05"]
    );
}
