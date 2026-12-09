//! R-641: every recorded request counts toward `k` of `reject_nth`.

use pt_mock_alpaca::server::MockAlpaca;

fn agent() -> ureq::Agent {
    ureq::Agent::config_builder()
        .http_status_as_error(false)
        .proxy(None)
        .build()
        .into()
}

fn get_account(mock: &MockAlpaca, keys: bool) -> (u16, String) {
    let mut req = agent().get(&format!("{}/v2/account", mock.url()));
    if keys {
        req = req
            .header("APCA-API-KEY-ID", "key")
            .header("APCA-API-SECRET-KEY", "secret");
    }
    let mut resp = req.call().expect("the request reaches the mock");
    let status = resp.status().as_u16();
    let text = resp.body_mut().read_to_string().expect("body reads");
    (status, text)
}

fn seeded_mock() -> MockAlpaca {
    let mock = MockAlpaca::start();
    mock.seed_account("100000");
    mock
}

fn is_seeded(reply: &(u16, String)) -> bool {
    reply.0 == 200 && reply.1.contains("\"cash\":\"100000\"")
}

// R-641: a request without keys (401) counts; reply_next answers the next one.
#[test]
fn reject_nth_three_counts_unkeyed_request_and_reply_next_answer() {
    let mock = seeded_mock();
    mock.reject_nth(3, 400);
    assert_eq!(get_account(&mock, false).0, 401);
    mock.reply_next("GET", "/v2/account", 200, "{");
    assert_eq!(get_account(&mock, true), (200, "{".to_string()));
    assert_eq!(get_account(&mock, true).0, 400);
    assert!(is_seeded(&get_account(&mock, true)));
    assert_eq!(mock.requests().len(), 4);
}

// R-641: a request answered by fail_next counts.
#[test]
fn reject_nth_two_counts_request_answered_by_fail_next() {
    let mock = seeded_mock();
    mock.reject_nth(2, 400);
    mock.fail_next(1, 503);
    assert_eq!(get_account(&mock, true).0, 503);
    assert_eq!(get_account(&mock, true).0, 400);
    assert!(is_seeded(&get_account(&mock, true)));
}

// R-641: a request answered by reject_next counts.
#[test]
fn reject_nth_two_counts_request_answered_by_reject_next() {
    let mock = seeded_mock();
    mock.reject_nth(2, 400);
    mock.reject_next("GET", "/v2/account", 1, 404);
    assert_eq!(get_account(&mock, true).0, 404);
    assert_eq!(get_account(&mock, true).0, 400);
    assert!(is_seeded(&get_account(&mock, true)));
}

// R-641: reject_nth(1) is spent on its first request, which fail_next answers.
#[test]
fn reject_nth_one_is_spent_under_fail_next_one() {
    let mock = seeded_mock();
    mock.reject_nth(1, 400);
    mock.fail_next(1, 503);
    let replies = [
        get_account(&mock, true),
        get_account(&mock, true),
        get_account(&mock, true),
    ];
    assert_eq!(replies[0].0, 503);
    assert!(is_seeded(&replies[1]));
    assert!(is_seeded(&replies[2]));
    assert!(replies.iter().all(|r| r.0 != 400));
}

// R-641: reject_nth(1) is spent on the first request even when fail_next(2) answers two.
#[test]
fn reject_nth_one_is_spent_under_fail_next_two() {
    let mock = seeded_mock();
    mock.reject_nth(1, 400);
    mock.fail_next(2, 503);
    let replies = [
        get_account(&mock, true),
        get_account(&mock, true),
        get_account(&mock, true),
    ];
    assert_eq!(replies[0].0, 503);
    assert_eq!(replies[1].0, 503);
    assert!(is_seeded(&replies[2]));
    assert!(replies.iter().all(|r| r.0 != 400));
}
