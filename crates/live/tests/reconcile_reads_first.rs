//! R-662: `reconcile` makes every broker request of a call before its first store write.

mod common;

use common::{d, LiveFixture};
use pt_alpaca::error::AlpacaError;
use pt_gate::owner::Stage;
use pt_live::error::LiveError;
use pt_live::reconcile::reconcile;
use pt_store::trading::Book;
use rust_decimal::Decimal;

const P: &str = "GET /v2/positions";
const A: &str = "GET /v2/account";
const C: &str = "GET /v2/clock";
const O: &str = "GET /v2/orders";

fn requests_since(fx: &LiveFixture, from: usize) -> Vec<String> {
    fx.mock
        .requests()
        .into_iter()
        .skip(from)
        .map(|r| format!("{} {}", r.method, r.path))
        .collect()
}

fn assert_nothing_written(fx: &LiveFixture, what: &str) {
    assert!(
        fx.store.ledger(Book::Paper).expect("ledger").is_empty(),
        "ledger not empty, {what}"
    );
    assert!(
        fx.store.active_halts().expect("halts").is_empty(),
        "halt active, {what}"
    );
    assert!(
        fx.store.alerts().expect("alerts").is_empty(),
        "alert stored, {what}"
    );
}

// R-662: for k in 1..=6, a rejected k-th request writes nothing; the second call recovers.
#[test]
fn first_reconcile_failing_on_request_k_writes_nothing_and_the_second_call_opens_the_ledger() {
    let all = [P, A, C, O, P, A];
    for k in 1..=6u32 {
        let fx = LiveFixture::new(Stage::Paper);
        assert!(fx.mock.requests().is_empty());
        fx.mock.reject_nth(k, 400);
        let r = reconcile(&fx.ctx());
        assert!(matches!(r, Err(LiveError::Alpaca(_))), "k = {k}: {r:?}");
        assert_eq!(requests_since(&fx, 0), &all[..k as usize], "k = {k}");
        assert_nothing_written(&fx, &format!("k = {k}"));

        let from = fx.mock.requests().len();
        let report = reconcile(&fx.ctx()).expect("second call");
        assert!(report.clean, "k = {k}");
        assert_eq!(report.halt_reason, None, "k = {k}");
        assert_eq!(requests_since(&fx, from), all, "second call, k = {k}");
        let ledger = fx.store.ledger(Book::Paper).expect("ledger");
        assert_eq!(ledger.len(), 1, "k = {k}: {ledger:?}");
        assert_eq!(ledger[0].kind, "open_balance");
        assert_eq!(ledger[0].date, d(2024, 2, 29));
        assert_eq!(ledger[0].cash_delta, Decimal::from(100000));
    }
}

// R-662: a body that is not JSON on /v2/orders is a parse error and writes nothing.
#[test]
fn orders_body_that_is_not_json_fails_with_a_parse_error_and_writes_no_opening_entry() {
    let fx = LiveFixture::new(Stage::Paper);
    assert!(fx.mock.requests().is_empty());
    fx.mock.reply_next("GET", "/v2/orders", 200, "{");
    let r = reconcile(&fx.ctx());
    assert!(
        matches!(r, Err(LiveError::Alpaca(AlpacaError::Parse(_)))),
        "{r:?}"
    );
    assert_eq!(requests_since(&fx, 0), [P, A, C, O]);
    assert!(fx.store.ledger(Book::Paper).expect("ledger").is_empty());
}
