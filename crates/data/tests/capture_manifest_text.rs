//! R-631 and R-635: the layout of `MANIFEST.json` and its pass through the scrub.

mod capture_common;

use capture_common::{capture_mock, config, today, Scratch};
use pt_alpaca::http::loopback_client;
use pt_data::capture::capture;
use serde_json::Value;

const MANIFEST: &str = "MANIFEST.json";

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

const START: &str = "{\n  \"captured_on\": \"2024-03-01\",\n  \"entries\": [\n    {\n      \"file\": \"account.json\",\n      \"records\": 1,\n      \"request\": \"/v2/account\",\n      \"status\": 200\n    },";

fn keys(value: &Value) -> Vec<&str> {
    value
        .as_object()
        .expect("object")
        .keys()
        .map(String::as_str)
        .collect()
}

// R-635 (D-70), empty scrub list (R-631 edge): the layout of Arch 6.2.
#[test]
fn manifest_keeps_the_layout_of_the_architecture() {
    let mock = capture_mock("SPY");
    let http = loopback_client(&mock.url()).expect("loopback");
    let dir = Scratch::new("manifest-text-layout");
    capture(&http, &config(), dir.path(), &[], today()).expect("capture");
    let text = dir.read(MANIFEST);
    assert!(text.starts_with(START), "manifest starts with: {text}");
    assert!(!text.ends_with('\n'));
    let parsed: Value = serde_json::from_str(&text).expect("manifest is JSON");
    assert_eq!(
        serde_json::to_string_pretty(&parsed).expect("serialise"),
        text
    );
    assert_eq!(keys(&parsed), ["captured_on", "entries"]);
    let entries = parsed["entries"].as_array().expect("entries");
    assert_eq!(entries.len(), 11);
    for (entry, file) in entries.iter().zip(FILES) {
        assert_eq!(entry["file"], file);
        let mut got = keys(entry);
        got.sort_unstable();
        assert_eq!(got, ["file", "records", "request", "status"]);
    }
    let iex = &entries[9];
    assert_eq!(iex["file"], "bars_iex_raw.json");
    assert!(iex["records"].is_null());
    assert_eq!(iex["status"], 403);
}

// R-631 (D-65; S1-X15): the manifest text passes through the scrub; the
// returned entries stay unscrubbed; no response file holds the scrub string.
#[test]
fn manifest_text_is_scrubbed_but_returned_entries_are_not() {
    let mock = capture_mock("SPY");
    let http = loopback_client(&mock.url()).expect("loopback");
    let dir = Scratch::new("manifest-text-scrub");
    let scrub = vec!["SPY".to_string()];
    let entries = capture(&http, &config(), dir.path(), &scrub, today()).expect("capture");
    let text = dir.read(MANIFEST);
    assert!(!text.contains("SPY"), "manifest: {text}");
    assert!(text.contains("/v2/assets/***"));
    assert!(text.contains("symbols=***"));
    let parsed: Value = serde_json::from_str(&text).expect("manifest still parses");
    assert_eq!(parsed["entries"].as_array().expect("entries").len(), 11);
    let asset = entries
        .iter()
        .find(|e| e.file == "asset.json")
        .expect("asset entry");
    assert_eq!(asset.request, "/v2/assets/SPY");
    // The capture mock seeds sip bars of SPY, so both sip bars bodies held SPY
    // as the key under `bars` before the scrub.
    for file in ["bars_sip_raw.json", "bars_sip_all.json"] {
        let entry = entries.iter().find(|e| e.file == file).expect("bars entry");
        assert_eq!(entry.status, 200, "{file}");
        assert!(entry.records.unwrap_or(0) > 0, "{file} has no bars");
        let bars: Value = serde_json::from_str(&dir.read(file)).expect("bars file is JSON");
        let symbols = keys(&bars["bars"]);
        assert_eq!(symbols, ["***"], "{file}");
    }
    let texts = dir.all_texts();
    assert_eq!(texts.len(), 12);
    for (name, body) in texts {
        assert!(!body.contains("SPY"), "{name} holds SPY");
    }
}
