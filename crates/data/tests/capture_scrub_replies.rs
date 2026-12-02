//! R-630: no file written by `capture` holds a scrub string that a reply carried
//! in a key, a string value or a body that is not JSON (D-76; S1-X15, S2-X07).
//! One `reply_next` per capture.

mod capture_common;

use capture_common::{capture_mock, config, today, Scratch};
use pt_alpaca::http::loopback_client;
use pt_data::capture::capture;

fn scrubs() -> Vec<String> {
    vec!["FAKEKEY".to_string(), "FAKESECRET".to_string()]
}

/// Captures with one 200 reply; returns the entries and the scratch directory.
fn run(name: &str, route: &str, body: &str) -> (Vec<pt_data::capture::CaptureEntry>, Scratch) {
    let mock = capture_mock("SPY");
    mock.reply_next("GET", route, 200, body);
    let http = loopback_client(&mock.url()).expect("loopback");
    let dir = Scratch::new(name);
    let entries = capture(&http, &config(), dir.path(), &scrubs(), today()).expect("capture");
    (entries, dir)
}

fn assert_no_scrub_string(dir: &Scratch) {
    let texts = dir.all_texts();
    assert!(texts.iter().any(|(n, _)| n == "MANIFEST.json"));
    for (name, text) in texts {
        assert!(!text.contains("FAKEKEY"), "{name}: {text}");
        assert!(!text.contains("FAKESECRET"), "{name}: {text}");
    }
}

// R-630: a scrub string in a key and in a string value of the clock reply.
#[test]
fn scrub_strings_in_key_and_value_of_clock_reply_are_scrubbed() {
    let (_, dir) = run(
        "scrub-reply-clock",
        "/v2/clock",
        r#"{"FAKEKEY":"x FAKESECRET y"}"#,
    );
    assert_eq!(dir.read("clock.json"), "{\n  \"***\": \"x *** y\"\n}");
    assert_no_scrub_string(&dir);
}

// R-630: a reply body that is not JSON is scrubbed as text; entry is (200, None).
#[test]
fn scrub_strings_in_non_json_positions_reply_are_scrubbed() {
    let (entries, dir) = run(
        "scrub-reply-positions",
        "/v2/positions",
        "oops FAKEKEY FAKESECRET",
    );
    assert_eq!(dir.read("positions.json"), "oops *** ***");
    let entry = entries
        .iter()
        .find(|e| e.file == "positions.json")
        .expect("entry");
    assert_eq!(entry.status, 200);
    assert_eq!(entry.records, None);
    assert_no_scrub_string(&dir);
}

// R-630: a scrub string in a string value deep in the bars reply.
#[test]
fn scrub_string_in_bars_reply_is_scrubbed() {
    let (_, dir) = run(
        "scrub-reply-bars",
        "/v2/stocks/bars",
        r#"{"bars":{"SPY":[{"n":"FAKEKEY"}]}}"#,
    );
    assert!(dir.read("bars_sip_raw.json").contains("***"));
    assert_no_scrub_string(&dir);
}
