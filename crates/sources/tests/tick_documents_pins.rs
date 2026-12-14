//! R-987 (D-306, D-310): a `record` source sends one request per `external_id`, from the latest
//! stored version of its record, in byte order of `external_id`, once the record is available at
//! the clock reading, and stores a document record carrying the reading, the hash and no field.
//! Cards: none needed; the formulas are those of R-987. Every case passes on the code of S17.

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
use sha2::{Digest, Sha256};

/// Answers `/filings` with the body set for the tick, any other `/` text with `body of <text>`
/// and the status of the case (default 200), a text without a leading `/` with `Path`.
struct Fake {
    filings: RefCell<String>,
    status: BTreeMap<String, u16>,
    sent: RefCell<Vec<String>>,
}

impl Transport for Fake {
    fn get(&self, _source: &SourceCfg, request: &str) -> Result<Fetched, SourcesError> {
        self.sent.borrow_mut().push(request.to_string());
        if !request.starts_with('/') {
            return Err(SourcesError::Path(request.to_string()));
        }
        let body = match request {
            "/filings" => self.filings.borrow().clone(),
            other => format!("body of {other}"),
        };
        let status = self.status.get(request).copied().unwrap_or(200);
        Ok(Fetched {
            status,
            body: body.into_bytes(),
        })
    }
}

const HEAD: &str = r#"
[ingest]
user_agent = "pt-test/1.0"

[[universe]]
symbol = "SPY"
asset_class = "equity"
shortable = true
"#;

const FILINGS: &str = r#"
[[sources]]
name = "filings"
transport = "http"
host = "https://data.example.invalid"
request = "/filings"
format = "json_rows"
record_kind = "filing"
rows = "/filings"
fields = { external_id = "/id", published_at = "/filed", entity = "/who", document_url = "/url" }
"#;

const DOCS: &str = r#"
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

fn config(docs_first: bool) -> Config {
    let text = if docs_first {
        format!("{HEAD}{DOCS}{FILINGS}")
    } else {
        format!("{HEAD}{FILINGS}{DOCS}")
    };
    parse(&text).expect("the fixture config parses")
}

/// A filing row (`id`, `filed`, `url`); `who` is AAPL.
type Row<'a> = (&'a str, &'a str, &'a str);

fn body(rows: &[Row]) -> String {
    let texts: Vec<String> = rows
        .iter()
        .map(|(id, filed, url)| {
            format!(r#"{{"id":"{id}","filed":"{filed}","who":"AAPL","url":"{url}"}}"#)
        })
        .collect();
    format!(r#"{{"synthetic":true,"filings":[{}]}}"#, texts.join(","))
}

fn fake(rows: &[Row], status: &[(&str, u16)]) -> Fake {
    Fake {
        filings: RefCell::new(body(rows)),
        status: status.iter().map(|(k, v)| (k.to_string(), *v)).collect(),
        sent: RefCell::new(Vec::new()),
    }
}

fn t0() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2024, 3, 5, 10, 0, 0).unwrap()
}

/// One tick at `now`; every report, in the order of the config.
fn tick_all(
    store: &Store,
    transport: &Fake,
    now: DateTime<Utc>,
    docs_first: bool,
) -> Vec<SourceReport> {
    let transports = Transports {
        http: Some(transport),
        alpaca: None,
        file: None,
    };
    tick(store, &config(docs_first), &transports, &FixedClock(now)).unwrap()
}

/// The report of `docs` of a tick of the usual order (`filings` first).
fn tick_at(store: &Store, transport: &Fake, now: DateTime<Utc>) -> SourceReport {
    let mut reports = tick_all(store, transport, now, false);
    assert_eq!(reports[0].name, "filings");
    reports.remove(1)
}

/// The requests sent so far other than `/filings`.
fn doc_requests(transport: &Fake) -> Vec<String> {
    let sent = transport.sent.borrow();
    sent.iter().filter(|r| *r != "/filings").cloned().collect()
}

