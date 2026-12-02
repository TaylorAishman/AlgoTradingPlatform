//! R-584, R-586: `capture` stores the four bars responses after the trading-host ones,
//! and sends only GET requests.

mod capture_common;

use capture_common::{capture_mock, config, config_with_symbol, today, Scratch};
use chrono::NaiveDate;
use pt_alpaca::http::loopback_client;
use pt_data::capture::capture;
use pt_mock_alpaca::server::MockAlpaca;

const FILES: [&str; 11] = [
    "account.json",
    "clock.json",
    "calendar.json",
    "asset.json",
    "positions.json",
    "orders.json",
    "activities.json",
    "bars_sip_raw.json",
    "bars_sip_all.json",
    "bars_iex_raw.json",
    "bars_iex_all.json",
];

// (file, feed, adjustment) of the four bars requests in the order of Arch 6.2.
const BARS: [(&str, &str, &str); 4] = [
    ("bars_sip_raw.json", "sip", "raw"),
    ("bars_sip_all.json", "sip", "all"),
    ("bars_iex_raw.json", "iex", "raw"),
    ("bars_iex_all.json", "iex", "all"),
];

fn bars_request(symbol: &str, start: &str, end: &str, feed: &str, adjustment: &str) -> String {
    format!(
        "/v2/stocks/bars?symbols={symbol}&timeframe=1Day&start={start}&end={end}\
         &adjustment={adjustment}&feed={feed}&limit=10000&sort=asc"
    )
}

fn seen(mock: &MockAlpaca) -> Vec<String> {
    mock.requests()
        .iter()
        .map(|r| {
            if r.query.is_empty() {
                r.path.clone()
            } else {
                format!("{}?{}", r.path, r.query)
            }
        })
        .collect()
}

// R-584: eleven entries in the order of Arch 6.2.
#[test]
fn eleven_entries_are_returned_in_the_order_of_the_design() {
    let mock = capture_mock("SPY");
    let http = loopback_client(&mock.url()).expect("loopback");
    let dir = Scratch::new("bars-entries");
    let entries = capture(&http, &config(), dir.path(), &[], today()).expect("capture");
    let files: Vec<&str> = entries.iter().map(|e| e.file.as_str()).collect();
    assert_eq!(files, FILES);
    for (entry, (file, feed, adjustment)) in entries[7..].iter().zip(BARS) {
        assert_eq!(entry.file, file);
        assert_eq!(
            entry.request,
            bars_request("SPY", "2024-02-16", "2024-02-29", feed, adjustment)
        );
    }
}

// R-584: exactly eleven requests with the paths and queries of Arch 6.2.
// R-586: every recorded method is GET.
#[test]
fn mock_records_exactly_eleven_get_requests_with_the_designed_queries() {
    let mock = capture_mock("SPY");
    let http = loopback_client(&mock.url()).expect("loopback");
    let dir = Scratch::new("bars-requests");
    capture(&http, &config(), dir.path(), &[], today()).expect("capture");
    let trading = [
        "/v2/account",
        "/v2/clock",
        "/v2/calendar?start=2024-01-31&end=2024-03-01",
        "/v2/assets/SPY",
        "/v2/positions",
        "/v2/orders?status=all&direction=desc&limit=50",
        "/v2/account/activities/FILL?direction=desc&page_size=50",
    ];
    let bars = BARS.iter().map(|(_, feed, adjustment)| {
        bars_request("SPY", "2024-02-16", "2024-02-29", feed, adjustment)
    });
    let want: Vec<String> = trading
        .iter()
        .map(|request| request.to_string())
        .chain(bars)
        .collect();
    assert_eq!(seen(&mock), want);
    for r in mock.requests() {
        assert_eq!(r.method, "GET", "{}", r.path);
    }
}

// R-584: the sip entries are 200 with the number of seeded bars in range;
// the iex entries are 403 with `records == None`. The capture mock seeds three
// raw and two `all` sip bars of SPY in 2024-02-16 to 2024-02-29.
#[test]
fn sip_entries_count_seeded_bars_and_iex_entries_are_forbidden() {
    let mock = capture_mock("SPY");
    let http = loopback_client(&mock.url()).expect("loopback");
    let dir = Scratch::new("bars-status");
    let entries = capture(&http, &config(), dir.path(), &[], today()).expect("capture");
    let got: Vec<(&str, u16, Option<usize>)> = entries[7..]
        .iter()
        .map(|e| (e.file.as_str(), e.status, e.records))
        .collect();
    assert_eq!(
        got,
        vec![
            ("bars_sip_raw.json", 200, Some(3)),
            ("bars_sip_all.json", 200, Some(2)),
            ("bars_iex_raw.json", 403, None),
            ("bars_iex_all.json", 403, None),
        ]
    );
}

// R-584: `MANIFEST.json` lists the eleven entries.
#[test]
fn manifest_lists_the_eleven_entries() {
    let mock = capture_mock("SPY");
    let http = loopback_client(&mock.url()).expect("loopback");
    let dir = Scratch::new("bars-manifest");
    let entries = capture(&http, &config(), dir.path(), &[], today()).expect("capture");
    let manifest: serde_json::Value =
        serde_json::from_str(&dir.read("MANIFEST.json")).expect("manifest is JSON");
    let listed = manifest["entries"].as_array().expect("entries array");
    assert_eq!(listed.len(), 11);
    for (item, entry) in listed.iter().zip(&entries) {
        assert_eq!(item["file"], entry.file.as_str());
        assert_eq!(item["request"], entry.request.as_str());
        assert_eq!(item["status"], entry.status);
        match entry.records {
            Some(n) => assert_eq!(item["records"], n),
            None => assert!(item["records"].is_null(), "{}", entry.file),
        }
    }
}

// R-584 (edge: year end): today 2024-01-10 gives bars start=2023-12-27&end=2024-01-09.
#[test]
fn bars_window_crosses_a_year_end() {
    let mock = capture_mock("SPY");
    let http = loopback_client(&mock.url()).expect("loopback");
    let dir = Scratch::new("bars-year-end");
    let jan10: NaiveDate = "2024-01-10".parse().expect("date");
    let entries = capture(&http, &config(), dir.path(), &[], jan10).expect("capture");
    let queries: Vec<String> = seen(&mock).into_iter().skip(7).collect();
    let want: Vec<String> = BARS
        .iter()
        .map(|(_, feed, adjustment)| {
            bars_request("SPY", "2023-12-27", "2024-01-09", feed, adjustment)
        })
        .collect();
    assert_eq!(queries, want);
    let requests: Vec<&str> = entries[7..].iter().map(|e| e.request.as_str()).collect();
    assert_eq!(requests, want);
}

// R-584 (edge: symbol sent verbatim): with BRK.B first every bars query holds `symbols=BRK.B`.
#[test]
fn bars_queries_carry_the_first_symbol_verbatim() {
    let mock = capture_mock("BRK.B");
    let http = loopback_client(&mock.url()).expect("loopback");
    let dir = Scratch::new("bars-verbatim");
    capture(
        &http,
        &config_with_symbol("BRK.B"),
        dir.path(),
        &[],
        today(),
    )
    .expect("capture");
    let bars: Vec<_> = mock
        .requests()
        .into_iter()
        .filter(|r| r.path == "/v2/stocks/bars")
        .collect();
    assert_eq!(bars.len(), 4);
    for r in bars {
        assert!(r.query.starts_with("symbols=BRK.B&"), "query {}", r.query);
    }
}
