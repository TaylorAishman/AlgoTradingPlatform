//! R-569: a malformed or hostile broker response fails the run without an order
//! or a ledger entry (S1-R76; card paper-validation).

mod common;

use common::{d, sym, LiveFixture};
use pt_core::order_state::OrderState;
use pt_core::types::Side;
use pt_gate::gate::AuthContext;
use pt_gate::owner::Stage;
use pt_live::cycle::{run_cycle, RunStatus};
use pt_live::submit::submit_planned;
use pt_store::trading::{Book, OrderRow};
use rust_decimal::Decimal;

const SPY_ID: &str = "pt-tsmom-v1-20240229-SPY-1";

const ALL_STATES: [OrderState; 9] = [
    OrderState::Intent,
    OrderState::DryRun,
    OrderState::Submitted,
    OrderState::PartiallyFilled,
    OrderState::Filled,
    OrderState::Canceled,
    OrderState::Expired,
    OrderState::Rejected,
    OrderState::Abandoned,
];

/// Counts that a hostile reply must leave as they were.
#[derive(Debug, PartialEq)]
struct Counts {
    fills: usize,
    ledger: usize,
    orders: usize,
}

fn counts(fx: &LiveFixture) -> Counts {
    Counts {
        fills: fx.store.fills().expect("fills").len(),
        ledger: fx.store.ledger(Book::Paper).expect("ledger").len(),
        orders: fx
            .store
            .orders_in_states(&ALL_STATES)
            .expect("orders")
            .len(),
    }
}

/// Run once with `body` as the 200 answer of the next `method path` request and
/// check the run failed cleanly.
fn assert_hostile(fx: &LiveFixture, method: &str, path: &str, body: &str) {
    let before = counts(fx);
    let posts_before = fx
        .mock
        .requests()
        .iter()
        .filter(|r| r.method == "POST")
        .count();
    fx.mock.reply_next(method, path, 200, body);

    let outcome = run_cycle(&fx.ctx()).expect("run returns an outcome");

    let requests = fx.mock.requests();
    let hit = requests
        .iter()
        .position(|r| r.method == method && r.path.starts_with(path))
        .unwrap_or_else(|| panic!("no {method} {path} request was made"));
    assert!(
        requests[hit + 1..].iter().all(|r| r.method != "POST"),
        "a POST followed the reply on {path} {body}"
    );
    assert_eq!(
        requests.iter().filter(|r| r.method == "POST").count(),
        posts_before,
        "no POST for {path} {body}"
    );
    assert_eq!(outcome.status, RunStatus::Failed, "{path} {body}");
    let alerts = fx.store.alerts().expect("alerts");
    assert_eq!(alerts.len(), 1, "{path} {body}: {alerts:?}");
    assert_eq!(alerts[0].0, "critical", "{path} {body}: {alerts:?}");
    assert_eq!(counts(fx), before, "{path} {body}");
}

fn fresh(method: &str, path: &str, body: &str) {
    let fx = LiveFixture::new(Stage::Paper);
    assert_hostile(&fx, method, path, body);
}

#[test]
fn clock_that_is_not_json_fails_the_run() {
    // R-569
    fresh("GET", "/v2/clock", "{");
}

#[test]
fn calendar_that_is_not_json_fails_the_run() {
    // R-569
    fresh("GET", "/v2/calendar", "{");
}

#[test]
fn bars_that_are_not_json_fail_the_run() {
    // R-569
    fresh("GET", "/v2/stocks/bars", "{");
}

#[test]
fn asset_that_is_not_json_fails_the_run() {
    // R-569
    fresh("GET", "/v2/assets/", "{");
}

#[test]
fn positions_that_are_not_json_fail_the_run() {
    // R-569
    fresh("GET", "/v2/positions", "{");
}

#[test]
fn orders_that_are_not_json_fail_the_run() {
    // R-569
    fresh("GET", "/v2/orders", "{");
}

