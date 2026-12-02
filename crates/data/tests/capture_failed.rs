//! R-585, R-634, R-582: a failed request is recorded and does not stop the capture.

mod capture_common;

use capture_common::{capture_mock, config, today, Scratch};
use pt_alpaca::http::loopback_client;
use pt_data::capture::capture;
use serde_json::{json, Value};

fn manifest(dir: &Scratch) -> Value {
    serde_json::from_str(&dir.read("MANIFEST.json")).expect("MANIFEST.json is JSON")
}

// R-585: with a 500 on the clock, `capture` is Ok, the clock entry is (500, None) with a
// 0-byte file, the ten other entries are those of R-584 with files written, and the
// manifest lists eleven entries.
#[test]
fn a_500_on_the_clock_is_recorded_and_the_other_ten_requests_are_captured() {
    let base_mock = capture_mock("SPY");
    let base_http = loopback_client(&base_mock.url()).expect("loopback");
    let base_dir = Scratch::new("failed-500-base");
    let base = capture(&base_http, &config(), base_dir.path(), &[], today()).expect("baseline");

    let mock = capture_mock("SPY");
    mock.reject_next("GET", "/v2/clock", 5, 500);
    let http = loopback_client(&mock.url()).expect("loopback");
    let dir = Scratch::new("failed-500");
    let entries = capture(&http, &config(), dir.path(), &[], today()).expect("capture is Ok");
    assert_eq!(entries.len(), 11);
    assert_eq!(entries[1].file, "clock.json");
    assert_eq!(entries[1].request, "/v2/clock");
    assert_eq!(entries[1].status, 500);
    assert_eq!(entries[1].records, None);
    assert_eq!(dir.read("clock.json").len(), 0);
    for i in (0..11).filter(|i| *i != 1) {
        assert_eq!(entries[i].file, base[i].file);
        assert_eq!(entries[i].request, base[i].request);
        assert_eq!(entries[i].status, base[i].status, "{}", entries[i].file);
        assert_eq!(entries[i].records, base[i].records, "{}", entries[i].file);
        assert_eq!(
            dir.read(&entries[i].file),
            base_dir.read(&base[i].file),
            "{}",
            entries[i].file
        );
    }
    for e in entries[..7].iter().filter(|e| e.file != "clock.json") {
        assert_eq!(e.status, 200, "{}", e.file);
    }
    // The bars entries of R-584: the capture mock seeds three raw and two `all`
    // sip bars of SPY in 2024-02-16 to 2024-02-29 and denies the feed iex.
    let bars: Vec<(&str, u16, Option<usize>)> = entries[7..]
        .iter()
        .map(|e| (e.file.as_str(), e.status, e.records))
        .collect();
    assert_eq!(
        bars,
        vec![
            ("bars_sip_raw.json", 200, Some(3)),
            ("bars_sip_all.json", 200, Some(2)),
            ("bars_iex_raw.json", 403, None),
            ("bars_iex_all.json", 403, None),
        ]
    );
    let listed = manifest(&dir);
    let listed = listed["entries"].as_array().expect("entries array");
    assert_eq!(listed.len(), 11);
    assert_eq!(
        listed[1],
        json!({"file": "clock.json", "request": "/v2/clock", "status": 500, "records": null})
    );
}

// R-585, R-634: with the mock dropped before the call, `capture` is Ok with eleven entries,
// each status 0 and records None, every file 0 bytes, and a manifest of eleven entries
// each with `"status": 0`.
#[test]
fn a_dropped_mock_gives_eleven_status_0_entries_with_empty_files() {
    let mock = capture_mock("SPY");
    let http = loopback_client(&mock.url()).expect("loopback");
    drop(mock);
    let dir = Scratch::new("failed-dropped");
    let entries = capture(&http, &config(), dir.path(), &[], today()).expect("capture is Ok");
    assert_eq!(entries.len(), 11);
    for e in &entries {
        assert_eq!(e.status, 0, "{}", e.file);
        assert_eq!(e.records, None, "{}", e.file);
        assert_eq!(dir.read(&e.file).len(), 0, "{}", e.file);
    }
    let m = manifest(&dir);
    let listed = m["entries"].as_array().expect("entries array");
    assert_eq!(listed.len(), 11);
    for (got, want) in listed.iter().zip(&entries) {
        assert_eq!(got["file"], want.file.as_str());
        assert_eq!(got["status"], 0);
        assert_eq!(got["records"], Value::Null);
    }
}

// R-634: a 201 reply is status 200 with one record, and the body is written redacted
// (pretty-printed).
#[test]
fn a_201_reply_is_recorded_as_status_200() {
    let mock = capture_mock("SPY");
    mock.reply_next("GET", "/v2/clock", 201, r#"{"a":1}"#);
    let http = loopback_client(&mock.url()).expect("loopback");
    let dir = Scratch::new("failed-201");
    let entries = capture(&http, &config(), dir.path(), &[], today()).expect("capture");
    assert_eq!(entries[1].file, "clock.json");
    assert_eq!(entries[1].status, 200);
    assert_eq!(entries[1].records, Some(1));
    assert_eq!(dir.read("clock.json"), "{\n  \"a\": 1\n}");
}

// R-634: a 202 reply with `[]` is status 200 with zero records.
#[test]
fn a_202_reply_is_recorded_as_status_200_with_zero_records() {
    let mock = capture_mock("SPY");
    mock.reply_next("GET", "/v2/positions", 202, "[]");
    let http = loopback_client(&mock.url()).expect("loopback");
    let dir = Scratch::new("failed-202");
    let entries = capture(&http, &config(), dir.path(), &[], today()).expect("capture");
    assert_eq!(entries[4].file, "positions.json");
    assert_eq!(entries[4].status, 200);
    assert_eq!(entries[4].records, Some(0));
}

// R-582 (edge: UTF-8): a 200 body `{"note":"café"}` is written with `café` as UTF-8.
#[test]
fn a_utf8_body_is_written_as_utf8() {
    let mock = capture_mock("SPY");
    mock.reply_next("GET", "/v2/clock", 200, r#"{"note":"café"}"#);
    let http = loopback_client(&mock.url()).expect("loopback");
    let dir = Scratch::new("failed-utf8");
    capture(&http, &config(), dir.path(), &[], today()).expect("capture");
    let bytes = std::fs::read(dir.path().join("clock.json")).expect("read clock.json");
    assert_eq!(
        String::from_utf8(bytes).expect("utf-8"),
        "{\n  \"note\": \"café\"\n}"
    );
}
