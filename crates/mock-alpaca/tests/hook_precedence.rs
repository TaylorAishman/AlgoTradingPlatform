//! R-638, R-639: which fault hook answers a request, and that a hook that
//! did not answer stays pending for a later request.

use pt_mock_alpaca::server::MockAlpaca;

#[derive(Clone, Copy, Debug)]
enum Hook {
    Fail,
    Nth,
    Reject,
    Reply,
}

fn set(mock: &MockAlpaca, hook: Hook) {
    match hook {
        Hook::Fail => mock.fail_next(1, 503),
        Hook::Nth => mock.reject_nth(1, 400),
        Hook::Reject => mock.reject_next("GET", "/v2/account", 1, 404),
        Hook::Reply => mock.reply_next("GET", "/v2/account", 200, "{"),
    }
}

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
    let text = resp.body_mut().read_to_string().expect("body reads");
    (status, text)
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
    let text = resp.body_mut().read_to_string().expect("body reads");
    (status, text)
}

fn seeded_mock() -> MockAlpaca {
    let mock = MockAlpaca::start();
    mock.seed_account("100000");
    mock
}

#[derive(Debug, PartialEq)]
enum Answer {
    Injected(u16),
    Raw(u16, &'static str),
    Seeded,
}

fn check(got: (u16, String), want: &Answer, what: &str) {
    match want {
        Answer::Injected(code) => {
            assert_eq!(got.0, *code, "{what}: status");
            let v: serde_json::Value = serde_json::from_str(&got.1)
                .unwrap_or_else(|e| panic!("{what}: injected body is JSON: {e}: {}", got.1));
            assert!(
                v["message"].is_string(),
                "{what}: message field in {}",
                got.1
            );
        }
        Answer::Raw(code, body) => {
            assert_eq!((got.0, got.1.as_str()), (*code, *body), "{what}");
        }
        Answer::Seeded => {
            assert_eq!(got.0, 200, "{what}: status");
            let v: serde_json::Value = serde_json::from_str(&got.1)
                .unwrap_or_else(|e| panic!("{what}: seeded body is JSON: {e}: {}", got.1));
            assert_eq!(v["cash"], "100000", "{what}: cash");
        }
    }
}

fn run(hooks: &[Hook], expected: &[Answer]) {
    let mock = seeded_mock();
    for h in hooks {
        set(&mock, *h);
    }
    for (i, want) in expected.iter().enumerate() {
        let got = get(&mock, "/v2/account");
        check(got, want, &format!("{hooks:?} request {}", i + 1));
    }
    let reqs = mock.requests();
    assert_eq!(reqs.len(), expected.len(), "{hooks:?}: requests()");
    for r in &reqs {
        assert_eq!((r.method.as_str(), r.path.as_str()), ("GET", "/v2/account"));
    }
}

fn run_both_orders(a: Hook, b: Hook, expected: &[Answer]) {
    run(&[a, b], expected);
    run(&[b, a], expected);
}

#[test]
fn fail_next_beats_reject_nth_on_the_first_request() {
    // R-638
    run_both_orders(Hook::Fail, Hook::Nth, &[Answer::Injected(503)]);
}

#[test]
fn fail_next_beats_reject_next_and_reject_next_stays_pending() {
    // R-638, R-639
    run_both_orders(
        Hook::Fail,
        Hook::Reject,
        &[Answer::Injected(503), Answer::Injected(404), Answer::Seeded],
    );
}

#[test]
fn fail_next_beats_reply_next_and_reply_next_stays_pending() {
    // R-638, R-639
    run_both_orders(
        Hook::Fail,
        Hook::Reply,
        &[Answer::Injected(503), Answer::Raw(200, "{"), Answer::Seeded],
    );
}

#[test]
fn reject_nth_beats_reject_next_and_reject_next_stays_pending() {
    // R-638, R-639
    run_both_orders(
        Hook::Nth,
        Hook::Reject,
        &[Answer::Injected(400), Answer::Injected(404), Answer::Seeded],
    );
}

#[test]
fn reject_nth_beats_reply_next_and_reply_next_stays_pending() {
    // R-638, R-639
    run_both_orders(
        Hook::Nth,
        Hook::Reply,
        &[Answer::Injected(400), Answer::Raw(200, "{"), Answer::Seeded],
    );
}

#[test]
fn reject_next_beats_reply_next_and_reply_next_stays_pending() {
    // R-638, R-639
    run_both_orders(
        Hook::Reject,
        Hook::Reply,
        &[Answer::Injected(404), Answer::Raw(200, "{"), Answer::Seeded],
    );
}

#[test]
fn four_hooks_answer_in_rank_order() {
    // R-638, R-639
    let expected = [
        Answer::Injected(503),
        Answer::Injected(404),
        Answer::Raw(200, "{"),
        Answer::Seeded,
    ];
    run(
        &[Hook::Fail, Hook::Nth, Hook::Reject, Hook::Reply],
        &expected,
    );
    run(
        &[Hook::Reply, Hook::Reject, Hook::Nth, Hook::Fail],
        &expected,
    );
}

#[test]
fn fail_next_twice_answers_two_requests_before_reply_next() {
    // R-639
    let expected = [
        Answer::Injected(503),
        Answer::Injected(503),
        Answer::Raw(200, "{"),
        Answer::Seeded,
    ];
    for reply_first in [false, true] {
        let mock = seeded_mock();
        if reply_first {
            mock.reply_next("GET", "/v2/account", 200, "{");
            mock.fail_next(2, 503);
        } else {
            mock.fail_next(2, 503);
            mock.reply_next("GET", "/v2/account", 200, "{");
        }
        for (i, want) in expected.iter().enumerate() {
            let got = get(&mock, "/v2/account");
            check(
                got,
                want,
                &format!("reply_first={reply_first} request {}", i + 1),
            );
        }
        let reqs = mock.requests();
        assert_eq!(reqs.len(), 4, "reply_first={reply_first}: requests()");
        for r in &reqs {
            assert_eq!(
                (r.method.as_str(), r.path.as_str()),
                ("GET", "/v2/account"),
                "reply_first={reply_first}"
            );
        }
    }
}

#[test]
fn fail_next_answers_a_post_before_reject_but_keep_which_answers_the_next() {
    // R-638, R-639
    for keep_first in [true, false] {
        let mock = seeded_mock();
        mock.seed_asset("SPY", true, true, true);
        if keep_first {
            mock.reject_but_keep_next_order(500);
            mock.fail_next(1, 503);
        } else {
            mock.fail_next(1, 503);
            mock.reject_but_keep_next_order(500);
        }

        let (s1, b1) = post_order(&mock, "c1");
        assert_eq!(s1, 503, "keep_first={keep_first}: first POST {b1}");
        let (s2, b2) = post_order(&mock, "c2");
        assert_eq!(s2, 500, "keep_first={keep_first}: second POST {b2}");

        let (ls, lb) = get(&mock, "/v2/orders?status=all");
        assert_eq!(ls, 200);
        let list: serde_json::Value = serde_json::from_str(&lb).expect("list is JSON");
        let ids: Vec<&str> = list
            .as_array()
            .expect("an array")
            .iter()
            .map(|o| o["client_order_id"].as_str().expect("id"))
            .collect();
        assert_eq!(ids, vec!["c2"], "keep_first={keep_first}");

        let reqs = mock.requests();
        let seen: Vec<(&str, &str)> = reqs
            .iter()
            .map(|r| (r.method.as_str(), r.path.as_str()))
            .collect();
        assert_eq!(
            seen,
            vec![
                ("POST", "/v2/orders"),
                ("POST", "/v2/orders"),
                ("GET", "/v2/orders"),
            ],
            "keep_first={keep_first}"
        );
    }
}
