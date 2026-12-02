//! R-632: a response file holds the redacted body of a 2xx or a rejected reply, and
//! nothing for any other outcome.

mod capture_common;

use capture_common::{capture_mock, capture_mock_without_asset, config, today, Scratch};
use pt_alpaca::http::loopback_client;
use pt_data::capture::{capture, redact};

// R-632: without `seed_asset` the asset entry is 404 and the file is the redacted body.
#[test]
fn a_404_on_the_asset_is_recorded_with_its_redacted_body() {
    let mock = capture_mock_without_asset("SPY");
    let http = loopback_client(&mock.url()).expect("loopback");
    let dir = Scratch::new("content-404");
    let entries = capture(&http, &config(), dir.path(), &[], today()).expect("capture is Ok");
    let asset = entries
        .iter()
        .find(|e| e.file == "asset.json")
        .expect("asset entry");
    assert_eq!(asset.status, 404);
    assert_eq!(dir.read("asset.json"), "{\n  \"message\": \"not found\"\n}");
}

// R-632: the 403 of the denied feed keeps its body.
#[test]
fn a_403_on_bars_iex_raw_holds_the_redacted_body() {
    let mock = capture_mock("SPY");
    let http = loopback_client(&mock.url()).expect("loopback");
    let dir = Scratch::new("content-403");
    let entries = capture(&http, &config(), dir.path(), &[], today()).expect("capture is Ok");
    let e = entries
        .iter()
        .find(|e| e.file == "bars_iex_raw.json")
        .expect("entry");
    assert_eq!(e.status, 403);
    assert_eq!(
        dir.read("bars_iex_raw.json"),
        "{\n  \"message\": \"subscription does not permit querying recent SIP data\"\n}"
    );
}

// R-632: the 200 file equals `redact` of the body the mock serves.
#[test]
fn a_200_on_the_clock_equals_redact_of_the_served_body() {
    let mock = capture_mock("SPY");
    let http = loopback_client(&mock.url()).expect("loopback");
    let body = http.get_trading("/v2/clock").expect("clock body");
    let dir = Scratch::new("content-200");
    let entries = capture(&http, &config(), dir.path(), &[], today()).expect("capture is Ok");
    let e = entries
        .iter()
        .find(|e| e.file == "clock.json")
        .expect("entry");
    assert_eq!(e.status, 200);
    assert_eq!(dir.read("clock.json"), redact("clock.json", &body, &[]));
}

// R-632: a 429 gives status 429 and a 0-byte file.
#[test]
fn a_429_on_the_account_gives_an_empty_file() {
    let mock = capture_mock("SPY");
    mock.reject_next("GET", "/v2/account", 5, 429);
    let http = loopback_client(&mock.url()).expect("loopback");
    let dir = Scratch::new("content-429");
    let entries = capture(&http, &config(), dir.path(), &[], today()).expect("capture is Ok");
    let e = entries
        .iter()
        .find(|e| e.file == "account.json")
        .expect("entry");
    assert_eq!(e.status, 429);
    assert_eq!(dir.read("account.json").len(), 0);
}

// R-632: a 503 gives status 503 and a 0-byte file.
#[test]
fn a_503_on_the_clock_gives_an_empty_file() {
    let mock = capture_mock("SPY");
    mock.reject_next("GET", "/v2/clock", 5, 503);
    let http = loopback_client(&mock.url()).expect("loopback");
    let dir = Scratch::new("content-503");
    let entries = capture(&http, &config(), dir.path(), &[], today()).expect("capture is Ok");
    let e = entries
        .iter()
        .find(|e| e.file == "clock.json")
        .expect("entry");
    assert_eq!(e.status, 503);
    assert_eq!(dir.read("clock.json").len(), 0);
}
