//! R-582, R-583: `capture` stores the account response, records a failed request and scrubs secrets.

mod capture_common;

use capture_common::{config, today, Scratch};
use pt_alpaca::http::loopback_client;
use pt_data::capture::{capture, redact};
use pt_mock_alpaca::server::MockAlpaca;
use serde_json::Value;

const FILE: &str = "account.json";
const REQUEST: &str = "/v2/account";

fn seeded() -> MockAlpaca {
    let mock = MockAlpaca::start();
    mock.seed_account("100000");
    mock
}

// R-582: the first entry is the account file, its request, status 200 and one record.
#[test]
fn first_entry_is_the_account_response() {
    let mock = seeded();
    let http = loopback_client(&mock.url()).expect("loopback");
    let dir = Scratch::new("first-entry");
    let entries = capture(&http, &config(), dir.path(), &[], today()).expect("capture");
    let first = &entries[0];
    assert_eq!(first.file, FILE);
    assert_eq!(first.request, REQUEST);
    assert_eq!(first.status, 200);
    assert_eq!(first.records, Some(1));
}

// R-582: `account.json` parses as JSON with cash "100000".
#[test]
fn account_file_holds_the_seeded_cash() {
    let mock = seeded();
    let http = loopback_client(&mock.url()).expect("loopback");
    let dir = Scratch::new("cash");
    capture(&http, &config(), dir.path(), &[], today()).expect("capture");
    let v: Value = serde_json::from_str(&dir.read(FILE)).expect("account.json is JSON");
    assert_eq!(v["cash"], "100000");
}

// R-583: with scrub strings no written file contains either, and the account holds `***` there.
#[test]
fn no_written_file_contains_a_scrub_string() {
    let mock = MockAlpaca::start();
    mock.seed_account("FAKEKEY-FAKESECRET");
    let http = loopback_client(&mock.url()).expect("loopback");
    let dir = Scratch::new("scrub");
    let scrub = ["FAKEKEY".to_string(), "FAKESECRET".to_string()];
    capture(&http, &config(), dir.path(), &scrub, today()).expect("capture");
    let v: Value = serde_json::from_str(&dir.read(FILE)).expect("account.json is JSON");
    assert_eq!(v["cash"], "***-***");
    for (name, text) in dir.all_texts() {
        assert!(!text.contains("FAKEKEY"), "{name} contains FAKEKEY");
        assert!(!text.contains("FAKESECRET"), "{name} contains FAKESECRET");
    }
}

// R-582 (edge: status 401): the entry has status 401 and no records.
#[test]
fn unauthorized_account_reply_is_recorded_with_status_401() {
    let mock = seeded();
    mock.reject_next("GET", REQUEST, 1, 401);
    let http = loopback_client(&mock.url()).expect("loopback");
    let dir = Scratch::new("s401");
    let entries = capture(&http, &config(), dir.path(), &[], today()).expect("capture");
    assert_eq!(entries[0].file, FILE);
    assert_eq!(entries[0].request, REQUEST);
    assert_eq!(entries[0].status, 401);
    assert_eq!(entries[0].records, None);
}

// R-582 (edge: status 401): the file holds the reply body as `redact` returns it.
#[test]
fn unauthorized_account_file_holds_the_redacted_reply_body() {
    let mock = seeded();
    mock.reject_next("GET", REQUEST, 1, 401);
    let http = loopback_client(&mock.url()).expect("loopback");
    let dir = Scratch::new("s401-body");
    capture(&http, &config(), dir.path(), &[], today()).expect("capture");
    let expected = redact(FILE, r#"{"message":"injected failure"}"#, &[]);
    assert_eq!(dir.read(FILE), expected);
}

// R-582: a 429 that outlasts the retries is recorded with status 429 and no records.
#[test]
fn rate_limited_account_reply_is_recorded_with_status_429() {
    let mock = seeded();
    mock.fail_next(5, 429);
    let http = loopback_client(&mock.url()).expect("loopback");
    let dir = Scratch::new("s429");
    let entries = capture(&http, &config(), dir.path(), &[], today()).expect("capture");
    assert_eq!(entries[0].file, FILE);
    assert_eq!(entries[0].status, 429);
    assert_eq!(entries[0].records, None);
}

// R-582: a 500 that outlasts the retries is recorded with status 500 and no records.
#[test]
fn server_error_account_reply_is_recorded_with_status_500() {
    let mock = seeded();
    mock.fail_next(5, 500);
    let http = loopback_client(&mock.url()).expect("loopback");
    let dir = Scratch::new("s500");
    let entries = capture(&http, &config(), dir.path(), &[], today()).expect("capture");
    assert_eq!(entries[0].file, FILE);
    assert_eq!(entries[0].status, 500);
    assert_eq!(entries[0].records, None);
}

// R-582: a dropped mock is a transport failure: status 0, no records, an empty file.
#[test]
fn transport_failure_gives_status_zero_and_an_empty_file() {
    let mock = seeded();
    let http = loopback_client(&mock.url()).expect("loopback");
    drop(mock);
    let dir = Scratch::new("transport");
    let entries = capture(&http, &config(), dir.path(), &[], today()).expect("capture");
    assert_eq!(entries[0].file, FILE);
    assert_eq!(entries[0].request, REQUEST);
    assert_eq!(entries[0].status, 0);
    assert_eq!(entries[0].records, None);
    assert_eq!(dir.read(FILE), "");
}
