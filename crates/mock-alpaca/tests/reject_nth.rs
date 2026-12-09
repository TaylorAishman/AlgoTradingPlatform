//! R-579: `reject_nth(k, status)` answers exactly the `k`th request from now
//! with `status` and a JSON body with a `message`.

use pt_mock_alpaca::server::MockAlpaca;

fn agent() -> ureq::Agent {
    ureq::Agent::config_builder()
        .http_status_as_error(false)
        .proxy(None)
        .build()
        .into()
}

fn get(mock: &MockAlpaca, path: &str) -> (u16, String) {
    let mut resp = agent()
        .get(&format!("{}{}", mock.url(), path))
        .header("APCA-API-KEY-ID", "key")
        .header("APCA-API-SECRET-KEY", "secret")
        .call()
        .expect("the request reaches the mock");
    let status = resp.status().as_u16();
    (
        status,
        resp.body_mut().read_to_string().expect("body reads"),
    )
}

fn post_order(mock: &MockAlpaca, client_order_id: &str) -> (u16, String) {
    let body = serde_json::json!({
        "symbol": "SPY",
        "qty": "10",
        "side": "buy",
        "type": "market",
        "time_in_force": "day",
        "client_order_id": client_order_id,
    })
    .to_string();
    let mut resp = agent()
        .post(&format!("{}/v2/orders", mock.url()))
        .header("APCA-API-KEY-ID", "key")
        .header("APCA-API-SECRET-KEY", "secret")
        .header("Content-Type", "application/json")
        .send(body)
        .expect("the request reaches the mock");
    let status = resp.status().as_u16();
    (
        status,
        resp.body_mut().read_to_string().expect("body reads"),
    )
}

fn order_count(mock: &MockAlpaca) -> usize {
    let (status, body) = get(mock, "/v2/orders?status=all");
    assert_eq!(status, 200);
    let v: serde_json::Value = serde_json::from_str(&body).expect("orders json");
    v.as_array().expect("an array").len()
}

#[test]
fn reject_nth_rejects_only_the_third_request() {
    // R-579
    let mock = MockAlpaca::start();
    mock.seed_account("100000");
    mock.reject_nth(3, 400);

    let statuses: Vec<u16> = (0..4).map(|_| get(&mock, "/v2/account").0).collect();
    assert_eq!(statuses, vec![200, 200, 400, 200]);
}

#[test]
fn reject_nth_body_is_json_with_a_message() {
    // R-579
    let mock = MockAlpaca::start();
    mock.seed_account("100000");
    mock.reject_nth(1, 400);
    let (status, body) = get(&mock, "/v2/account");
    assert_eq!(status, 400);
    let v: serde_json::Value = serde_json::from_str(&body).expect("body is JSON");
    assert!(v["message"].is_string());
}

#[test]
fn reject_nth_counts_requests_of_any_route_and_records_them() {
    // R-579
    let mock = MockAlpaca::start();
    mock.seed_account("100000");
    mock.reject_nth(2, 503);
    assert_eq!(get(&mock, "/v2/orders?status=all").0, 200);
    assert_eq!(get(&mock, "/v2/account").0, 503);
    assert_eq!(get(&mock, "/v2/account").0, 200);
    assert_eq!(mock.requests().len(), 3);
}

#[test]
fn rejected_order_post_leaves_no_order() {
    // R-579
    let mock = MockAlpaca::start();
    mock.reject_nth(2, 400);
    assert_eq!(post_order(&mock, "c1").0, 200);
    assert_eq!(post_order(&mock, "c2").0, 400);
    assert_eq!(post_order(&mock, "c3").0, 200);
    // The three posts plus this list were requests 1..=4 from the call; the
    // list is request 4 and answered normally.
    let (_, body) = get(&mock, "/v2/orders?status=all");
    let v: serde_json::Value = serde_json::from_str(&body).expect("orders json");
    let ids: Vec<&str> = v
        .as_array()
        .expect("an array")
        .iter()
        .map(|o| o["client_order_id"].as_str().expect("id"))
        .collect();
    assert_eq!(ids.len(), 2);
    assert!(ids.contains(&"c1") && ids.contains(&"c3"));
    assert!(!ids.contains(&"c2"));
}

#[test]
fn reject_nth_zero_rejects_nothing() {
    // R-579 edge: k == 0
    let mock = MockAlpaca::start();
    mock.seed_account("100000");
    mock.reject_nth(0, 400);
    for _ in 0..3 {
        assert_eq!(get(&mock, "/v2/account").0, 200);
    }
}

#[test]
fn reject_nth_past_the_last_request_never_fires() {
    // R-579 edge
    let mock = MockAlpaca::start();
    mock.seed_account("100000");
    mock.reject_nth(10, 400);
    for _ in 0..3 {
        assert_eq!(get(&mock, "/v2/account").0, 200);
    }
    assert_eq!(order_count(&mock), 0);
}

#[test]
fn second_reject_nth_replaces_the_first() {
    // R-579 edge
    let mock = MockAlpaca::start();
    mock.seed_account("100000");
    mock.reject_nth(1, 400);
    mock.reject_nth(2, 500);
    let statuses: Vec<u16> = (0..3).map(|_| get(&mock, "/v2/account").0).collect();
    assert_eq!(statuses, vec![200, 500, 200]);
}

#[test]
fn reject_nth_applies_to_delete() {
    // R-579 edge: DELETE
    let mock = MockAlpaca::start();
    mock.reject_nth(1, 422);
    let resp = agent()
        .delete(&format!("{}/v2/orders/abc", mock.url()))
        .header("APCA-API-KEY-ID", "key")
        .header("APCA-API-SECRET-KEY", "secret")
        .call()
        .expect("the request reaches the mock");
    assert_eq!(resp.status().as_u16(), 422);
}
