//! R-988 (D-310): a `record` source applies the due check per `document_url`, requests a failed
//! document again at the next tick, counts a record without `document_url` in `rejected` at every
//! tick, and sends the `document_url` text as stored.
//! Cards: none needed; the formulas are those of R-988. Every case passes on the code of S17.

use std::cell::RefCell;
use std::collections::BTreeMap;

use chrono::{DateTime, Duration, TimeZone, Utc};
use pt_config::config::{parse, Config};
use pt_config::sources::SourceCfg;
use pt_core::clock::FixedClock;
use pt_sources::error::SourcesError;
use pt_sources::tick::{tick, SourceReport, Transports};
use pt_sources::transport::{Fetched, Transport};
use pt_store::db::Store;
use rusqlite::Connection;

/// Answers `/filings` with the body set, any other `/` text with `body of <text>` and the status
/// of the case (default 200), a text without a leading `/` with `Path`.
struct Fake {
    filings: String,
    status: RefCell<BTreeMap<String, u16>>,
    sent: RefCell<Vec<String>>,
}

impl Transport for Fake {
    fn get(&self, _source: &SourceCfg, request: &str) -> Result<Fetched, SourcesError> {
        self.sent.borrow_mut().push(request.to_string());
        if !request.starts_with('/') {
            return Err(SourcesError::Path(request.to_string()));
        }
        let body = match request {
            "/filings" => self.filings.clone(),
            other => format!("body of {other}"),
        };
        let status = self.status.borrow().get(request).copied().unwrap_or(200);
        Ok(Fetched {
            status,
            body: body.into_bytes(),
        })
    }
}

const CONFIG: &str = r#"
[ingest]
user_agent = "pt-test/1.0"

[[universe]]
symbol = "SPY"
asset_class = "equity"
shortable = true

[[sources]]
name = "filings"
transport = "http"
host = "https://data.example.invalid"
request = "/filings"
format = "json_rows"
record_kind = "filing"
rows = "/filings"
fields = { external_id = "/id", published_at = "/filed", entity = "/who", document_url = "/url" }

[[sources]]
name = "docs"
transport = "http"
host = "https://data.example.invalid"
request = "/doc"
for_each = "record"
of = "filings"
format = "document"
record_kind = "document"
"#;

fn config() -> Config {
    parse(CONFIG).expect("the fixture config parses")
}

/// A filing row (`id`, `url`); `filed` is a fixed day, `who` is AAPL; no `url` is a row without
/// that member.
type Row<'a> = (&'a str, Option<&'a str>);

fn body(rows: &[Row]) -> String {
    let row = |(id, url): &Row| match url {
        Some(url) => format!(r#"{{"id":"{id}","filed":"2024-03-01","who":"AAPL","url":"{url}"}}"#),
        None => format!(r#"{{"id":"{id}","filed":"2024-03-01","who":"AAPL"}}"#),
    };
    let texts: Vec<String> = rows.iter().map(row).collect();
    format!(r#"{{"synthetic":true,"filings":[{}]}}"#, texts.join(","))
}

fn fake(rows: &[Row], status: &[(&str, u16)]) -> Fake {
    Fake {
        filings: body(rows),
        status: RefCell::new(status.iter().map(|(k, v)| (k.to_string(), *v)).collect()),
        sent: RefCell::new(Vec::new()),
    }
}

fn t0() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2024, 3, 5, 10, 0, 0).unwrap()
}

/// One tick at `now`; the reports of `filings` and `docs`.
fn tick_both(store: &Store, transport: &Fake, now: DateTime<Utc>) -> (SourceReport, SourceReport) {
    let transports = Transports {
        http: Some(transport),
        alpaca: None,
        file: None,
    };
    let mut reports = tick(store, &config(), &transports, &FixedClock(now)).unwrap();
    assert_eq!(reports[0].name, "filings");
    assert_eq!(reports[1].name, "docs");
    let docs = reports.remove(1);
    (reports.remove(0), docs)
}

fn tick_at(store: &Store, transport: &Fake, now: DateTime<Utc>) -> SourceReport {
    tick_both(store, transport, now).1
}

/// The requests sent so far other than `/filings`.
fn doc_requests(transport: &Fake) -> Vec<String> {
    let sent = transport.sent.borrow();
    sent.iter().filter(|r| *r != "/filings").cloned().collect()
}

fn column(dir: &tempfile::TempDir, sql: &str) -> Vec<String> {
    let conn = Connection::open(dir.path().join("pit.db")).unwrap();
    let mut stmt = conn.prepare(sql).unwrap();
    let rows = stmt.query_map([], |r| r.get(0)).unwrap();
    rows.map(|v| v.unwrap()).collect()
}

fn open() -> (tempfile::TempDir, Store) {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("pit.db")).unwrap();
    (dir, store)
}

