//! R-785 (D-130, D-138, D-249): `tick` sends one request per series, universe symbol or stock;
//! the key holds the fan-out value and keeps `{from}` and `{to}`. Cards: none; formulas from R-785.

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

/// Records each request and answers 200 with a body that is different for each request.
struct Recording {
    sent: RefCell<Vec<String>>,
}

impl Transport for Recording {
    fn get(&self, _source: &SourceCfg, request: &str) -> Result<Fetched, SourcesError> {
        self.sent.borrow_mut().push(request.to_string());
        let body = format!(r#"{{"observations":[{{"id":"{request}","realtime":"2024-03-01"}}]}}"#);
        Ok(Fetched {
            status: 200,
            body: body.into_bytes(),
        })
    }
}

const HEAD: &str = "[ingest]\nuser_agent = \"pt-test/1.0\"\n\n[[universe]]\nsymbol = \"SPY\"\nasset_class = \"equity\"\nshortable = true\n\n[[universe]]\nsymbol = \"QQQ\"\nasset_class = \"equity\"\nshortable = true\n";

/// A config with one source `s` that fans out as `for_each` and sends `request`.
fn config(for_each: &str, request: &str, extra: &str) -> Config {
    let source = format!("\n[[sources]]\nname = \"s\"\ntransport = \"http\"\nhost = \"https://data.example.invalid\"\nrequest = \"{request}\"\nfor_each = \"{for_each}\"\nlookback_days = 7\nmin_interval_minutes = 60\nformat = \"json_rows\"\nrecord_kind = \"observation\"\nrows = \"/observations\"\nfields = {{ external_id = \"/id\", published_at = \"/realtime\" }}\n{extra}");
    parse(&format!("{HEAD}{source}")).expect("the fixture config parses")
}

fn stock(symbol: &str, cik: &str) -> String {
    format!("\n[[stocks]]\nsymbol = \"{symbol}\"\ncik = \"{cik}\"\nsic = 3571\n")
}

fn series(names: &str) -> String {
    format!("series = [{names}]\n")
}

fn instant(day: u32, hour: u32, minute: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2024, 3, day, hour, minute, 0).unwrap()
}

/// One tick of `cfg` at `at` through `transport`; the first (only) report.
fn tick_at(store: &Store, cfg: &Config, transport: &Recording, at: DateTime<Utc>) -> SourceReport {
    let transports = Transports {
        http: Some(transport),
        alpaca: None,
        file: None,
    };
    tick(store, cfg, &transports, &FixedClock(at))
        .unwrap()
        .remove(0)
}

fn recording() -> Recording {
    Recording {
        sent: RefCell::new(Vec::new()),
    }
}

/// The first column of `sql` as text, over the database at `path`.
fn column(path: &std::path::Path, sql: &str) -> Vec<String> {
    let conn = Connection::open(path).unwrap();
    let mut stmt = conn.prepare(sql).unwrap();
    let rows = stmt.query_map([], |r| r.get(0)).unwrap();
    rows.map(|v| v.unwrap()).collect()
}

fn open() -> (tempfile::TempDir, Store) {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("pit.db")).unwrap();
    (dir, store)
}

fn db(dir: &tempfile::TempDir) -> std::path::PathBuf {
    dir.path().join("pit.db")
}

#[test]
fn a_series_source_sends_one_request_per_series_keyed_without_the_dates() {
    // R-785 / D-249 acceptance: 04:45Z is New York 2024-03-04; keys keep {from} and {to}
    let (dir, store) = open();
    let cfg = config(
        "series",
        "/s?id={series}&from={from}&to={to}",
        &series("\"A\", \"B\""),
    );
    let transport = recording();
    let first = tick_at(&store, &cfg, &transport, instant(5, 4, 45));
    assert_eq!((first.fetched, first.not_due, first.records_new), (2, 0, 2));
    assert_eq!(
        *transport.sent.borrow(),
        [
            "/s?id=A&from=2024-02-26&to=2024-03-04",
            "/s?id=B&from=2024-02-26&to=2024-03-04"
        ]
    );
    let keys = ["/s?id=A&from={from}&to={to}", "/s?id=B&from={from}&to={to}"];
    let order = " ORDER BY request_key";
    assert_eq!(
        column(
            &db(&dir),
            &format!("SELECT request_key FROM fetches{order}")
        ),
        keys
    );
    assert_eq!(
        column(
            &db(&dir),
            &format!("SELECT request_key FROM payloads{order}")
        ),
        keys
    );
    let entities = column(&db(&dir), "SELECT entity FROM records ORDER BY entity");
    assert_eq!(entities, ["A", "B"]);
    // 05:15Z is New York 2024-03-05, 30 minutes on: not due, same keys
    let early = tick_at(&store, &cfg, &transport, instant(5, 5, 15));
    assert_eq!((early.fetched, early.not_due), (0, 2));
    assert_eq!(transport.sent.borrow().len(), 2);
    let due = tick_at(&store, &cfg, &transport, instant(5, 5, 45));
    assert_eq!((due.fetched, due.not_due), (2, 0));
    assert_eq!(
        transport.sent.borrow()[2..],
        [
            "/s?id=A&from=2024-02-27&to=2024-03-05",
            "/s?id=B&from=2024-02-27&to=2024-03-05"
        ]
    );
    let sql = "SELECT request_key FROM fetches ORDER BY started_at DESC, request_key LIMIT 2";
    assert_eq!(column(&db(&dir), sql), keys);
}