/// The document requests sent since `before` requests had been sent.
fn doc_requests_after(transport: &Fake, before: usize) -> Vec<String> {
    let sent = transport.sent.borrow();
    sent[before..]
        .iter()
        .filter(|r| *r != "/filings")
        .cloned()
        .collect()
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

fn stamp(t: DateTime<Utc>) -> String {
    t.format("%Y-%m-%dT%H:%M:%S.000000000Z").to_string()
}

fn zero(report: &SourceReport) -> [u32; 7] {
    [
        report.fetched,
        report.not_due,
        report.payloads_new,
        report.records_new,
        report.duplicates,
        report.rejected,
        report.errors,
    ]
}

const DOC_ROWS: &str =
    "SELECT kind || '|' || external_id FROM records WHERE source = 'docs' ORDER BY external_id";
const FILING_COUNT: &str = "SELECT CAST(COUNT(*) AS TEXT) FROM records WHERE source = 'filings'";

#[test]
fn a_document_record_carries_the_filing_entity_the_reading_the_hash_and_no_field() {
    // R-987 (1): kind, entity, published_at of the filing, received_at = available_at = reading
    let (dir, store) = open();
    let transport = fake(&[("x1", "2024-03-01", "/doc/x1")], &[]);
    tick_at(&store, &transport, t0());
    let row = "SELECT kind || '|' || external_id || '|' || entity || '|' || published_at || '|' || received_at || '|' || available_at || '|' || fields_json FROM records WHERE source = 'docs'";
    assert_eq!(
        column(&dir, row),
        [format!(
            "document|x1|AAPL|2024-03-02T04:59:59.000000000Z|{0}|{0}|{{}}",
            stamp(t0())
        )]
    );
    let hash: String = Sha256::digest(b"body of /doc/x1")
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    assert_eq!(hash.len(), 64);
    let sha = "SELECT sha256 FROM payloads WHERE source = 'docs' AND request_key = '/doc/x1'";
    assert_eq!(column(&dir, sha), std::slice::from_ref(&hash));
    let stored = "SELECT payload_sha256 FROM records WHERE source = 'docs'";
    assert_eq!(column(&dir, stored), [hash]);
    assert_eq!(doc_requests(&transport), ["/doc/x1"]);
}

#[test]
fn document_requests_are_sent_in_byte_order_of_external_id() {
    // R-987 (2): rows b, B, a are requested as B, a, b
    let (_dir, store) = open();
    let transport = fake(
        &[
            ("b", "2024-03-01", "/doc/b"),
            ("B", "2024-03-01", "/doc/B"),
            ("a", "2024-03-01", "/doc/a"),
        ],
        &[],
    );
    tick_at(&store, &transport, t0());
    assert_eq!(doc_requests(&transport), ["/doc/B", "/doc/a", "/doc/b"]);
}

#[test]
fn the_latest_version_of_a_record_gives_the_request_after_a_failed_document() {
    // R-987 (3): /doc/old answers 500, no record; the next version asks /doc/new only
    let (dir, store) = open();
    let transport = fake(&[("x1", "2024-03-01", "/doc/old")], &[("/doc/old", 500)]);
    tick_at(&store, &transport, t0());
    assert!(column(&dir, DOC_ROWS).is_empty());
    assert_eq!(doc_requests(&transport), ["/doc/old"]);
    *transport.filings.borrow_mut() = body(&[("x1", "2024-03-01", "/doc/new")]);
    let before = transport.sent.borrow().len();
    tick_at(&store, &transport, t0() + Duration::minutes(60));
    assert_eq!(doc_requests_after(&transport, before), ["/doc/new"]);
    assert_eq!(column(&dir, DOC_ROWS), ["document|x1"]);
    assert_eq!(column(&dir, FILING_COUNT), ["2"]);
}

#[test]
fn a_record_with_a_stored_document_is_not_requested_again_for_a_newer_version() {
    // R-987 (4): a third version after the document: no request, every count of docs 0
    let (dir, store) = open();
    let transport = fake(&[("x1", "2024-03-01", "/doc/old")], &[("/doc/old", 500)]);
    tick_at(&store, &transport, t0());
    *transport.filings.borrow_mut() = body(&[("x1", "2024-03-01", "/doc/new")]);
    tick_at(&store, &transport, t0() + Duration::minutes(60));
    *transport.filings.borrow_mut() = body(&[("x1", "2024-03-01", "/doc/newer")]);
    let before = transport.sent.borrow().len();
    let report = tick_at(&store, &transport, t0() + Duration::minutes(120));
    assert!(doc_requests_after(&transport, before).is_empty());
    assert_eq!(zero(&report), [0; 7]);
    assert_eq!(column(&dir, FILING_COUNT), ["3"]);
    assert_eq!(column(&dir, DOC_ROWS), ["document|x1"]);
}

#[test]
fn a_source_written_before_the_one_it_names_reads_no_record_at_the_first_tick() {
    // R-987 (5): docs before filings: nothing at T0; one minute later both requests, filings not due
    let (dir, store) = open();
    let transport = fake(
        &[
            ("x1", "2024-03-01", "/doc/x1"),
            ("x2", "2024-03-01", "/doc/x2"),
        ],
        &[],
    );
    let first = tick_all(&store, &transport, t0(), true);
    assert_eq!(first[0].name, "docs");
    assert_eq!(zero(&first[0]), [0; 7]);
    assert!(doc_requests(&transport).is_empty());
    let second = tick_all(&store, &transport, t0() + Duration::minutes(1), true);
    assert_eq!(doc_requests(&transport), ["/doc/x1", "/doc/x2"]);
    assert_eq!(second[1].name, "filings");
    assert_eq!(second[1].not_due, 1);
    assert_eq!(column(&dir, DOC_ROWS), ["document|x1", "document|x2"]);
}

#[test]
fn a_record_waits_until_the_clock_reaches_its_available_at() {
    // R-987 (6): published_at 2024-03-06T04:59:59Z; one second early: nothing; at it: the request
    let (dir, store) = open();
    let transport = fake(&[("x1", "2024-03-05", "/doc/x1")], &[]);
    let edge = Utc.with_ymd_and_hms(2024, 3, 6, 4, 59, 59).unwrap();
    tick_at(&store, &transport, t0());
    assert!(doc_requests(&transport).is_empty());
    tick_at(&store, &transport, edge - Duration::seconds(1));
    assert!(doc_requests(&transport).is_empty());
    tick_at(&store, &transport, edge);
    assert_eq!(doc_requests(&transport), ["/doc/x1"]);
    let row = "SELECT published_at || '|' || received_at FROM records WHERE source = 'docs'";
    assert_eq!(column(&dir, row), [format!("{0}|{0}", stamp(edge))]);
}
