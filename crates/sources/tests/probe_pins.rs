//! R-989 (D-311): `probe` is `Template` for a source with no first request or one that cannot be
//! built, `Transport` for a missing transport, the error of the transport unchanged, and it sends
//! its first request whether or not it is due. Cards: none.

use std::cell::RefCell;

use chrono::{TimeZone, Utc};
use pt_config::config::{parse, Config};
use pt_config::sources::SourceCfg;
use pt_core::clock::FixedClock;
use pt_sources::error::SourcesError;
use pt_sources::tick::{probe, Transports};
use pt_sources::transport::{Fetched, Transport};

const BODY: &str = r#"{"synthetic": true, "rows": []}"#;

/// Records each request text and answers `result`.
struct Fake {
    result: Result<Fetched, SourcesError>,
    sent: RefCell<Vec<String>>,
}

impl Transport for Fake {
    fn get(&self, _source: &SourceCfg, request: &str) -> Result<Fetched, SourcesError> {
        self.sent.borrow_mut().push(request.to_string());
        self.result.clone()
    }
}

fn fake(result: Result<Fetched, SourcesError>) -> Fake {
    Fake {
        result,
        sent: RefCell::new(Vec::new()),
    }
}

fn reply(status: u16, body: &str) -> Result<Fetched, SourcesError> {
    Ok(Fetched {
        status,
        body: body.as_bytes().to_vec(),
    })
}

fn ok_fake() -> Fake {
    fake(reply(200, BODY))
}

/// A json_rows http source named `name` with `extra` lines appended.
fn source(name: &str, extra: &str) -> String {
    format!("\n[[sources]]\nname = \"{name}\"\ntransport = \"http\"\nhost = \"https://data.example.invalid\"\nformat = \"json_rows\"\nrecord_kind = \"observation\"\nrows = \"/rows\"\nfields = {{ external_id = \"/id\", published_at = \"/at\" }}\n{extra}")
}

fn config(stocks: &str, sources: &str) -> Config {
    let text = format!("[ingest]\nuser_agent = \"pt-test/1.0\"\n\n[[universe]]\nsymbol = \"SPY\"\nasset_class = \"equity\"\nshortable = true\n\n[[universe]]\nsymbol = \"AAPL\"\nasset_class = \"equity\"\nshortable = true\n\n[[universe]]\nsymbol = \"MSFT\"\nasset_class = \"equity\"\nshortable = true\n{stocks}{sources}");
    parse(&text).expect("the fixture config parses")
}

fn probe_of(cfg: &Config, transport: &Fake, name: &str) -> Result<String, SourcesError> {
    let transports = Transports {
        http: Some(transport),
        alpaca: None,
        file: None,
    };
    // 04:45Z is New York 2024-03-04 23:45
    let clock = FixedClock(Utc.with_ymd_and_hms(2024, 3, 5, 4, 45, 0).unwrap());
    probe(cfg, &transports, name, &clock)
}

fn is_template(result: &Result<String, SourcesError>) -> bool {
    matches!(result, Err(SourcesError::Template(_)))
}

#[test]
fn a_record_source_is_template_and_sends_nothing() {
    // R-989 (1)
    let docs = "request = \"/doc\"\nfor_each = \"record\"\nof = \"filings\"\n";
    let docs = source("docs", docs)
        .replace("format = \"json_rows\"", "format = \"document\"")
        .replace(
            "record_kind = \"observation\"",
            "record_kind = \"document\"",
        )
        .replace("rows = \"/rows\"\n", "")
        .replace(
            "fields = { external_id = \"/id\", published_at = \"/at\" }\n",
            "",
        );
    let cfg = config("", &(source("filings", "request = \"/filings\"\n") + &docs));
    let t = ok_fake();
    let result = probe_of(&cfg, &t, "docs");
    assert!(is_template(&result), "{result:?}");
    assert!(t.sent.borrow().is_empty());
}

#[test]
fn a_stock_source_without_stocks_is_template_and_sends_nothing() {
    // R-989 (2)
    let cfg = config(
        "",
        &source("s", "for_each = \"stock\"\nrequest = \"/f?c={cik}\"\n"),
    );
    let t = ok_fake();
    let result = probe_of(&cfg, &t, "s");
    assert!(is_template(&result), "{result:?}");
    assert!(t.sent.borrow().is_empty());
}

#[test]
fn an_unfilled_placeholder_is_template_and_sends_nothing() {
    // R-989 (3)
    let cfg = config("", &source("s", "request = \"/x?s={symbol}\"\n"));
    let t = ok_fake();
    let result = probe_of(&cfg, &t, "s");
    assert!(is_template(&result), "{result:?}");
    assert!(t.sent.borrow().is_empty());
}

