//! R-587: `capture` replaces earlier files atomically and creates `out_dir` first.

mod capture_common;

use capture_common::{capture_mock, config, today, Scratch};
use pt_alpaca::http::loopback_client;
use pt_data::capture::capture;
use pt_data::error::DataError;
use serde_json::Value;

const FILES: [&str; 12] = [
    "account.json",
    "activities.json",
    "asset.json",
    "bars_iex_all.json",
    "bars_iex_raw.json",
    "bars_sip_all.json",
    "bars_sip_raw.json",
    "calendar.json",
    "clock.json",
    "MANIFEST.json",
    "orders.json",
    "positions.json",
];

fn names(dir: &std::path::Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .expect("read dir")
        .map(|e| e.expect("entry").file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

fn expected_files() -> Vec<String> {
    let mut files: Vec<String> = FILES.iter().map(|f| f.to_string()).collect();
    files.sort();
    files
}

fn cash(dir: &Scratch) -> String {
    let account: Value = serde_json::from_str(&dir.read("account.json")).expect("account JSON");
    account["cash"].as_str().expect("cash string").to_string()
}

// R-587: a second capture into the same directory leaves exactly the eleven response files
// and MANIFEST.json, with no `.tmp` file, and `account.json` holds the new cash.
#[test]
fn a_second_capture_replaces_the_files_and_leaves_no_temporary_file() {
    let mock = capture_mock("SPY");
    let http = loopback_client(&mock.url()).expect("loopback");
    let dir = Scratch::new("replace-second");
    capture(&http, &config(), dir.path(), &[], today()).expect("first capture");
    mock.seed_account("200000");
    capture(&http, &config(), dir.path(), &[], today()).expect("second capture");
    assert_eq!(names(dir.path()), expected_files());
    assert_eq!(cash(&dir), "200000");
}

// R-587, R-585: the same holds when the second capture meets a 500 on the clock.
#[test]
fn a_second_capture_with_a_failed_request_still_holds_eleven_files_and_the_manifest() {
    let mock = capture_mock("SPY");
    let http = loopback_client(&mock.url()).expect("loopback");
    let dir = Scratch::new("replace-failed");
    capture(&http, &config(), dir.path(), &[], today()).expect("first capture");
    mock.seed_account("200000");
    mock.reject_next("GET", "/v2/clock", 5, 500);
    capture(&http, &config(), dir.path(), &[], today()).expect("second capture");
    assert_eq!(names(dir.path()), expected_files());
    assert_eq!(cash(&dir), "200000");
}

// R-587: an `out_dir` two levels below an existing directory is created.
#[test]
fn an_out_dir_two_levels_below_an_existing_directory_is_created() {
    let mock = capture_mock("SPY");
    let http = loopback_client(&mock.url()).expect("loopback");
    let base = Scratch::new("replace-nested");
    let out = base.path().join("a").join("b");
    capture(&http, &config(), &out, &[], today()).expect("capture");
    assert_eq!(names(&out), expected_files());
}

// R-587: an `out_dir` that is a file returns `DataError::Invalid`, the file keeps its bytes,
// nothing is written and the mock recorded no request.
#[test]
fn an_out_dir_that_is_a_file_is_refused_before_any_request() {
    let mock = capture_mock("SPY");
    let http = loopback_client(&mock.url()).expect("loopback");
    let base = Scratch::new("replace-file");
    let out = base.path().join("out");
    std::fs::write(&out, b"keep me").expect("write file");
    let err = capture(&http, &config(), &out, &[], today()).expect_err("refused");
    assert!(matches!(err, DataError::Invalid(_)), "{err:?}");
    assert_eq!(std::fs::read(&out).expect("read"), b"keep me");
    assert_eq!(names(base.path()), vec!["out".to_string()]);
    assert_eq!(mock.requests().len(), 0);
}

// R-587: with a directory named `clock.json` in an empty `out_dir`, `capture` returns
// `DataError::Invalid` naming `clock.json`; `out_dir` holds `account.json` (JSON) and the
// directory; the mock recorded exactly two requests; no manifest, no `.tmp` file.
#[test]
fn a_directory_named_clock_json_stops_the_capture_after_the_account_file() {
    let mock = capture_mock("SPY");
    let http = loopback_client(&mock.url()).expect("loopback");
    let dir = Scratch::new("replace-clockdir");
    std::fs::create_dir(dir.path().join("clock.json")).expect("mkdir");
    let err = capture(&http, &config(), dir.path(), &[], today()).expect_err("refused");
    match err {
        DataError::Invalid(text) => assert!(text.contains("clock.json"), "{text}"),
        other => panic!("expected Invalid, got {other:?}"),
    }
    assert_eq!(
        names(dir.path()),
        vec!["account.json".to_string(), "clock.json".to_string()]
    );
    assert!(dir.path().join("clock.json").is_dir());
    serde_json::from_str::<Value>(&dir.read("account.json")).expect("account.json is JSON");
    assert_eq!(mock.requests().len(), 2);
}

// R-587: after a whole first capture, `clock.json` replaced by a directory and a new cash:
// the second capture is `Invalid`; `account.json` is new; `positions.json` and
// `MANIFEST.json` keep the bytes of the first capture; no `.tmp` file exists.
#[test]
fn a_clock_json_directory_after_a_first_capture_keeps_later_files_and_the_manifest() {
    let mock = capture_mock("SPY");
    let http = loopback_client(&mock.url()).expect("loopback");
    let dir = Scratch::new("replace-clockdir-after");
    capture(&http, &config(), dir.path(), &[], today()).expect("first capture");
    let positions = std::fs::read(dir.path().join("positions.json")).expect("positions");
    let manifest = std::fs::read(dir.path().join("MANIFEST.json")).expect("manifest");
    std::fs::remove_file(dir.path().join("clock.json")).expect("rm clock");
    std::fs::create_dir(dir.path().join("clock.json")).expect("mkdir clock");
    mock.seed_account("200000");
    let before = mock.requests().len();
    let err = capture(&http, &config(), dir.path(), &[], today()).expect_err("refused");
    assert!(matches!(err, DataError::Invalid(_)), "{err:?}");
    assert_eq!(cash(&dir), "200000");
    assert_eq!(
        std::fs::read(dir.path().join("positions.json")).expect("positions"),
        positions
    );
    assert_eq!(
        std::fs::read(dir.path().join("MANIFEST.json")).expect("manifest"),
        manifest
    );
    assert!(names(dir.path()).iter().all(|n| !n.ends_with(".tmp")));
    assert_eq!(mock.requests().len() - before, 2);
}
