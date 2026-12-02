//! R-584: `capture` stores the seven trading-host responses after the account.

mod capture_common;

use capture_common::{capture_mock, config, config_with_symbol, today, Scratch};
use chrono::NaiveDate;
use pt_alpaca::http::loopback_client;
use pt_data::capture::capture;

// Arch 6.2 trading-host requests, in order, for `today == 2024-03-01`.
const TRADING: [(&str, &str, Option<usize>); 7] = [
    ("account.json", "/v2/account", Some(1)),
    ("clock.json", "/v2/clock", Some(1)),
    (
        "calendar.json",
        "/v2/calendar?start=2024-01-31&end=2024-03-01",
        Some(3),
    ),
    ("asset.json", "/v2/assets/SPY", Some(1)),
    ("positions.json", "/v2/positions", Some(1)),
    (
        "orders.json",
        "/v2/orders?status=all&direction=desc&limit=50",
        Some(1),
    ),
    (
        "activities.json",
        "/v2/account/activities/FILL?direction=desc&page_size=50",
        Some(1),
    ),
];

// R-584: the first seven entries are the trading-host entries in order, each status 200,
// with `records` Some(1) except the calendar (3 seeded sessions in range).
#[test]
fn first_seven_entries_are_the_trading_host_entries_in_order() {
    let mock = capture_mock("SPY");
    let http = loopback_client(&mock.url()).expect("loopback");
    let dir = Scratch::new("trading-entries");
    let entries = capture(&http, &config(), dir.path(), &[], today()).expect("capture");
    assert!(entries.len() >= 7, "got {} entries", entries.len());
    for (got, (file, request, records)) in entries.iter().zip(TRADING) {
        assert_eq!(got.file, file);
        assert_eq!(got.request, request);
        assert_eq!(got.status, 200, "{file}");
        assert_eq!(got.records, records, "{file}");
    }
}

// R-584: the first seven requests of the mock have the paths and queries of Arch 6.2.
#[test]
fn first_seven_requests_have_the_paths_and_queries_of_the_design() {
    let mock = capture_mock("SPY");
    let http = loopback_client(&mock.url()).expect("loopback");
    let dir = Scratch::new("trading-requests");
    capture(&http, &config(), dir.path(), &[], today()).expect("capture");
    let seen: Vec<String> = mock
        .requests()
        .iter()
        .take(7)
        .map(|r| {
            if r.query.is_empty() {
                r.path.clone()
            } else {
                format!("{}?{}", r.path, r.query)
            }
        })
        .collect();
    let want: Vec<&str> = TRADING.iter().map(|t| t.1).collect();
    assert_eq!(seen, want);
}

// R-584 (edge: year end): today 2024-01-10 gives calendar start=2023-12-11&end=2024-01-10.
#[test]
fn calendar_window_crosses_a_year_end() {
    let mock = capture_mock("SPY");
    let http = loopback_client(&mock.url()).expect("loopback");
    let dir = Scratch::new("trading-year-end");
    let jan10: NaiveDate = "2024-01-10".parse().expect("date");
    let entries = capture(&http, &config(), dir.path(), &[], jan10).expect("capture");
    assert_eq!(
        entries[2].request,
        "/v2/calendar?start=2023-12-11&end=2024-01-10"
    );
    let requests = mock.requests();
    assert_eq!(requests[2].path, "/v2/calendar");
    assert_eq!(requests[2].query, "start=2023-12-11&end=2024-01-10");
}

// R-584 (edge: symbol sent verbatim): with BRK.B first the mock recorded /v2/assets/BRK.B.
#[test]
fn first_universe_symbol_is_sent_verbatim() {
    let mock = capture_mock("BRK.B");
    let http = loopback_client(&mock.url()).expect("loopback");
    let dir = Scratch::new("trading-verbatim");
    let entries = capture(
        &http,
        &config_with_symbol("BRK.B"),
        dir.path(),
        &[],
        today(),
    )
    .expect("capture");
    assert_eq!(entries[3].request, "/v2/assets/BRK.B");
    assert!(mock.requests().iter().any(|r| r.path == "/v2/assets/BRK.B"));
}
