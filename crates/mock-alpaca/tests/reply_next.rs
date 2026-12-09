//! R-578: `reply_next` answers one matching request with a given status and
//! body and changes nothing else.

use pt_mock_alpaca::server::MockAlpaca;

fn get(mock: &MockAlpaca, path: &str) -> (u16, String) {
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
    let status = resp.status().as_u16();
    let text = resp.body_mut().read_to_string().expect("body reads");
    (status, text)
}

#[test]
fn reply_next_answers_once_then_serves_the_seeded_account() {
    // R-578
    let mock = MockAlpaca::start();
    mock.seed_account("100000");
    mock.reply_next("GET", "/v2/account", 200, "{");

    let (status, body) = get(&mock, "/v2/account");
    assert_eq!(status, 200);
    assert_eq!(body, "{");

    let (status, body) = get(&mock, "/v2/account");
    assert_eq!(status, 200);
    let v: serde_json::Value = serde_json::from_str(&body).expect("second body is JSON");
    assert_eq!(v["cash"], "100000");
    assert_eq!(v["equity"], "100000");
    assert_eq!(v["status"], "ACTIVE");

    let reqs = mock.requests();
    let accounts = reqs
        .iter()
        .filter(|r| r.method == "GET" && r.path == "/v2/account")
        .count();
    assert_eq!(accounts, 2);
}

#[test]
fn reply_next_is_not_used_up_by_another_route() {
    // R-578
    let mock = MockAlpaca::start();
    mock.seed_account("100000");
    mock.set_clock(
        "2024-01-02T10:00:00-05:00",
        true,
        "2024-01-03T09:30:00-05:00",
        "2024-01-03T16:00:00-05:00",
    );
    mock.reply_next("GET", "/v2/account", 200, "{");

    let (status, body) = get(&mock, "/v2/account");
    assert_eq!((status, body.as_str()), (200, "{"));

    let (status, body) = get(&mock, "/v2/clock");
    assert_eq!(status, 200);
    let v: serde_json::Value = serde_json::from_str(&body).expect("clock is JSON");
    assert_eq!(v["timestamp"], "2024-01-02T10:00:00-05:00");
    assert_eq!(v["is_open"], true);
}

#[test]
fn clock_between_does_not_consume_the_pending_reply() {
    // R-578
    let mock = MockAlpaca::start();
    mock.seed_account("100000");
    mock.set_clock(
        "2024-01-02T10:00:00-05:00",
        true,
        "2024-01-03T09:30:00-05:00",
        "2024-01-03T16:00:00-05:00",
    );
    mock.reply_next("GET", "/v2/account", 200, "{");

    let (clock_status, _) = get(&mock, "/v2/clock");
    assert_eq!(clock_status, 200);

    let (status, body) = get(&mock, "/v2/account");
    assert_eq!((status, body.as_str()), (200, "{"));

    let (status, body) = get(&mock, "/v2/account");
    assert_eq!(status, 200);
    let v: serde_json::Value = serde_json::from_str(&body).expect("account is JSON");
    assert_eq!(v["cash"], "100000");

    let paths: Vec<String> = mock.requests().into_iter().map(|r| r.path).collect();
    assert_eq!(paths, ["/v2/clock", "/v2/account", "/v2/account"]);
}

#[test]
fn reply_next_uses_the_given_status() {
    // R-578
    let mock = MockAlpaca::start();
    mock.seed_account("100000");
    mock.reply_next("GET", "/v2/account", 503, "down");
    let (status, body) = get(&mock, "/v2/account");
    assert_eq!((status, body.as_str()), (503, "down"));
}

#[test]
fn reply_next_matches_a_path_prefix() {
    // R-578: the reply answers the next request whose path starts with `path`.
    let mock = MockAlpaca::start();
    mock.seed_asset("SPY", true, true, true);
    mock.reply_next("GET", "/v2/assets/", 404, r#"{"message":"not found"}"#);

    let (status, body) = get(&mock, "/v2/assets/SPY");
    assert_eq!((status, body.as_str()), (404, r#"{"message":"not found"}"#));

    let (status, body) = get(&mock, "/v2/assets/SPY");
    assert_eq!(status, 200);
    let v: serde_json::Value = serde_json::from_str(&body).expect("asset is JSON");
    assert_eq!(v["symbol"], "SPY");
}

#[test]
fn reply_next_sends_an_empty_body() {
    // R-578 edge case: an empty body is sent as given.
    let mock = MockAlpaca::start();
    mock.seed_account("100000");
    mock.reply_next("GET", "/v2/account", 200, "");
    let (status, body) = get(&mock, "/v2/account");
    assert_eq!((status, body.as_str()), (200, ""));
}

#[test]
fn reply_next_sends_status_599() {
    // R-578 edge case: status 599 is sent as given.
    let mock = MockAlpaca::start();
    mock.seed_account("100000");
    mock.reply_next("GET", "/v2/account", 599, "odd");
    let (status, body) = get(&mock, "/v2/account");
    assert_eq!((status, body.as_str()), (599, "odd"));
}

#[test]
fn two_replies_for_one_path_are_used_in_order() {
    // R-578 edge case: two hooks for one path are used oldest first.
    let mock = MockAlpaca::start();
    mock.seed_account("100000");
    mock.reply_next("GET", "/v2/account", 500, "first");
    mock.reply_next("GET", "/v2/account", 502, "second");

    assert_eq!(get(&mock, "/v2/account"), (500, "first".to_string()));
    assert_eq!(get(&mock, "/v2/account"), (502, "second".to_string()));
    let (status, body) = get(&mock, "/v2/account");
    assert_eq!(status, 200);
    let v: serde_json::Value = serde_json::from_str(&body).expect("account is JSON");
    assert_eq!(v["cash"], "100000");
}

#[test]
fn reply_next_answers_a_post_and_stores_no_order() {
    // R-578 edge case: a method other than GET; the reply changes no state.
    let mock = MockAlpaca::start();
    mock.seed_account("100000");
    mock.reply_next("POST", "/v2/orders", 201, r#"{"id":"scripted"}"#);
    // A GET on the same path does not use up a POST reply.
    let (status, body) = get(&mock, "/v2/orders?status=all");
    assert_eq!((status, body.as_str()), (200, "[]"));

    let agent: ureq::Agent = ureq::Agent::config_builder()
        .http_status_as_error(false)
        .proxy(None)
        .build()
        .into();
    let order = serde_json::json!({
        "symbol": "SPY",
        "qty": "10",
        "side": "buy",
        "type": "market",
        "time_in_force": "day",
        "client_order_id": "c1",
    })
    .to_string();
    let mut resp = agent
        .post(&format!("{}/v2/orders", mock.url()))
        .header("APCA-API-KEY-ID", "key")
        .header("APCA-API-SECRET-KEY", "secret")
        .header("Content-Type", "application/json")
        .send(order)
        .expect("the request reaches the mock");
    assert_eq!(resp.status().as_u16(), 201);
    let text = resp.body_mut().read_to_string().expect("body reads");
    assert_eq!(text, r#"{"id":"scripted"}"#);

    let (status, body) = get(&mock, "/v2/orders?status=all");
    assert_eq!((status, body.as_str()), (200, "[]"));
    let methods: Vec<String> = mock.requests().into_iter().map(|r| r.method).collect();
    assert_eq!(methods, ["GET", "POST", "GET"]);
}
