//! R-580: the mock's account, clock, calendar, asset and bars responses use only keys
//! and types found in the captured Alpaca paper responses (card alpaca-paper).

use pt_mock_alpaca::server::MockAlpaca;
use serde_json::Value;
use std::path::PathBuf;

fn captured_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../alpaca/tests/fixtures/captured")
}

fn manifest_entries() -> Vec<Value> {
    let manifest_text = std::fs::read_to_string(captured_dir().join("MANIFEST.json"))
        .expect("the captured MANIFEST.json exists");
    let manifest: Value = serde_json::from_str(&manifest_text).expect("MANIFEST.json is JSON");
    manifest["entries"]
        .as_array()
        .expect("entries is an array")
        .clone()
}

/// The captured body of `file` when its manifest status is 200, `None` for another status.
/// Fails when the manifest has no entry for `file` or the file is missing.
fn captured_if_200(file: &str) -> Option<Value> {
    let entries = manifest_entries();
    let entry = entries
        .iter()
        .find(|e| e["file"] == file)
        .unwrap_or_else(|| panic!("MANIFEST.json has no entry for {file}"));
    let text = std::fs::read_to_string(captured_dir().join(file))
        .unwrap_or_else(|e| panic!("captured file {file} is missing: {e}"));
    if entry["status"] != 200 {
        return None;
    }
    let body = serde_json::from_str(&text).unwrap_or_else(|e| panic!("{file} is not JSON: {e}"));
    Some(body)
}

/// The captured body of `file`; fails when the file is missing or its manifest status is not 200.
fn captured(file: &str) -> Value {
    match captured_if_200(file) {
        Some(body) => body,
        None => panic!("captured status of {file} is not 200"),
    }
}

/// The value of `name` in the query of `request`.
fn query_param<'a>(request: &'a str, name: &str) -> &'a str {
    let query = request
        .split_once('?')
        .unwrap_or_else(|| panic!("{request} has no query"))
        .1;
    for pair in query.split('&') {
        if let Some((key, value)) = pair.split_once('=') {
            if key == name {
                return value;
            }
        }
    }
    panic!("{request} has no `{name}` parameter");
}

fn get_json(mock: &MockAlpaca, path: &str) -> Value {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .http_status_as_error(false)
        .proxy(None)
        .build()
        .into();
    let mut resp = agent
        .get(&format!("{}{}", mock.url(), path))
        .header("APCA-API-KEY-ID", "key")
        .header("APCA-API-SECRET-KEY", "secret")
        .call()
        .expect("the request reaches the mock");
    assert_eq!(resp.status().as_u16(), 200, "GET {path}");
    let text = resp.body_mut().read_to_string().expect("body is text");
    serde_json::from_str(&text).expect("body is JSON")
}

fn json_type(v: &Value) -> &'static str {
    match v {
        Value::Null => "null",
        Value::Bool(_) => "boolean",
        Value::Number(_) => "number",
        Value::String(_) => "string",
        Value::Array(_) => "array",
        Value::Object(_) => "object",
    }
}

/// Every key of the mock object exists in the real object with the same JSON type.
fn assert_keys_and_types(what: &str, mock: &Value, real: &Value) {
    let mock = mock
        .as_object()
        .unwrap_or_else(|| panic!("{what}: mock value is not an object"));
    let real = real
        .as_object()
        .unwrap_or_else(|| panic!("{what}: captured value is not an object"));
    let bad: Vec<String> = mock
        .iter()
        .filter_map(|(k, v)| match real.get(k) {
            None => Some(format!("{what}: key `{k}` is not in the captured response")),
            Some(r) if json_type(r) != json_type(v) => Some(format!(
                "{what}: key `{k}` is {} in the mock, {} in the captured response",
                json_type(v),
                json_type(r)
            )),
            Some(_) => None,
        })
        .collect();
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

fn first(v: &Value) -> &Value {
    v.as_array()
        .expect("a JSON array")
        .first()
        .expect("a first element")
}

#[test]
fn mock_account_uses_only_captured_keys_and_types() {
    // R-580
    let mock = MockAlpaca::start();
    mock.seed_account("100000");
    let got = get_json(&mock, "/v2/account");
    assert_keys_and_types("/v2/account", &got, &captured("account.json"));
}

#[test]
fn mock_clock_uses_only_captured_keys_and_types() {
    // R-580
    let mock = MockAlpaca::start();
    mock.set_clock(
        "2026-12-02T23:58:47-05:00",
        false,
        "2026-12-03T09:30:00-05:00",
        "2026-12-03T16:00:00-05:00",
    );
    let got = get_json(&mock, "/v2/clock");
    assert_keys_and_types("/v2/clock", &got, &captured("clock.json"));
}

#[test]
fn mock_calendar_first_entry_uses_only_captured_keys_and_types() {
    // R-580: checked only when the captured calendar has status 200.
    let Some(real) = captured_if_200("calendar.json") else {
        return;
    };
    let mock = MockAlpaca::start();
    mock.seed_sessions(&["2026-11-03", "2026-11-04"]);
    let got = get_json(&mock, "/v2/calendar?start=2026-11-03&end=2026-12-03");
    assert_keys_and_types("/v2/calendar", first(&got), first(&real));
}

#[test]
fn mock_asset_uses_only_captured_keys_and_types() {
    // R-580
    let mock = MockAlpaca::start();
    mock.seed_asset("SPY", true, true, true);
    let got = get_json(&mock, "/v2/assets/SPY");
    assert_keys_and_types("/v2/assets/SPY", &got, &captured("asset.json"));
}

#[test]
fn mock_bars_envelope_and_first_bar_use_only_captured_keys_and_types() {
    // R-580: every bars file with captured status 200, with its own feed and adjustment.
    let mut checked = 0;
    for entry in manifest_entries() {
        let file = entry["file"].as_str().expect("file is a string");
        if !file.starts_with("bars_") {
            continue;
        }
        let Some(real) = captured_if_200(file) else {
            continue;
        };
        let request = entry["request"].as_str().expect("request is a string");
        let feed = query_param(request, "feed");
        let adjustment = query_param(request, "adjustment");
        let mock = MockAlpaca::start();
        mock.seed_bars(
            adjustment,
            feed,
            vec![(
                "SPY".to_string(),
                "2026-11-19".to_string(),
                737.5,
                739.75,
                715.5,
                715.75,
                2674961,
            )],
        );
        let path = format!(
            "/v2/stocks/bars?symbols=SPY&timeframe=1Day&start=2026-11-19&end=2026-12-02&adjustment={adjustment}&feed={feed}&limit=10000&sort=asc"
        );
        let got = get_json(&mock, &path);
        assert_keys_and_types(&format!("{file}: /v2/stocks/bars"), &got, &real);
        assert_keys_and_types(
            &format!("{file}: /v2/stocks/bars bars"),
            &got["bars"],
            &real["bars"],
        );
        assert_keys_and_types(
            &format!("{file}: /v2/stocks/bars first bar"),
            first(&got["bars"]["SPY"]),
            first(&real["bars"]["SPY"]),
        );
        checked += 1;
    }
    assert!(
        checked >= 1,
        "no bars file with captured status 200 was checked"
    );
}