#[test]
fn a_window_that_cannot_be_computed_is_template_and_sends_nothing() {
    // R-989 (3): lookback_days = u32::MAX
    let cfg = config(
        "",
        &source("s", "request = \"/x\"\nlookback_days = 4294967295\n"),
    );
    let t = ok_fake();
    let result = probe_of(&cfg, &t, "s");
    assert!(is_template(&result), "{result:?}");
    assert!(t.sent.borrow().is_empty());
}

#[test]
fn a_missing_transport_is_transport_and_sends_nothing() {
    // R-989 (4): an alpaca source, `alpaca: None`
    let alpaca = source("s", "request = \"/v1beta1/x\"\n")
        .replace("transport = \"http\"", "transport = \"alpaca\"")
        .replace("host = \"https://data.example.invalid\"\n", "");
    let cfg = config("", &alpaca);
    let t = ok_fake();
    let result = probe_of(&cfg, &t, "s");
    assert!(
        matches!(result, Err(SourcesError::Transport(_))),
        "{result:?}"
    );
    assert!(t.sent.borrow().is_empty());
}

#[test]
fn a_transport_error_is_returned_unchanged() {
    // R-989 (5)
    let cfg = config("", &source("s", "request = \"/x\"\n"));
    let boom = fake(Err(SourcesError::Transport("boom".to_string())));
    assert_eq!(
        probe_of(&cfg, &boom, "s"),
        Err(SourcesError::Transport("boom".to_string()))
    );
    let big = fake(Err(SourcesError::TooLarge));
    assert_eq!(probe_of(&cfg, &big, "s"), Err(SourcesError::TooLarge));
}

#[test]
fn probe_sends_its_first_request_every_time_even_when_not_due() {
    // R-989 (6): the first series value is percent-encoded; the window is the New York date
    let cfg = config(
        "",
        &source(
            "s",
            "for_each = \"series\"\nseries = [\"B C\", \"A\"]\nrequest = \"/s?id={series}&from={from}&to={to}\"\nlookback_days = 7\nmin_interval_minutes = 60\n",
        ),
    );
    let t = ok_fake();
    let first = probe_of(&cfg, &t, "s");
    let second = probe_of(&cfg, &t, "s");
    assert!(first.is_ok(), "{first:?}");
    assert!(second.is_ok(), "{second:?}");
    assert_eq!(
        *t.sent.borrow(),
        [
            "/s?id=B%20C&from=2024-02-26&to=2024-03-04",
            "/s?id=B%20C&from=2024-02-26&to=2024-03-04"
        ]
    );
}

#[test]
fn a_symbol_source_probes_the_first_universe_symbol() {
    // R-989 (7)
    let cfg = config(
        "",
        &source("s", "for_each = \"symbol\"\nrequest = \"/q?s={symbol}\"\n"),
    );
    let t = ok_fake();
    probe_of(&cfg, &t, "s").unwrap();
    assert_eq!(*t.sent.borrow(), ["/q?s=SPY"]);
}

#[test]
fn a_stock_source_probes_the_first_stock_in_written_order() {
    // R-989 (7): MSFT is written before AAPL
    let stocks = "\n[[stocks]]\nsymbol = \"MSFT\"\ncik = \"789019\"\nsic = 7372\n\n[[stocks]]\nsymbol = \"AAPL\"\ncik = \"320193\"\nsic = 3571\n";
    let cfg = config(
        stocks,
        &source(
            "s",
            "for_each = \"stock\"\nrequest = \"/f?c={cik}&s={symbol}\"\n",
        ),
    );
    let t = ok_fake();
    probe_of(&cfg, &t, "s").unwrap();
    assert_eq!(*t.sent.borrow(), ["/f?c=789019&s=MSFT"]);
}

#[test]
fn a_204_response_is_status_204() {
    // R-989 (8)
    let cfg = config("", &source("s", "request = \"/x\"\n"));
    let t = fake(reply(204, BODY));
    assert_eq!(probe_of(&cfg, &t, "s"), Err(SourcesError::Status(204)));
}

#[test]
fn a_csv_body_is_shape() {
    // R-989 (9)
    let csv = source("s", "request = \"/x\"\n")
        .replace("format = \"json_rows\"", "format = \"csv\"")
        .replace("rows = \"/rows\"\n", "")
        .replace(
            "fields = { external_id = \"/id\", published_at = \"/at\" }",
            "fields = { external_id = \"id\", published_at = \"at\" }",
        );
    let cfg = config("", &csv);
    let t = fake(reply(200, "# synthetic\nid,at\na1,2024-03-01\n"));
    let result = probe_of(&cfg, &t, "s");
    assert!(matches!(result, Err(SourcesError::Shape(_))), "{result:?}");
}

#[test]
fn an_empty_row_array_is_ok() {
    // R-989 edge row: an empty row array
    let cfg = config("", &source("s", "request = \"/x\"\n"));
    let t = ok_fake();
    let result = probe_of(&cfg, &t, "s");
    assert!(result.is_ok(), "{result:?}");
    assert_eq!(*t.sent.borrow(), ["/x"]);
}
