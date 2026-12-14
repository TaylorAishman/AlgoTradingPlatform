//! R-986 (D-309): pins of `tick` on the entity of a record, on a request that cannot be built,
//! and on the one clock reading per request. Cards: none; values from R-986.

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::path::Path;

use chrono::{DateTime, Duration, TimeZone, Utc};
use pt_config::config::{parse, Config};
use pt_config::sources::SourceCfg;
use pt_core::clock::{Clock, FixedClock};
use pt_sources::error::SourcesError;
use pt_sources::tick::{tick, SourceReport, Transports};
use pt_sources::transport::{Fetched, Transport};
use pt_store::db::Store;
use pt_store::pit::{RecordKind, RecordQuery, RecordRow};
use rusqlite::Connection;

/// Records each request and answers 200 with `body`, or, without one, with a row whose `id` is
/// the request text.
struct Fake {
    sent: RefCell<Vec<String>>,
    body: Option<String>,
}

impl Transport for Fake {
    fn get(&self, _source: &SourceCfg, request: &str) -> Result<Fetched, SourcesError> {
        self.sent.borrow_mut().push(request.to_string());
        let body = self.body.clone().unwrap_or_else(|| {
            format!(r#"{{"synthetic":true,"rows":[{{"id":"{request}","at":"2024-03-01"}}]}}"#)
        });
        Ok(Fetched {
            status: 200,
            body: body.into_bytes(),
        })
    }
}

/// A clock whose n-th reading, n from 0, is 2024-03-05T10:00:00Z plus n seconds.
struct Counting {
    reads: Cell<i64>,
}

impl Clock for Counting {
    fn now_utc(&self) -> DateTime<Utc> {
        let n = self.reads.get();
        self.reads.set(n + 1);
        noon() + Duration::seconds(n)
    }
}

fn noon() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2024, 3, 5, 10, 0, 0).unwrap()
}

fn fake(body: Option<&str>) -> Fake {
    Fake {
        sent: RefCell::new(Vec::new()),
        body: body.map(str::to_string),
    }
}

/// The config of R-986: one universe symbol, one source `src`, and `extra` lines of the source.
fn config(extra: &str, fields: &str) -> Config {
    let text = format!(
        "[ingest]\nuser_agent = \"pt-test/1.0\"\n\n[[universe]]\nsymbol = \"SPY\"\nasset_class = \"equity\"\nshortable = true\n\n[[sources]]\nname = \"src\"\ntransport = \"http\"\nhost = \"https://data.example.invalid\"\nformat = \"json_rows\"\nrecord_kind = \"observation\"\nrows = \"/rows\"\nmin_interval_minutes = 60\n{extra}\nfields = {{ external_id = \"/id\", published_at = \"/at\"{fields} }}\n"
    );
    parse(&text).expect("the fixture config parses")
}

fn open() -> (tempfile::TempDir, Store) {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("pit.db")).unwrap();
    (dir, store)
}

fn run(store: &Store, cfg: &Config, transport: &Fake, clock: &dyn Clock) -> SourceReport {
    let transports = Transports {
        http: Some(transport),
        alpaca: None,
        file: None,
    };
    tick(store, cfg, &transports, clock).unwrap().remove(0)
}

fn records(store: &Store) -> Vec<RecordRow> {
    let query = RecordQuery {
        kind: RecordKind::Observation,
        entity: None,
        cut: Utc.with_ymd_and_hms(2030, 1, 1, 0, 0, 0).unwrap(),
        available_from: None,
        limit: 100,
    };
    let mut rows = store.records_before(&query).unwrap();
    rows.sort_by(|a, b| a.external_id.cmp(&b.external_id));
    rows
}

fn fetch_rows(dir: &tempfile::TempDir) -> Vec<(String, String)> {
    let conn = Connection::open(dir.path().join("pit.db")).unwrap();
    let mut stmt = conn
        .prepare("SELECT request_key, started_at FROM fetches ORDER BY request_key")
        .unwrap();
    let rows = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap();
    rows.map(|v| v.unwrap()).collect()
}

fn fields(row: &RecordRow) -> BTreeMap<String, String> {
    serde_json::from_str(&row.fields_json).unwrap()
}

fn at(text: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(text)
        .unwrap()
        .with_timezone(&Utc)
}

const ROWS: &str = r#"{"synthetic":true,"rows":[{"id":"r1","at":"2024-03-01","who":"AAPL"},{"id":"r2","at":"2024-03-01"},{"id":"r3","at":"2024-03-01","who":""}]}"#;

fn assert_nothing_sent(dir: &Path, transport: &Fake) {
    assert!(transport.sent.borrow().is_empty());
    let conn = Connection::open(dir.join("pit.db")).unwrap();
    let n: i64 = conn
        .query_row("SELECT COUNT(*) FROM fetches", [], |r| r.get(0))
        .unwrap();
    assert_eq!(n, 0);
}

