mod common;

use std::sync::Arc;

use chrono::{DateTime, NaiveDate};
use pt_alpaca::account::{account, positions};
use pt_alpaca::activities::fill_activities;
use pt_alpaca::auth::Credentials;
use pt_alpaca::data::daily_bars;
use pt_alpaca::endpoints::Endpoints;
use pt_alpaca::http::HttpClient;
use pt_alpaca::limiter::{MonoClock, RateLimiter, Sleeper};
use pt_alpaca::orders_read::orders_since;
use pt_alpaca::reference::{asset, calendar, clock};
use rust_decimal::Decimal;

use common::{Fake, Listener};

const MANIFEST: &str = include_str!("fixtures/captured/MANIFEST.json");
const ACCOUNT: &str = include_str!("fixtures/captured/account.json");
const CLOCK: &str = include_str!("fixtures/captured/clock.json");
const CALENDAR: &str = include_str!("fixtures/captured/calendar.json");
const ASSET: &str = include_str!("fixtures/captured/asset.json");
const POSITIONS: &str = include_str!("fixtures/captured/positions.json");
const ORDERS: &str = include_str!("fixtures/captured/orders.json");
const ACTIVITIES: &str = include_str!("fixtures/captured/activities.json");
const BARS: [(&str, &str); 4] = [
    (
        "bars_sip_raw.json",
        include_str!("fixtures/captured/bars_sip_raw.json"),
    ),
    (
        "bars_sip_all.json",
        include_str!("fixtures/captured/bars_sip_all.json"),
    ),
    (
        "bars_iex_raw.json",
        include_str!("fixtures/captured/bars_iex_raw.json"),
    ),
    (
        "bars_iex_all.json",
        include_str!("fixtures/captured/bars_iex_all.json"),
    ),
];

fn client(url: &str) -> HttpClient {
    let fake = Fake::new();
    let mono: Arc<dyn MonoClock> = fake.clone();
    let sleeper: Arc<dyn Sleeper> = fake.clone();
    let limiter = RateLimiter::new(200, mono, sleeper.clone()).expect("a limit of 200 is accepted");
    let endpoints = Endpoints::with_overrides(Some(url), Some(url)).expect("loopback");
    HttpClient::new(
        endpoints,
        Credentials::new("FAKEKEYID".to_string(), "FAKESECRET".to_string()),
        limiter,
        sleeper,
    )
}

/// The manifest's status and record count of `file`.
fn entry(file: &str) -> (u64, Option<u64>) {
    let m: serde_json::Value = serde_json::from_str(MANIFEST).expect("manifest is JSON");
    let e = m["entries"]
        .as_array()
        .expect("entries array")
        .iter()
        .find(|e| e["file"] == file)
        .unwrap_or_else(|| panic!("manifest has no entry for {file}"));
    (e["status"].as_u64().expect("status"), e["records"].as_u64())
}

/// The record count of a file whose manifest status is 200.
fn records_of_200(file: &str) -> usize {
    let (status, records) = entry(file);
    assert_eq!(status, 200, "{file} is not a 200 capture");
    usize::try_from(records.expect("a 200 file has a record count")).expect("fits usize")
}

fn after() -> DateTime<chrono::Utc> {
    DateTime::from_timestamp(0, 0).expect("epoch")
}

// R-575, S2-I02: account parses and cash is the decimal of the captured string.
#[test]
fn captured_account_parses_with_the_captured_cash() {
    assert_eq!(records_of_200("account.json"), 1);
    let v: serde_json::Value = serde_json::from_str(ACCOUNT).expect("json");
    let want: Decimal = v["cash"]
        .as_str()
        .expect("cash string")
        .parse()
        .expect("dec");
    let l = Listener::serve(vec![(200, ACCOUNT.to_string())]);
    let got = account(&client(&l.url)).expect("captured account parses");
    assert_eq!(got.cash, want);
    assert_eq!(l.finish().len(), 1);
}

// R-575: clock parses.
#[test]
fn captured_clock_parses() {
    assert_eq!(records_of_200("clock.json"), 1);
    let l = Listener::serve(vec![(200, CLOCK.to_string())]);
    clock(&client(&l.url)).expect("captured clock parses");
    assert_eq!(l.finish().len(), 1);
}

