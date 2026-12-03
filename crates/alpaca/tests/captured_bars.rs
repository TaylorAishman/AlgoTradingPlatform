mod common;

use std::sync::Arc;

use chrono::{DateTime, NaiveDate, NaiveTime};
use pt_alpaca::auth::Credentials;
use pt_alpaca::data::daily_bars;
use pt_alpaca::endpoints::Endpoints;
use pt_alpaca::error::AlpacaError;
use pt_alpaca::http::HttpClient;
use pt_alpaca::limiter::{MonoClock, RateLimiter, Sleeper};
use rust_decimal::Decimal;

use common::{Fake, Listener};

const MANIFEST: &str = include_str!("fixtures/captured/MANIFEST.json");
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

/// Nothing listens here, so a request sent to the trading host fails at once.
const DEAD_TRADING: &str = "http://127.0.0.1:1";

fn client(data: &str) -> HttpClient {
    let fake = Fake::new();
    let mono: Arc<dyn MonoClock> = fake.clone();
    let sleeper: Arc<dyn Sleeper> = fake.clone();
    let limiter = RateLimiter::new(200, mono, sleeper.clone()).expect("a limit of 200 is accepted");
    let endpoints = Endpoints::with_overrides(Some(DEAD_TRADING), Some(data)).expect("loopback");
    HttpClient::new(
        endpoints,
        Credentials::new("FAKEKEYID".to_string(), "FAKESECRET".to_string()),
        limiter,
        sleeper,
    )
}

/// The manifest entry of `file`.
fn entry(file: &str) -> serde_json::Value {
    let m: serde_json::Value = serde_json::from_str(MANIFEST).expect("manifest is JSON");
    m["entries"]
        .as_array()
        .expect("entries array")
        .iter()
        .find(|e| e["file"] == file)
        .unwrap_or_else(|| panic!("manifest has no entry for {file}"))
        .clone()
}

/// The value of query parameter `key` in the manifest request of `file`.
fn param(file: &str, key: &str) -> String {
    let e = entry(file);
    let request = e["request"].as_str().expect("request");
    let query = request.split_once('?').expect("a query").1;
    query
        .split('&')
        .find_map(|kv| kv.strip_prefix(&format!("{key}=")))
        .unwrap_or_else(|| panic!("{file}: no {key} in {request}"))
        .to_string()
}

fn fetch(
    file: &str,
    status: u16,
    body: &str,
) -> Result<Vec<pt_alpaca::data::WireBar>, AlpacaError> {
    let l = Listener::serve(vec![(status, body.to_string())]);
    let http = client(&l.url);
    let symbols = vec!["SPY".to_string()];
    let start = NaiveDate::from_ymd_opt(2026, 11, 19).expect("date");
    let end = NaiveDate::from_ymd_opt(2026, 12, 2).expect("date");
    let result = daily_bars(
        &http,
        &symbols,
        start,
        end,
        &param(file, "adjustment"),
        &param(file, "feed"),
    );
    assert_eq!(l.finish().len(), 1, "{file}");
    result
}

// R-577, S2-R16, S2-C23, S2-R30, S2-C22: each captured bars file with status 200 parses; its
// times are midnight New York (04:00Z or 05:00Z) and its prices satisfy check_bar semantics;
// each with status 403 is FeedNotPermitted carrying the captured message. A status other than
// 200 or 403 fails the test. At least one file is a 200 capture.
#[test]
fn captured_bars_of_each_feed_are_valid_or_refused_with_their_message() {
    let mut ok_files = 0;
    let mut refused_files = 0;
    for (file, body) in BARS {
        let status = entry(file)["status"].as_u64().expect("status");
        let feed = param(file, "feed");
        match status {
            200 => {
                let page: serde_json::Value = serde_json::from_str(body).expect("json");
                let raw = page["bars"]["SPY"].as_array().expect("SPY bars");
                let times: Vec<&str> = raw
                    .iter()
                    .map(|b| b["t"].as_str().expect("bar time"))
                    .collect();
                assert!(!times.is_empty(), "{file}: no bars");
                for t in &times {
                    let utc = DateTime::parse_from_rfc3339(t)
                        .expect("rfc3339")
                        .naive_utc();
                    let h4 = NaiveTime::from_hms_opt(4, 0, 0);
                    let h5 = NaiveTime::from_hms_opt(5, 0, 0);
                    assert!(
                        Some(utc.time()) == h4 || Some(utc.time()) == h5,
                        "{file}: {t} is not midnight New York"
                    );
                }
                let bars = fetch(file, 200, body)
                    .unwrap_or_else(|e| panic!("{file} did not parse: {e:?}"));
                assert_eq!(bars.len(), times.len(), "{file}");
                for (bar, t) in bars.iter().zip(&times) {
                    let date = DateTime::parse_from_rfc3339(t)
                        .expect("rfc3339")
                        .date_naive();
                    assert_eq!(bar.date, date, "{file}");
                    assert_eq!(bar.symbol, "SPY", "{file}");
                    let prices = [bar.open, bar.high, bar.low, bar.close];
                    assert!(
                        prices.iter().all(|p| *p > Decimal::ZERO),
                        "{file} {}: {prices:?}",
                        bar.date
                    );
                    assert!(
                        bar.low <= bar.open
                            && bar.low <= bar.close
                            && bar.open <= bar.high
                            && bar.close <= bar.high,
                        "{file} {}: {prices:?}",
                        bar.date
                    );
                }
                ok_files += 1;
            }
            403 => {
                let v: serde_json::Value = serde_json::from_str(body).expect("json");
                let want = v["message"].as_str().expect("message").to_string();
                let err = fetch(file, 403, body).expect_err("a refused feed is an error");
                match err {
                    AlpacaError::FeedNotPermitted { feed: got, message } => {
                        assert_eq!(got, feed, "{file}");
                        assert_eq!(message, want, "{file}");
                    }
                    other => panic!("{file}: expected FeedNotPermitted, got {other:?}"),
                }
                refused_files += 1;
            }
            other => panic!("{file}: status {other} is neither 200 nor 403"),
        }
    }
    assert!(ok_files >= 1, "no bars file has status 200");
    assert_eq!(ok_files + refused_files, 4);
}