#[test]
fn account_that_is_not_json_fails_the_run() {
    // R-569
    fresh("GET", "/v2/account", "{");
}

fn account(cash: &str) -> String {
    format!(
        r#"{{"cash":"{cash}","equity":"100000","last_equity":"100000","buying_power":"200000","status":"ACTIVE","multiplier":"2","shorting_enabled":true,"trading_blocked":false,"account_blocked":false}}"#
    )
}

#[test]
fn account_cash_nan_fails_the_run() {
    // R-569
    fresh("GET", "/v2/account", &account("NaN"));
}

#[test]
fn account_cash_1e400_fails_the_run() {
    // R-569
    fresh("GET", "/v2/account", &account("1e400"));
}

#[test]
fn account_cash_empty_fails_the_run() {
    // R-569
    fresh("GET", "/v2/account", &account(""));
}

fn positions(qty: &str) -> String {
    format!(r#"[{{"symbol":"SPY","qty":"{qty}","side":"long"}}]"#)
}

#[test]
fn position_qty_1_5_fails_the_run() {
    // R-569
    fresh("GET", "/v2/positions", &positions("1.5"));
}

#[test]
fn position_qty_above_i64_fails_the_run() {
    // R-569
    fresh("GET", "/v2/positions", &positions("9223372036854775808"));
}

fn bars(close: &str, volume: &str) -> String {
    format!(
        r#"{{"bars":{{"SPY":[{{"t":"2024-02-29T05:00:00Z","o":100,"h":100,"l":100,"c":{close},"v":{volume},"n":1,"vw":100}}]}},"next_page_token":null}}"#
    )
}

#[test]
fn bar_close_of_minus_one_fails_the_run() {
    // R-569
    fresh("GET", "/v2/stocks/bars", &bars("-1", "1000"));
}

#[test]
fn bar_volume_of_1e30_fails_the_run() {
    // R-569
    fresh("GET", "/v2/stocks/bars", &bars("100", "1e30"));
}

/// A paper fixture with one `Submitted` order for 10 SPY.
fn submitted_fixture() -> LiveFixture {
    let fx = LiveFixture::new(Stage::Paper);
    fx.store
        .insert_order(&OrderRow {
            client_order_id: SPY_ID.to_string(),
            decision_id: None,
            symbol: sym("SPY"),
            side: Side::Buy,
            qty: 10,
            leg: 1,
            state: OrderState::Intent,
            broker_order_id: None,
            filled_qty: 0,
            reference_price: Decimal::from(100),
            trade_date: d(2024, 3, 1),
        })
        .expect("insert");
    let auth = AuthContext {
        strategy_id: "tsmom-v1".to_string(),
        today: d(2024, 3, 1),
        halted: false,
        risk_reducing: false,
        is_first_order: false,
        first_order_already_sent: false,
    };
    submit_planned(&fx.ctx(), &auth).expect("submit");
    fx
}

fn fill_activity(fx: &LiveFixture, qty: &str, price: &str) -> String {
    let rows = fx.store.orders_in_states(&ALL_STATES).expect("orders");
    let broker_id = rows[0].broker_order_id.clone().expect("broker id");
    format!(
        r#"[{{"id":"00000000-0000-4000-9000-000000000001","order_id":"{broker_id}","symbol":"SPY","side":"buy","qty":"{qty}","price":"{price}","transaction_time":"2024-03-01T14:00:00Z","type":"fill","activity_type":"FILL"}}]"#
    )
}

#[test]
fn fill_price_nan_fails_the_run_and_records_no_fill() {
    // R-569
    let fx = submitted_fixture();
    let body = fill_activity(&fx, "10", "NaN");
    assert_hostile(&fx, "GET", "/v2/account/activities/FILL", &body);
}

#[test]
fn fill_qty_minus_one_fails_the_run_and_records_no_fill() {
    // R-569
    let fx = submitted_fixture();
    let body = fill_activity(&fx, "-1", "100");
    assert_hostile(&fx, "GET", "/v2/account/activities/FILL", &body);
}
