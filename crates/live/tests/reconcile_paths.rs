//! R-661: each path of `reconcile` makes the requests and writes the rows pinned here.

mod common;

use common::{d, LiveFixture};
use pt_gate::owner::Stage;
use pt_live::reconcile::{reconcile, ReconcileReport};
use pt_store::trading::Book;
use rust_decimal::Decimal;

const P: &str = "GET /v2/positions";
const A: &str = "GET /v2/account";
const C: &str = "GET /v2/clock";
const O: &str = "GET /v2/orders";

const STALE_ACCOUNT: &str = r#"{"cash":"99999","equity":"99999","last_equity":"99999","buying_power":"199998","status":"ACTIVE","multiplier":"2","shorting_enabled":true,"trading_blocked":false,"account_blocked":false}"#;

/// The requests of one call: the entries the mock gained since `from`, as "METHOD path".
fn since(fx: &LiveFixture, from: usize) -> Vec<String> {
    fx.mock
        .requests()
        .into_iter()
        .skip(from)
        .map(|r| format!("{} {}", r.method, r.path))
        .collect()
}

/// Call `reconcile` once and return its report and the requests it made.
fn call(fx: &LiveFixture) -> (ReconcileReport, Vec<String>) {
    let from = fx.mock.requests().len();
    let report = reconcile(&fx.ctx()).expect("reconcile");
    (report, since(fx, from))
}

fn assert_opening(fx: &LiveFixture, cash: i64) {
    let ledger = fx.store.ledger(Book::Paper).expect("ledger");
    assert_eq!(ledger.len(), 1, "ledger {ledger:?}");
    assert_eq!(ledger[0].kind, "open_balance");
    assert_eq!(ledger[0].date, d(2024, 2, 29));
    assert_eq!(ledger[0].cash_delta, Decimal::from(cash));
}

fn assert_halt(report: &ReconcileReport, reason: &str) {
    assert!(!report.clean);
    assert_eq!(report.halt_reason.as_deref(), Some(reason));
}

fn first_clean() -> LiveFixture {
    let fx = LiveFixture::new(Stage::Paper);
    assert!(fx.mock.requests().is_empty());
    assert!(reconcile(&fx.ctx()).expect("first").clean);
    fx
}

// R-661 (a)
#[test]
fn first_call_with_nothing_seeded_makes_six_requests_and_opens_the_ledger() {
    let fx = LiveFixture::new(Stage::Paper);
    assert!(fx.mock.requests().is_empty());
    let (report, requests) = call(&fx);
    assert_eq!(requests, [P, A, C, O, P, A]);
    assert!(report.clean);
    assert_eq!(report.halt_reason, None);
    assert_opening(&fx, 100000);
    assert!(fx.store.active_halts().expect("halts").is_empty());
    assert!(fx.store.alerts().expect("alerts").is_empty());
}

// R-661 (b)
#[test]
fn first_call_with_a_position_stops_after_one_request_and_leaves_the_ledger_empty() {
    let fx = LiveFixture::new(Stage::Paper);
    fx.mock.seed_position("GLD", 3);
    let (report, requests) = call(&fx);
    assert_eq!(requests, [P]);
    assert_halt(&report, "account_not_flat");
    assert!(fx.store.ledger(Book::Paper).expect("ledger").is_empty());
}

// R-661 (c)
#[test]
fn first_call_with_a_foreign_order_opens_the_ledger_then_halts_after_four_requests() {
    let fx = LiveFixture::new(Stage::Paper);
    fx.mock.seed_foreign_order("manual-1", "SPY", "buy", 1);
    let (report, requests) = call(&fx);
    assert_eq!(requests, [P, A, C, O]);
    assert_halt(&report, "foreign_order");
    assert_opening(&fx, 100000);
    assert_eq!(fx.store.active_halts().expect("halts").len(), 1);
    let alerts = fx.store.alerts().expect("alerts");
    assert_eq!(alerts.len(), 1, "alerts {alerts:?}");
    assert_eq!(alerts[0].0, "critical");
    assert_eq!(alerts[0].1, "halt_set");
}

// R-661 (d)
#[test]
fn first_call_with_a_position_seen_only_second_halts_with_a_position_break() {
    let fx = LiveFixture::new(Stage::Paper);
    fx.mock.seed_position("GLD", 3);
    fx.mock.reply_next("GET", "/v2/positions", 200, "[]");
    let (report, requests) = call(&fx);
    assert_eq!(requests, [P, A, C, O, P]);
    assert_halt(&report, "reconciliation_position");
    let halts = fx.store.active_halts().expect("halts");
    assert_eq!(halts.len(), 1);
    assert_eq!(halts[0].detail, "GLD: broker 3, ledger 0");
    assert_opening(&fx, 100000);
}

// R-661 (e)
#[test]
fn first_call_with_a_stale_account_opens_at_the_stale_cash_then_halts_on_cash() {
    let fx = LiveFixture::new(Stage::Paper);
    fx.mock.reply_next("GET", "/v2/account", 200, STALE_ACCOUNT);
    let (report, requests) = call(&fx);
    assert_eq!(requests, [P, A, C, O, P, A]);
    assert_halt(&report, "reconciliation_cash");
    let halts = fx.store.active_halts().expect("halts");
    assert_eq!(halts.len(), 1);
    assert_eq!(halts[0].detail, "broker 100000, ledger 99999");
    assert_opening(&fx, 99999);
}

// R-661 (f)
#[test]
fn later_call_with_nothing_more_seeded_makes_orders_positions_account_requests() {
    let fx = first_clean();
    let (report, requests) = call(&fx);
    assert_eq!(requests, [O, P, A]);
    assert!(report.clean);
    assert_eq!(report.halt_reason, None);
    assert_opening(&fx, 100000);
}

// R-661 (g)
#[test]
fn later_call_with_cash_two_cents_off_halts_after_three_requests() {
    let fx = first_clean();
    fx.mock.seed_account("100000.02");
    let (report, requests) = call(&fx);
    assert_eq!(requests, [O, P, A]);
    assert_halt(&report, "reconciliation_cash");
    assert_opening(&fx, 100000);
}

// R-661 (h)
#[test]
fn later_call_with_a_new_position_halts_after_two_requests() {
    let fx = first_clean();
    fx.mock.seed_position("GLD", 3);
    let (report, requests) = call(&fx);
    assert_eq!(requests, [O, P]);
    assert_halt(&report, "reconciliation_position");
    assert_opening(&fx, 100000);
}

// R-661 (i)
#[test]
fn later_call_with_a_foreign_order_halts_after_one_request() {
    let fx = first_clean();
    fx.mock.seed_foreign_order("manual-1", "SPY", "buy", 1);
    let (report, requests) = call(&fx);
    assert_eq!(requests, [O]);
    assert_halt(&report, "foreign_order");
    assert_opening(&fx, 100000);
}
