//! R-642: `reply_next` compares its path with the request path without the query.
//! Pins as-built behaviour (D-82), so these tests pass at once.

use pt_mock_alpaca::server::MockAlpaca;

fn get(mock: &MockAlpaca, path_and_query: &str) -> (u16, String) {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .http_status_as_error(false)
        .proxy(None)
        .build()
        .into();
    let mut resp = agent
        .get(&format!("{}{}", mock.url(), path_and_query))
        .header("APCA-API-KEY-ID", "key")
        .header("APCA-API-SECRET-KEY", "secret")
        .call()
        .expect("the request reaches the mock");
    let status = resp.status().as_u16();
    let text = resp.body_mut().read_to_string().expect("body reads");
    (status, text)
}

fn seeded_mock() -> MockAlpaca {
    let mock = MockAlpaca::start();
    mock.seed_account("100000");
    mock
}

// R-642: the exact path matches although the request has a query.
#[test]
fn reply_next_matches_the_path_of_a_request_with_a_query() {
    let mock = seeded_mock();
    mock.reply_next("GET", "/v2/orders", 200, "[1]");
    let first = get(&mock, "/v2/orders?status=all");
    let second = get(&mock, "/v2/orders?status=all");
    assert_eq!(first, (200, "[1]".to_string()));
    assert_eq!(second, (200, "[]".to_string()));
    let requests = mock.requests();
    assert_eq!(requests.len(), 2);
    assert_eq!(requests[0].query, "status=all");
    assert_eq!(requests[1].query, "status=all");
}

// R-642: a prefix of the path matches.
#[test]
fn reply_next_matches_a_path_prefix() {
    let mock = seeded_mock();
    mock.reply_next("GET", "/v2/ord", 200, "[1]");
    assert_eq!(
        get(&mock, "/v2/orders?status=all"),
        (200, "[1]".to_string())
    );
}

// R-642: a hook path holding the query never matches, and is not used up.
#[test]
fn reply_next_with_a_query_in_its_path_matches_nothing() {
    let mock = seeded_mock();
    mock.reply_next("GET", "/v2/orders?status=all", 200, "[1]");
    assert_eq!(get(&mock, "/v2/orders?status=all"), (200, "[]".to_string()));
    assert_eq!(get(&mock, "/v2/orders?status=all"), (200, "[]".to_string()));
}

// R-642: the empty path is a prefix of every path.
#[test]
fn reply_next_with_an_empty_path_matches_any_request() {
    let mock = seeded_mock();
    mock.reply_next("GET", "", 200, "x");
    assert_eq!(get(&mock, "/v2/account"), (200, "x".to_string()));
}
