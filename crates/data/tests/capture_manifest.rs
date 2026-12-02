//! R-582: `capture` writes `MANIFEST.json` listing the returned entries.

mod capture_common;

use capture_common::{config, today, Scratch};
use pt_alpaca::http::loopback_client;
use pt_data::capture::capture;
use pt_mock_alpaca::server::MockAlpaca;
use serde_json::{json, Value};

const MANIFEST: &str = "MANIFEST.json";
const REQUEST: &str = "/v2/account";

fn manifest(dir: &Scratch) -> Value {
    serde_json::from_str(&dir.read(MANIFEST)).expect("MANIFEST.json is JSON")
}

// R-582: `captured_on` is the `today` argument.
#[test]
fn manifest_records_the_capture_date() {
    let mock = MockAlpaca::start();
    mock.seed_account("100000");
    let http = loopback_client(&mock.url()).expect("loopback");
    let dir = Scratch::new("manifest-date");
    capture(&http, &config(), dir.path(), &[], today()).expect("capture");
    assert_eq!(manifest(&dir)["captured_on"], "2024-03-01");
}

// R-582: entries list the returned entries in order, each with the four keys.
#[test]
fn manifest_entries_match_the_returned_entries_in_order() {
    let mock = MockAlpaca::start();
    mock.seed_account("100000");
    let http = loopback_client(&mock.url()).expect("loopback");
    let dir = Scratch::new("manifest-entries");
    let entries = capture(&http, &config(), dir.path(), &[], today()).expect("capture");
    let m = manifest(&dir);
    let listed = m["entries"].as_array().expect("entries is an array");
    assert_eq!(listed.len(), entries.len());
    for (got, want) in listed.iter().zip(&entries) {
        assert_eq!(got.as_object().expect("entry object").len(), 4);
        assert_eq!(got["file"], want.file.as_str());
        assert_eq!(got["request"], want.request.as_str());
        assert_eq!(got["status"], want.status);
        assert_eq!(got["records"], json!(want.records));
    }
}

// R-582: the account entry is (account.json, /v2/account, 200, 1).
#[test]
fn manifest_account_entry_has_the_four_values() {
    let mock = MockAlpaca::start();
    mock.seed_account("100000");
    let http = loopback_client(&mock.url()).expect("loopback");
    let dir = Scratch::new("manifest-account");
    capture(&http, &config(), dir.path(), &[], today()).expect("capture");
    let m = manifest(&dir);
    assert_eq!(
        m["entries"][0],
        json!({"file": "account.json", "request": REQUEST, "status": 200, "records": 1})
    );
}

// R-582 (edge: status 401): `records` is null when the status is not 200.
#[test]
fn manifest_records_is_null_for_a_rejected_request() {
    let mock = MockAlpaca::start();
    mock.seed_account("100000");
    mock.reject_next("GET", REQUEST, 1, 401);
    let http = loopback_client(&mock.url()).expect("loopback");
    let dir = Scratch::new("manifest-401");
    capture(&http, &config(), dir.path(), &[], today()).expect("capture");
    let m = manifest(&dir);
    assert_eq!(
        m["entries"][0],
        json!({"file": "account.json", "request": REQUEST, "status": 401, "records": null})
    );
}