#[test]
fn a_series_value_is_percent_encoded_in_the_request_and_in_the_key() {
    // R-785 edge "A B": key /s?id=A%20B&from={from}&to={to}; the entity is the series as written
    let (dir, store) = open();
    let cfg = config(
        "series",
        "/s?id={series}&from={from}&to={to}",
        &series("\"A B\""),
    );
    let transport = recording();
    tick_at(&store, &cfg, &transport, instant(5, 4, 45));
    assert_eq!(
        *transport.sent.borrow(),
        ["/s?id=A%20B&from=2024-02-26&to=2024-03-04"]
    );
    let sql = "SELECT request_key FROM fetches";
    assert_eq!(column(&db(&dir), sql), ["/s?id=A%20B&from={from}&to={to}"]);
    assert_eq!(column(&db(&dir), "SELECT entity FROM records"), ["A B"]);
}

#[test]
fn a_stock_source_sends_one_request_per_stock_with_cik_and_symbol_filled() {
    // R-785: {cik} and {symbol} filled; entity is the symbol; the key equals the request (no {from}, {to})
    let (dir, store) = open();
    let stocks = format!(
        "{}{}",
        stock("SPY", "0000320193"),
        stock("QQQ", "0001067983")
    );
    let cfg = config("stock", "/f?cik={cik}&sym={symbol}", &stocks);
    let transport = recording();
    let report = tick_at(&store, &cfg, &transport, instant(5, 15, 0));
    assert_eq!((report.fetched, report.records_new), (2, 2));
    let expected = ["/f?cik=0000320193&sym=SPY", "/f?cik=0001067983&sym=QQQ"];
    assert_eq!(*transport.sent.borrow(), expected);
    let sql = "SELECT request_key FROM fetches ORDER BY id";
    assert_eq!(column(&db(&dir), sql), expected);
    let entities = column(&db(&dir), "SELECT entity FROM records ORDER BY id");
    assert_eq!(entities, ["SPY", "QQQ"]);
}

#[test]
fn a_stock_source_without_stocks_sends_nothing() {
    // R-785 edge "no stock: no request"
    let (_dir, store) = open();
    let cfg = config("stock", "/f?cik={cik}", "");
    let transport = recording();
    let report = tick_at(&store, &cfg, &transport, instant(5, 15, 0));
    assert_eq!((report.fetched, report.not_due, report.errors), (0, 0, 0));
    assert!(transport.sent.borrow().is_empty());
}

#[test]
fn a_symbol_source_sends_one_request_per_universe_symbol() {
    // R-785: one request per universe symbol; entity is the symbol
    let (dir, store) = open();
    let cfg = config("symbol", "/p?sym={symbol}", "");
    let transport = recording();
    tick_at(&store, &cfg, &transport, instant(5, 15, 0));
    assert_eq!(*transport.sent.borrow(), ["/p?sym=SPY", "/p?sym=QQQ"]);
    let entities = column(&db(&dir), "SELECT entity FROM records ORDER BY id");
    assert_eq!(entities, ["SPY", "QQQ"]);
}

#[test]
fn a_once_source_sends_one_request_and_its_records_carry_the_source_name() {
    // R-785: `once`, no mapped `entity`: the entity is the source name
    let (dir, store) = open();
    let cfg = config("once", "/o?from={from}&to={to}", "");
    let transport = recording();
    let report = tick_at(&store, &cfg, &transport, instant(5, 15, 0));
    assert_eq!((report.fetched, report.records_new), (1, 1));
    assert_eq!(
        *transport.sent.borrow(),
        ["/o?from=2024-02-27&to=2024-03-05"]
    );
    assert_eq!(column(&db(&dir), "SELECT entity FROM records"), ["s"]);
    let keys = column(&db(&dir), "SELECT request_key FROM fetches");
    assert_eq!(keys, ["/o?from={from}&to={to}"]);
}

#[test]
fn a_once_source_that_maps_entity_gives_its_records_the_mapped_entity() {
    // R-785: `once` with a mapped `entity`: the entity is the mapped value, not the source name
    let (dir, store) = open();
    let mut cfg = config("once", "/o?from={from}&to={to}", "");
    // `parse` accepts any extra key in `fields`; `entity` maps the row's `/id`.
    cfg.sources[0]
        .fields
        .insert("entity".to_string(), "/id".to_string());
    let transport = recording();
    let report = tick_at(&store, &cfg, &transport, instant(5, 15, 0));
    assert_eq!((report.fetched, report.records_new), (1, 1));
    let entities = column(&db(&dir), "SELECT entity FROM records");
    assert_eq!(entities, ["/o?from=2024-02-27&to=2024-03-05"]);
}