#[test]
fn a_once_source_gives_a_record_its_mapped_entity_only_when_the_row_holds_one() {
    // R-986 (1): row with a value, row without, row with an empty text
    let (_dir, store) = open();
    let cfg = config("request = \"/x\"", ", entity = \"/who\"");
    let transport = fake(Some(ROWS));
    let report = run(&store, &cfg, &transport, &FixedClock(noon()));
    assert_eq!((report.records_new, report.rejected), (3, 0));
    let rows = records(&store);
    assert_eq!(rows.len(), 3);
    assert_eq!(rows[0].external_id, "r1");
    assert_eq!(rows[0].entity, "AAPL");
    assert_eq!(fields(&rows[0])["entity"], "AAPL");
    assert_eq!(rows[1].external_id, "r2");
    assert_eq!(rows[1].entity, "src");
    assert!(!fields(&rows[1]).contains_key("entity"));
    assert_eq!(rows[2].external_id, "r3");
    assert_eq!(rows[2].entity, "");
}

#[test]
fn a_series_source_keeps_the_series_value_as_entity_over_a_mapped_entity() {
    // R-986 (2): the entity is the series value; the stored fields keep the mapped value
    let (_dir, store) = open();
    let cfg = config(
        "for_each = \"series\"\nseries = [\"A\"]\nrequest = \"/x?s={series}\"",
        ", entity = \"/who\"",
    );
    let body = r#"{"synthetic":true,"rows":[{"id":"r1","at":"2024-03-01","who":"AAPL"}]}"#;
    let transport = fake(Some(body));
    let report = run(&store, &cfg, &transport, &FixedClock(noon()));
    assert_eq!(report.records_new, 1);
    let rows = records(&store);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].entity, "A");
    assert_eq!(fields(&rows[0])["entity"], "AAPL");
}

#[test]
fn an_unfilled_symbol_placeholder_counts_one_error_each_tick_and_sends_nothing() {
    // R-986 (3): `{symbol}` in a source without a fan-out
    let (dir, store) = open();
    let cfg = config("request = \"/x?s={symbol}\"", "");
    let transport = fake(None);
    let first = run(&store, &cfg, &transport, &FixedClock(noon()));
    assert_eq!(
        (
            first.errors,
            first.fetched,
            first.not_due,
            first.records_new
        ),
        (1, 0, 0, 0)
    );
    assert_nothing_sent(dir.path(), &transport);
    let later = FixedClock(noon() + Duration::minutes(1));
    let second = run(&store, &cfg, &transport, &later);
    assert_eq!(second.errors, 1);
    assert_nothing_sent(dir.path(), &transport);
}

#[test]
fn a_cik_placeholder_in_a_series_source_counts_one_error_per_series_value() {
    // R-986 (4): two series values, two errors, nothing sent
    let (dir, store) = open();
    let cfg = config(
        "for_each = \"series\"\nseries = [\"A\", \"B\"]\nrequest = \"/x?c={cik}\"",
        "",
    );
    let transport = fake(None);
    let report = run(&store, &cfg, &transport, &FixedClock(noon()));
    assert_eq!((report.errors, report.fetched), (2, 0));
    assert_nothing_sent(dir.path(), &transport);
}

#[test]
fn a_lookback_that_leaves_the_calendar_counts_one_error_and_sends_nothing() {
    // R-986 (5): `lookback_days = 4294967295` is accepted by `parse`, the request cannot be built
    let (dir, store) = open();
    let cfg = config("request = \"/x\"\nlookback_days = 4294967295", "");
    let transport = fake(None);
    let report = run(&store, &cfg, &transport, &FixedClock(noon()));
    assert_eq!((report.errors, report.fetched), (1, 0));
    assert_nothing_sent(dir.path(), &transport);
}

#[test]
fn each_request_reads_the_clock_once_and_a_not_due_request_reads_it_too() {
    // R-986 (6): started_at and received_at of a request are one reading
    let (dir, store) = open();
    let cfg = config(
        "for_each = \"series\"\nseries = [\"A\", \"B\"]\nrequest = \"/x?s={series}\"",
        "",
    );
    let transport = fake(None);
    let clock = Counting {
        reads: Cell::new(0),
    };
    let first = run(&store, &cfg, &transport, &clock);
    assert_eq!((first.fetched, first.records_new), (2, 2));
    assert_eq!(clock.reads.get(), 2);
    let started = fetch_rows(&dir);
    assert_eq!(started.len(), 2);
    assert_eq!(started[0].0, "/x?s=A");
    assert_eq!(at(&started[0].1), at("2024-03-05T10:00:00Z"));
    assert_eq!(started[1].0, "/x?s=B");
    assert_eq!(at(&started[1].1), at("2024-03-05T10:00:01Z"));
    let rows = records(&store);
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].entity, "A");
    assert_eq!(rows[0].received_at, at("2024-03-05T10:00:00Z"));
    assert_eq!(rows[1].entity, "B");
    assert_eq!(rows[1].received_at, at("2024-03-05T10:00:01Z"));
    let second = run(&store, &cfg, &transport, &clock);
    assert_eq!((second.not_due, second.fetched), (2, 0));
    assert_eq!(clock.reads.get(), 4);
}