// R-575: calendar is non-empty and strictly ascending, one date per record.
#[test]
fn captured_calendar_is_non_empty_and_strictly_ascending() {
    let n = records_of_200("calendar.json");
    let l = Listener::serve(vec![(200, CALENDAR.to_string())]);
    let start = NaiveDate::from_ymd_opt(2026, 11, 3).expect("date");
    let end = NaiveDate::from_ymd_opt(2026, 12, 3).expect("date");
    let days = calendar(&client(&l.url), start, end).expect("captured calendar parses");
    assert!(!days.is_empty());
    assert_eq!(days.len(), n);
    assert!(
        days.windows(2).all(|w| w[0] < w[1]),
        "dates are not strictly ascending: {days:?}"
    );
    assert_eq!(l.finish().len(), 1);
}

// R-575: asset is Some with the captured symbol.
#[test]
fn captured_asset_parses_with_the_captured_symbol() {
    assert_eq!(records_of_200("asset.json"), 1);
    let v: serde_json::Value = serde_json::from_str(ASSET).expect("json");
    let want = v["symbol"].as_str().expect("symbol").to_string();
    let l = Listener::serve(vec![(200, ASSET.to_string())]);
    let got = asset(&client(&l.url), &want)
        .expect("captured asset parses")
        .expect("the asset is found");
    assert_eq!(got.symbol, want);
    assert_eq!(l.finish().len(), 1);
}

// R-575, R-576: an endpoint with 0 records parses to an empty list.
#[test]
fn captured_positions_parse_to_the_manifest_record_count() {
    let n = records_of_200("positions.json");
    assert_eq!(n, 0);
    assert_eq!(POSITIONS.trim(), "[]");
    let l = Listener::serve(vec![(200, POSITIONS.to_string())]);
    let got = positions(&client(&l.url)).expect("captured positions parse");
    assert_eq!(got.len(), n);
    assert_eq!(l.finish().len(), 1);
}

// R-575, R-576: captured orders parse to as many records as the manifest says.
#[test]
fn captured_orders_parse_to_the_manifest_record_count() {
    let n = records_of_200("orders.json");
    assert_eq!(n, 0);
    assert_eq!(ORDERS.trim(), "[]");
    let l = Listener::serve(vec![(200, ORDERS.to_string())]);
    let got = orders_since(&client(&l.url), after()).expect("captured orders parse");
    assert_eq!(got.len(), n);
    assert_eq!(l.finish().len(), 1);
}

// R-575, R-576: captured fill activities parse to the manifest record count.
#[test]
fn captured_activities_parse_to_the_manifest_record_count() {
    let n = records_of_200("activities.json");
    assert_eq!(n, 0);
    assert_eq!(ACTIVITIES.trim(), "[]");
    let l = Listener::serve(vec![(200, ACTIVITIES.to_string())]);
    let got = fill_activities(&client(&l.url), after()).expect("captured activities parse");
    assert_eq!(got.len(), n);
    assert_eq!(l.finish().len(), 1);
}

// R-575, S2-I04: each 200 bars file yields as many bars as the manifest's records.
#[test]
fn captured_bars_parse_to_the_manifest_record_count() {
    let mut parsed = 0;
    for (file, body) in BARS {
        let (status, records) = entry(file);
        if status != 200 {
            continue;
        }
        let n = usize::try_from(records.expect("record count")).expect("fits usize");
        let l = Listener::serve(vec![(200, body.to_string())]);
        let symbols = vec!["SPY".to_string()];
        let start = NaiveDate::from_ymd_opt(2026, 11, 19).expect("date");
        let end = NaiveDate::from_ymd_opt(2026, 12, 2).expect("date");
        let bars = daily_bars(&client(&l.url), &symbols, start, end, "raw", "iex")
            .unwrap_or_else(|e| panic!("{file} did not parse: {e:?}"));
        assert_eq!(bars.len(), n, "{file}");
        assert_eq!(l.finish().len(), 1, "{file}");
        parsed += 1;
    }
    assert!(parsed >= 1, "no bars file has status 200");
}
