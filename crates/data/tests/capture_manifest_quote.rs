//! R-649 (D-93; S1-X15): a scrub string that occurs in the layout of
//! `MANIFEST.json` is scrubbed there too, and `capture` still succeeds.

mod capture_common;

use capture_common::{capture_mock, config, today, Scratch};
use pt_alpaca::http::loopback_client;
use pt_data::capture::capture;
use serde_json::Value;

const MANIFEST: &str = "MANIFEST.json";

const START: &str = "{\n  ***captured_on***: ***2024-03-01***,\n  ***entries***: [";

// R-649: the one scrub string `"` with today == 2024-03-01.
#[test]
fn quote_scrub_string_scrubs_the_manifest_layout_and_capture_succeeds() {
    let mock = capture_mock("SPY");
    let http = loopback_client(&mock.url()).expect("loopback");
    let dir = Scratch::new("manifest-quote");
    let scrub = vec!["\"".to_string()];
    let entries = capture(&http, &config(), dir.path(), &scrub, today())
        .expect("capture succeeds despite the broken manifest");
    assert_eq!(entries.len(), 11);

    let text = dir.read(MANIFEST);
    assert!(!text.contains('"'), "manifest: {text}");
    assert!(text.starts_with(START), "manifest starts with: {text}");
    assert!(
        serde_json::from_str::<Value>(&text).is_err(),
        "manifest must not parse: {text}"
    );

    for (name, body) in dir.all_texts() {
        assert!(!body.contains('"'), "{name} holds a quotation mark");
    }

    let first = &entries[0];
    assert_eq!(first.file, "account.json");
    assert_eq!(first.request, "/v2/account");
    assert_eq!(first.status, 200);
    assert_eq!(first.records, Some(1));
}
