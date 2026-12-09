//! R-640: a fault hook answers a request that lacks the key headers.
//! Pins as-built behaviour (D-81), so these tests pass at once.

use pt_mock_alpaca::server::MockAlpaca;

fn agent() -> ureq::Agent {
    ureq::Agent::config_builder()
        .http_status_as_error(false)
        .proxy(None)
        .build()
        .into()
}

fn read(mut resp: ureq::http::Response<ureq::Body>) -> (u16, String) {
    let status = resp.status().as_u16();
    let text = resp.body_mut().read_to_string().expect("body reads");
    (status, text)
}

fn get(mock: &MockAlpaca, path: &str, headers: &[(&str, &str)]) -> (u16, String) {
    let mut req = agent().get(&format!("{}{}", mock.url(), path));
    for (k, v) in headers {
        req = req.header(*k, *v);
    }
    read(req.call().expect("the request reaches the mock"))
}

const KEYS: [(&str, &str); 2] = [
    ("APCA-API-KEY-ID", "key"),
    ("APCA-API-SECRET-KEY", "secret"),
];

fn seeded_mock() -> MockAlpaca {
    let mock = MockAlpaca::start();
    mock.seed_account("100000");
    mock
}

/// True when `body` is JSON whose `cash` is the seeded "100000".
fn is_seeded(body: &str) -> bool {
    match serde_json::from_str::<serde_json::Value>(body) {
        Ok(v) => v["cash"] == "100000",
        Err(_) => false,
    }
}

/// Two requests without keys, then one with keys.
fn three(mock: &MockAlpaca) -> [(u16, bool); 3] {
    let a = get(mock, "/v2/account", &[]);
    let b = get(mock, "/v2/account", &[]);
    let c = get(mock, "/v2/account", &KEYS);
    [
        (a.0, is_seeded(&a.1)),
        (b.0, is_seeded(&b.1)),
        (c.0, is_seeded(&c.1)),
    ]
}

// R-640: reply_next answers without keys.
#[test]
fn reply_next_answers_a_request_without_keys() {
    let mock = seeded_mock();
    mock.reply_next("GET", "/v2/account", 200, "{");
    let a = get(&mock, "/v2/account", &[]);
    let b = get(&mock, "/v2/account", &[]);
    let c = get(&mock, "/v2/account", &KEYS);
    assert_eq!(a, (200, "{".to_string()));
    assert_eq!(b.0, 401);
    assert_eq!(c.0, 200);
    assert!(is_seeded(&c.1), "seeded cash: {}", c.1);
}

// R-640: fail_next answers without keys.
#[test]
fn fail_next_answers_a_request_without_keys() {
    let mock = seeded_mock();
    mock.fail_next(1, 503);
    let r = three(&mock);
    assert_eq!(r, [(503, false), (401, false), (200, true)]);
}

// R-640: reject_next answers without keys.
#[test]
fn reject_next_answers_a_request_without_keys() {
    let mock = seeded_mock();
    mock.reject_next("GET", "/v2/account", 1, 404);
    let r = three(&mock);
    assert_eq!(r, [(404, false), (401, false), (200, true)]);
}

// R-640: reject_nth answers without keys.
#[test]
fn reject_nth_answers_a_request_without_keys() {
    let mock = seeded_mock();
    mock.reject_nth(1, 400);
    let r = three(&mock);
    assert_eq!(r, [(400, false), (401, false), (200, true)]);
}

// R-640: with no hook, a request without keys is 401.
#[test]
fn no_hook_refuses_a_request_without_keys() {
    let mock = seeded_mock();
    let r = three(&mock);
    assert_eq!(r, [(401, false), (401, false), (200, true)]);
}

// R-640 edge: a request with one of the two key headers is as without keys.
#[test]
fn one_key_header_is_as_without_keys() {
    let mock = seeded_mock();
    mock.fail_next(1, 503);
    let first = get(&mock, "/v2/account", &[("APCA-API-KEY-ID", "key")]);
    let second = get(&mock, "/v2/account", &[("APCA-API-SECRET-KEY", "secret")]);
    let third = get(&mock, "/v2/account", &KEYS);
    assert_eq!(first.0, 503);
    assert_eq!(second.0, 401);
    assert_eq!(third.0, 200);
    assert!(is_seeded(&third.1), "seeded cash: {}", third.1);
}

// R-640 edge: POST /v2/orders without keys under reply_next is 201 `{}` and
// the mock holds no order.
#[test]
fn reply_next_answers_a_post_without_keys_and_stores_no_order() {
    let mock = seeded_mock();
    mock.reply_next("POST", "/v2/orders", 201, "{}");
    let body = serde_json::json!({
        "symbol": "SPY",
        "qty": "10",
        "side": "buy",
        "type": "market",
        "time_in_force": "day",
        "client_order_id": "c1",
    })
    .to_string();
    let resp = agent()
        .post(&format!("{}/v2/orders", mock.url()))
        .header("Content-Type", "application/json")
        .send(body)
        .expect("the request reaches the mock");
    assert_eq!(read(resp), (201, "{}".to_string()));
    let orders = get(&mock, "/v2/orders?status=all", &KEYS);
    assert_eq!(orders, (200, "[]".to_string()));
    let methods: Vec<String> = mock.requests().into_iter().map(|r| r.method).collect();
    assert_eq!(methods, ["POST", "GET"]);
}
