//! R-581: the mock's order, position and fill responses use only keys and types found in
//! the captured Alpaca paper responses, wherever a real record was captured (card
//! alpaca-paper). With no captured record the check asserts only that the captured body
//! is `[]`.

use pt_mock_alpaca::server::MockAlpaca;
use serde_json::Value;
use std::path::PathBuf;

fn captured_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../alpaca/tests/fixtures/captured")
}

/// The captured body of `file` and its manifest `records`; fails when the file or its
/// manifest entry is missing or the status is not 200.
fn captured(file: &str) -> (Value, u64) {
    let dir = captured_dir();
    let manifest_text = std::fs::read_to_string(dir.join("MANIFEST.json"))
        .expect("the captured MANIFEST.json exists");
    let manifest: Value = serde_json::from_str(&manifest_text).expect("MANIFEST.json is JSON");
    let entry = manifest["entries"]
        .as_array()
        .expect("entries is an array")
        .iter()
        .find(|e| e["file"] == file)
        .unwrap_or_else(|| panic!("MANIFEST.json has no entry for {file}"));
    assert_eq!(entry["status"], 200, "captured status of {file}");
    let records = entry["records"]
        .as_u64()
        .unwrap_or_else(|| panic!("records of {file} is not a number"));
    let text = std::fs::read_to_string(dir.join(file))
        .unwrap_or_else(|e| panic!("captured file {file} is missing: {e}"));
    let body: Value =
        serde_json::from_str(&text).unwrap_or_else(|e| panic!("{file} is not JSON: {e}"));
    (body, records)
}

fn agent() -> ureq::Agent {
    ureq::Agent::config_builder()
        .http_status_as_error(false)
        .proxy(None)
        .build()
        .into()
}

fn get_json(mock: &MockAlpaca, path: &str) -> Value {
    let mut resp = agent()
        .get(&format!("{}{}", mock.url(), path))
        .header("APCA-API-KEY-ID", "key")
        .header("APCA-API-SECRET-KEY", "secret")
        .call()
        .expect("the request reaches the mock");
    assert_eq!(resp.status().as_u16(), 200, "GET {path}");
    let text = resp.body_mut().read_to_string().expect("body is text");
    serde_json::from_str(&text).expect("body is JSON")
}

fn post_order(mock: &MockAlpaca, client_order_id: &str) {
    let body = serde_json::json!({
        "symbol": "SPY",
        "qty": "10",
        "side": "buy",
        "type": "market",
        "time_in_force": "day",
        "client_order_id": client_order_id,
    })
    .to_string();
    let resp = agent()
        .post(&format!("{}/v2/orders", mock.url()))
        .header("APCA-API-KEY-ID", "key")
        .header("APCA-API-SECRET-KEY", "secret")
        .header("Content-Type", "application/json")
        .send(body)
        .expect("the request reaches the mock");
    assert_eq!(resp.status().as_u16(), 200, "POST /v2/orders");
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

/// The R-581 check of one endpoint: the key and type check against the first captured
/// record, or, with `records` 0, only that the captured body is `[]`.
fn check_endpoint(what: &str, file: &str, mock_body: &Value) {
    let mock_list = mock_body.as_array().expect("the mock answers an array");
    assert!(!mock_list.is_empty(), "{what}: the mock holds a record");
    let (real, records) = captured(file);
    let real_list = real.as_array().expect("the captured body is an array");
    assert_eq!(real_list.len() as u64, records, "{what}: manifest records");
    if records == 0 {
        assert_eq!(real, serde_json::json!([]), "{what}: captured body");
    } else {
        assert_keys_and_types(what, &mock_list[0], &real_list[0]);
    }
}

fn seeded() -> MockAlpaca {
    let mock = MockAlpaca::start();
    mock.seed_account("100000");
    mock.seed_asset("SPY", true, true, true);
    mock
}

#[test]
fn mock_order_uses_only_captured_keys_and_types() {
    // R-581
    let mock = seeded();
    post_order(&mock, "conf-1");
    let got = get_json(&mock, "/v2/orders?status=all&direction=desc&limit=50");
    check_endpoint("/v2/orders", "orders.json", &got);
}

#[test]
fn mock_position_uses_only_captured_keys_and_types() {
    // R-581
    let mock = seeded();
    mock.seed_position("SPY", 10);
    let got = get_json(&mock, "/v2/positions");
    check_endpoint("/v2/positions", "positions.json", &got);
}

#[test]
fn mock_fill_activity_uses_only_captured_keys_and_types() {
    // R-581
    let mock = seeded();
    post_order(&mock, "conf-2");
    mock.fill("conf-2", 10, "100.50");
    let got = get_json(
        &mock,
        "/v2/account/activities/FILL?direction=desc&page_size=50",
    );
    check_endpoint("/v2/account/activities/FILL", "activities.json", &got);
}
