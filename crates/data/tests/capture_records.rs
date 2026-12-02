//! R-633: `records` follows the rule of Arch 6.2 (D-68): one `reply_next` with status 200
//! per capture, the count taken on the body as received.

mod capture_common;

use capture_common::{capture_mock, config, today, Scratch};
use pt_alpaca::http::loopback_client;
use pt_data::capture::capture;
use serde_json::Value;

/// Captures with one 200 reply `body` for `route`; returns the `records` of the entry
/// `file` as returned, the `records` of that entry in `MANIFEST.json`, and the number
/// of requests the mock recorded.
fn records_of(
    name: &str,
    route: &str,
    file: &str,
    body: &str,
    scrub: &[String],
) -> (Option<usize>, Value, usize) {
    let mock = capture_mock("SPY");
    mock.reply_next("GET", route, 200, body);
    let http = loopback_client(&mock.url()).expect("loopback");
    let dir = Scratch::new(name);
    let entries = capture(&http, &config(), dir.path(), scrub, today()).expect("capture");
    let entry = entries
        .iter()
        .find(|e| e.file == file)
        .expect("entry present");
    assert_eq!(entry.status, 200, "{name}: status");
    let manifest: Value = serde_json::from_str(&dir.read("MANIFEST.json")).expect("manifest json");
    let listed = manifest["entries"]
        .as_array()
        .expect("entries array")
        .iter()
        .find(|e| e["file"] == file)
        .expect("manifest entry")["records"]
        .clone();
    (entry.records, listed, mock.requests().len())
}

fn expect_count(name: &str, route: &str, file: &str, body: &str, want: Option<usize>) {
    let (got, listed, _) = records_of(name, route, file, body, &[]);
    assert_eq!(got, want, "{name}: entry records for {body:?}");
    let want_json = match want {
        Some(n) => Value::from(n),
        None => Value::Null,
    };
    assert_eq!(listed, want_json, "{name}: manifest records for {body:?}");
}

// R-633 (D-68): the length of a JSON array.
#[test]
fn empty_array_body_counts_zero() {
    expect_count("rec-arr0", "/v2/clock", "clock.json", "[]", Some(0));
}

#[test]
fn array_body_counts_its_length() {
    expect_count("rec-arr3", "/v2/clock", "clock.json", "[1,2,3]", Some(3));
}

// R-633 (D-68): an object in a file that is not `bars_` counts 1.
#[test]
fn object_body_outside_bars_counts_one() {
    expect_count("rec-obj", "/v2/clock", "clock.json", "{}", Some(1));
}

// R-633 (D-68): a scalar, a body that is not JSON and the empty body give None.
#[test]
fn number_body_gives_none() {
    expect_count("rec-num", "/v2/clock", "clock.json", "7", None);
}

#[test]
fn string_body_gives_none() {
    expect_count("rec-str", "/v2/clock", "clock.json", "\"x\"", None);
}

#[test]
fn null_body_gives_none() {
    expect_count("rec-null", "/v2/clock", "clock.json", "null", None);
}

#[test]
fn non_json_body_gives_none() {
    expect_count("rec-text", "/v2/clock", "clock.json", "not json", None);
}

#[test]
fn empty_body_gives_none() {
    expect_count("rec-empty", "/v2/clock", "clock.json", "", None);
}

// R-633 (D-68): the sum of the array lengths under `bars`; the page token is not
// followed, so the capture still sends eleven requests.
#[test]
fn bars_count_is_the_sum_of_the_arrays_and_the_page_token_is_not_followed() {
    let (got, listed, requests) = records_of(
        "rec-bars-sum",
        "/v2/stocks/bars",
        "bars_sip_raw.json",
        r#"{"bars":{"SPY":[{},{}],"QQQ":[{}]},"next_page_token":"abc"}"#,
        &[],
    );
    assert_eq!(got, Some(3));
    assert_eq!(listed, Value::from(3));
    assert_eq!(requests, 11);
}

#[test]
fn empty_bars_object_counts_zero() {
    expect_count(
        "rec-bars-empty",
        "/v2/stocks/bars",
        "bars_sip_raw.json",
        r#"{"bars":{}}"#,
        Some(0),
    );
}

// R-633 (D-68): a value under `bars` that is not an array adds 0.
#[test]
fn non_array_value_under_bars_adds_zero() {
    expect_count(
        "rec-bars-seven",
        "/v2/stocks/bars",
        "bars_sip_raw.json",
        r#"{"bars":{"SPY":7}}"#,
        Some(0),
    );
}

// R-633 (D-68): `bars` missing or not an object gives None.
#[test]
fn null_bars_gives_none() {
    expect_count(
        "rec-bars-null",
        "/v2/stocks/bars",
        "bars_sip_raw.json",
        r#"{"bars":null}"#,
        None,
    );
}

#[test]
fn missing_bars_gives_none() {
    expect_count(
        "rec-bars-missing",
        "/v2/stocks/bars",
        "bars_sip_raw.json",
        r#"{"x":1}"#,
        None,
    );
}

// R-633 (D-68): an array body in a `bars_` file gives its length.
#[test]
fn array_body_in_a_bars_file_counts_its_length() {
    expect_count(
        "rec-bars-arr",
        "/v2/stocks/bars",
        "bars_sip_raw.json",
        "[1,2]",
        Some(2),
    );
}

// R-633 (D-68): the count is taken on the body as received, before `redact`. Scrubbing
// "A" and "B" makes the keys "A" and "B" the same key `***` in the stored text, which
// would count 1; the count of the body as received is 2.
#[test]
fn count_is_taken_before_redact() {
    let scrub = vec!["A".to_string(), "B".to_string()];
    let (got, listed, _) = records_of(
        "rec-before-redact",
        "/v2/stocks/bars",
        "bars_sip_raw.json",
        r#"{"bars":{"A":[{}],"B":[{}]}}"#,
        &scrub,
    );
    assert_eq!(got, Some(2));
    assert_eq!(listed, Value::from(2));
}
