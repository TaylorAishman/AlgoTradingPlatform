//! R-786 (D-130, D-249, D-252, S165-I03): a `for_each = "record"` source fetches one body per
//! record of the source named by `of` and stores a `document` record; the key is the `document_url`.
//! Cards: none needed; the formulas are those of R-786. The tick moves 60 minutes to be due (R-781).

use std::cell::RefCell;
use std::collections::BTreeMap;

use chrono::{DateTime, TimeZone, Utc};
use pt_config::config::{parse, Config};
use pt_config::sources::SourceCfg;
use pt_core::clock::FixedClock;
use pt_sources::error::SourcesError;
use pt_sources::tick::{tick, SourceReport, Transports};
use pt_sources::transport::{Fetched, Transport};
use pt_store::db::Store;
use rusqlite::Connection;

/// Answers `/filings` with `filings`, any other path with a body of its own text and the status
/// in `status` (default 200); a text without a leading `/` is refused as `HttpTransport` does.
struct Fake {
    filings: String,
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
            "/filings" => self.filings.clone(),
            other => format!("body of {other}"),
        };
        let status = self.status.get(request).copied().unwrap_or(200);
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

/// A `filings` body of rows (id, document_url text or none).
fn filings(rows: &[(&str, Option<&str>)]) -> String {
    let row = |(id, url): &(&str, Option<&str>)| match url {
        Some(url) => format!(r#"{{"id":"{id}","filed":"2024-03-01","who":"AAPL","url":"{url}"}}"#),
        None => format!(r#"{{"id":"{id}","filed":"2024-03-01","who":"AAPL"}}"#),
    };
    let texts: Vec<String> = rows.iter().map(row).collect();
    format!(r#"{{"filings":[{}]}}"#, texts.join(","))
}

fn fake(rows: &[(&str, Option<&str>)], status: &[(&str, u16)]) -> Fake {
    Fake {
        filings: filings(rows),
        status: status.iter().map(|(k, v)| (k.to_string(), *v)).collect(),
        sent: RefCell::new(Vec::new()),
    }
}

fn at(hour: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2024, 3, 5, hour, 0, 0).unwrap()
}

/// One tick of the fixture at `now`; the report of `docs`, the second source.
fn tick_at(store: &Store, transport: &Fake, now: DateTime<Utc>) -> SourceReport {
    let transports = Transports {
        http: Some(transport),
        alpaca: None,
        file: None,
    };
    let mut reports = tick(store, &config(), &transports, &FixedClock(now)).unwrap();
    assert_eq!(reports[0].name, "filings");
    reports.remove(1)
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

const DOCUMENTS: &str = "SELECT d.kind || '|' || d.external_id || '|' || d.entity || '|' || (d.published_at = f.published_at) FROM records d JOIN records f ON f.source = 'filings' AND f.external_id = d.external_id WHERE d.source = 'docs' ORDER BY d.external_id";

#[test]
fn each_record_with_a_document_url_stores_one_document_and_is_not_requested_again() {
    // R-786 acceptance, D-249: two documents of their filing's entity and published_at; key = url
    let (dir, store) = open();
    let transport = fake(&[("x1", Some("/doc/x1")), ("x2", Some("/doc/x2"))], &[]);
    let first = tick_at(&store, &transport, at(15));
    assert_eq!((first.fetched, first.records_new, first.errors), (2, 2, 0));
    assert_eq!(doc_requests(&transport), ["/doc/x1", "/doc/x2"]);
    assert_eq!(
        column(&dir, DOCUMENTS),
        ["document|x1|AAPL|1", "document|x2|AAPL|1"]
    );
    let keys = "SELECT request_key FROM {} WHERE source = 'docs' ORDER BY request_key";
    for table in ["fetches", "payloads"] {
        assert_eq!(
            column(&dir, &keys.replace("{}", table)),
            ["/doc/x1", "/doc/x2"]
        );
    }
    let bodies =
        "SELECT CAST(body AS TEXT) FROM payloads WHERE source = 'docs' ORDER BY request_key";
    assert_eq!(column(&dir, bodies), ["body of /doc/x1", "body of /doc/x2"]);
    let second = tick_at(&store, &transport, at(16));
    assert_eq!((second.fetched, second.records_new), (0, 0));
    assert_eq!(doc_requests(&transport).len(), 2);
}

#[test]
fn a_document_url_that_answers_500_stores_nothing_and_is_requested_on_the_next_due_tick() {
    // R-786: a failing document_url stores no record; requested again at the next due tick
    let (dir, store) = open();
    let transport = fake(
        &[("x1", Some("/doc/x1")), ("x2", Some("/doc/x2"))],
        &[("/doc/x2", 500)],
    );
    let first = tick_at(&store, &transport, at(15));
    assert_eq!((first.fetched, first.records_new, first.errors), (2, 1, 1));
    assert_eq!(column(&dir, DOCUMENTS), ["document|x1|AAPL|1"]);
    let second = tick_at(&store, &transport, at(16));
    assert_eq!((second.fetched, second.errors), (1, 1));
    assert_eq!(doc_requests(&transport), ["/doc/x1", "/doc/x2", "/doc/x2"]);
}

#[test]
fn a_record_without_document_url_is_counted_rejected_and_sends_nothing() {
    // R-786: a record without document_url is counted in `rejected`
    let (dir, store) = open();
    let transport = fake(&[("x1", None), ("x2", Some("/doc/x2"))], &[]);
    let report = tick_at(&store, &transport, at(15));
    assert_eq!(
        (report.fetched, report.records_new, report.rejected),
        (1, 1, 1)
    );
    assert_eq!(doc_requests(&transport), ["/doc/x2"]);
    assert_eq!(column(&dir, DOCUMENTS), ["document|x2|AAPL|1"]);
}

#[test]
fn a_document_url_the_transport_refuses_as_a_path_is_an_error_and_is_requested_again() {
    // R-786 (D-252, Revision 17): `invalid path: <text>`, status 0, no record, again when due
    let (dir, store) = open();
    let transport = fake(&[("x1", Some("doc/x1"))], &[]);
    let first = tick_at(&store, &transport, at(15));
    assert_eq!((first.fetched, first.errors, first.records_new), (1, 1, 0));
    let rows =
        "SELECT request_key || '|' || status || '|' || error FROM fetches WHERE source = 'docs'";
    assert_eq!(column(&dir, rows), ["doc/x1|0|invalid path: doc/x1"]);
    assert!(column(&dir, DOCUMENTS).is_empty());
    let second = tick_at(&store, &transport, at(16));
    assert_eq!((second.fetched, second.errors), (1, 1));
    assert_eq!(doc_requests(&transport), ["doc/x1", "doc/x1"]);
}