const DOC_IDS: &str = "SELECT external_id FROM records WHERE source = 'docs' ORDER BY external_id";
const DOC_FETCHES: &str =
    "SELECT request_key || '|' || status || '|' || IFNULL(error, '') FROM fetches WHERE source = 'docs'";

#[test]
fn a_shared_document_url_is_fetched_once_per_interval_and_due_exactly_at_60_minutes() {
    // R-988 (1): x1 and x2 share /doc/same; one fetch, then not_due, then due at the interval
    let (dir, store) = open();
    let transport = fake(&[("x1", Some("/doc/same")), ("x2", Some("/doc/same"))], &[]);
    let first = tick_at(&store, &transport, t0());
    assert_eq!(
        (
            first.fetched,
            first.not_due,
            first.payloads_new,
            first.records_new
        ),
        (1, 1, 1, 1)
    );
    assert_eq!(column(&dir, DOC_IDS), ["x1"]);
    let mid = tick_at(&store, &transport, t0() + Duration::minutes(30));
    assert_eq!((mid.fetched, mid.not_due), (0, 1));
    let due = tick_at(&store, &transport, t0() + Duration::minutes(60));
    assert_eq!((due.fetched, due.payloads_new, due.records_new), (1, 0, 1));
    assert_eq!(column(&dir, DOC_IDS), ["x1", "x2"]);
    let hashes = column(
        &dir,
        "SELECT payload_sha256 FROM records WHERE source = 'docs' ORDER BY external_id",
    );
    assert_eq!(hashes.len(), 2);
    assert_eq!(hashes[0], hashes[1]);
    assert_eq!(doc_requests(&transport), ["/doc/same", "/doc/same"]);
}

#[test]
fn a_document_that_answered_500_is_requested_again_one_minute_later() {
    // R-988 (2): failure at T0; status 200 at T0 + 1 minute is fetched while filings is not_due
    let (dir, store) = open();
    let transport = fake(&[("x1", Some("/doc/x1"))], &[("/doc/x1", 500)]);
    let first = tick_at(&store, &transport, t0());
    assert_eq!((first.fetched, first.errors, first.records_new), (1, 1, 0));
    assert!(column(&dir, DOC_IDS).is_empty());
    transport.status.borrow_mut().insert("/doc/x1".into(), 200);
    let (filings, docs) = tick_both(&store, &transport, t0() + Duration::minutes(1));
    assert_eq!(filings.not_due, 1);
    assert_eq!((docs.fetched, docs.errors, docs.records_new), (1, 0, 1));
    assert_eq!(column(&dir, DOC_IDS), ["x1"]);
    assert_eq!(doc_requests(&transport), ["/doc/x1", "/doc/x1"]);
}

#[test]
fn a_record_without_document_url_is_rejected_at_every_tick_and_never_fetched() {
    // R-988 (3): rejected 1, fetched 0, errors 0 at T0 and at T0 + 1 minute; no fetches row
    let (dir, store) = open();
    let transport = fake(&[("x3", None)], &[]);
    for minutes in [0, 1] {
        let report = tick_at(&store, &transport, t0() + Duration::minutes(minutes));
        assert_eq!((report.rejected, report.fetched, report.errors), (1, 0, 0));
    }
    assert!(doc_requests(&transport).is_empty());
    assert!(column(&dir, DOC_FETCHES).is_empty());
    assert!(column(&dir, DOC_IDS).is_empty());
}

#[test]
fn an_empty_document_url_is_a_path_error_at_every_tick() {
    // R-988 (4): fetched 1, errors 1 at both ticks; two fetches rows, empty key, status 0
    let (dir, store) = open();
    let transport = fake(&[("x4", Some(""))], &[]);
    for minutes in [0, 1] {
        let report = tick_at(&store, &transport, t0() + Duration::minutes(minutes));
        assert_eq!(
            (report.fetched, report.errors, report.records_new),
            (1, 1, 0)
        );
    }
    let error = SourcesError::Path(String::new()).to_string();
    assert_eq!(error, "invalid path: ");
    let expected = format!("|0|{error}");
    assert_eq!(column(&dir, DOC_FETCHES), [expected.clone(), expected]);
    assert!(column(&dir, DOC_IDS).is_empty());
}

#[test]
fn a_document_url_is_sent_and_keyed_as_stored() {
    // R-988 (5): a space, `{from}` and `é` stay unchanged in the request and in both keys
    let (dir, store) = open();
    let url = "/doc/a b?x={from}&y=é";
    let transport = fake(&[("x5", Some(url))], &[]);
    let report = tick_at(&store, &transport, t0());
    assert_eq!(
        (report.fetched, report.errors, report.records_new),
        (1, 0, 1)
    );
    assert_eq!(doc_requests(&transport), [url]);
    assert_eq!(
        column(
            &dir,
            "SELECT request_key FROM fetches WHERE source = 'docs'"
        ),
        [url]
    );
    assert_eq!(
        column(
            &dir,
            "SELECT request_key FROM payloads WHERE source = 'docs'"
        ),
        [url]
    );
}
