//! R-561, R-562: the `settle` warnings `incomplete_fill` and `order_abandoned` are raised
//! through `Alerter::try_alert`, so they are posted, stored and a failed store write stops
//! the state change they announce.

mod alert_common;
mod common;

use alert_common::{hook_posts, stored, use_hook};
use chrono::{DateTime, NaiveDate};
use common::{d, sym, LiveFixture};
use pt_core::order_state::OrderState;
use pt_core::types::Side;
use pt_gate::gate::AuthContext;
use pt_gate::owner::Stage;
use pt_live::settle::settle;
use pt_live::submit::submit_planned;
use pt_store::trading::{Book, DecisionRow, LedgerEntry, Mode, OrderRow};
use rust_decimal::Decimal;
use std::path::Path;

const SPY_ID: &str = "pt-tsmom-v1-20240229-SPY-1";
const LEG2_ID: &str = "pt-tsmom-v1-20240229-SPY-2";
const BLOCK: &str = "CREATE TRIGGER block_alerts BEFORE INSERT ON alerts \
                     BEGIN SELECT RAISE(ABORT, 'blocked'); END";

fn order(id: &str, decision_id: Option<i64>, side: Side, qty: u64, leg: u8) -> OrderRow {
    OrderRow {
        client_order_id: id.to_string(),
        decision_id,
        symbol: sym("SPY"),
        side,
        qty,
        leg,
        state: OrderState::Intent,
        broker_order_id: None,
        filled_qty: 0,
        reference_price: Decimal::from(100),
        trade_date: d(2024, 3, 1),
    }
}

fn auth() -> AuthContext {
    AuthContext {
        strategy_id: "tsmom-v1".to_string(),
        today: d(2024, 3, 1),
        halted: false,
        risk_reducing: false,
        is_first_order: false,
        first_order_already_sent: false,
    }
}

/// A submitted order to buy 10 SPY.
fn buy_fixture() -> LiveFixture {
    let fx = LiveFixture::new(Stage::Paper);
    fx.store
        .insert_order(&order(SPY_ID, None, Side::Buy, 10, 1))
        .expect("insert");
    submit_planned(&fx.ctx(), &auth()).expect("submit");
    fx
}

/// The setup of old 293: sell 10 SPY (leg 1) and sell 5 SPY (leg 2), one decision, +10 SPY held.
fn legs_fixture() -> LiveFixture {
    let fx = LiveFixture::new(Stage::Paper);
    fx.mock.seed_position("SPY", 10);
    fx.store
        .append_ledger(&LedgerEntry {
            book: Book::Paper,
            date: NaiveDate::from_ymd_opt(2024, 2, 29).expect("date"),
            kind: "fill".to_string(),
            symbol: Some(sym("SPY")),
            qty: 10,
            price: Some(Decimal::from(100)),
            cash_delta: Decimal::from(-1000),
            ref_id: None,
        })
        .expect("ledger");
    let id = fx
        .store
        .insert_decision(&DecisionRow {
            id: 0,
            strategy_id: "tsmom-v1".to_string(),
            signal_date: d(2024, 2, 29),
            trade_date: Some(d(2024, 3, 1)),
            mode: Mode::Paper,
            status: "planned".to_string(),
            inputs_json: "{}".to_string(),
            outputs_json: "{}".to_string(),
            created_at: DateTime::from_timestamp(1_709_200_000, 0).expect("time"),
        })
        .expect("decision");
    fx.store
        .insert_order(&order(SPY_ID, Some(id), Side::Sell, 10, 1))
        .expect("leg 1");
    fx.store
        .insert_order(&order(LEG2_ID, Some(id), Side::Sell, 5, 2))
        .expect("leg 2");
    submit_planned(&fx.ctx(), &auth()).expect("submit");
    fx
}

// R-561, D-98
#[test]
fn settle_source_has_no_direct_record_alert_call() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let text = std::fs::read_to_string(root.join("crates/live/src/settle.rs")).expect("source");
    let hits = text.matches(".record_alert(").count();
    assert_eq!(hits, 0, "`.record_alert(` found {hits} times in settle.rs");
}

// R-561
#[test]
fn incomplete_fill_is_posted_once_at_warn_and_stored_once_with_the_hook() {
    let mut fx = buy_fixture();
    use_hook(&mut fx);
    fx.mock.fill(SPY_ID, 4, "141");
    fx.mock.expire(SPY_ID);
    settle(&fx.ctx()).expect("settle");
    let posts = hook_posts(&fx);
    assert_eq!(posts.len(), 1, "posts: {posts:?}");
    assert_eq!(posts[0]["level"], "warn");
    assert_eq!(posts[0]["code"], "incomplete_fill");
    let rows = stored(&fx, "incomplete_fill");
    assert_eq!(rows.len(), 1, "alerts: {rows:?}");
    assert_eq!(rows[0].0, "warn");
    assert!(!rows[0].3, "the hook answers 404, so delivered is false");
}

// R-561
#[test]
fn incomplete_fill_is_stored_undelivered_without_a_webhook() {
    let fx = buy_fixture();
    fx.mock.fill(SPY_ID, 4, "141");
    fx.mock.expire(SPY_ID);
    settle(&fx.ctx()).expect("settle");
    assert!(hook_posts(&fx).is_empty());
    let rows = stored(&fx, "incomplete_fill");
    assert_eq!(rows.len(), 1, "alerts: {rows:?}");
    assert_eq!(rows[0].0, "warn");
    assert!(!rows[0].3);
}

// R-561 (repeat rule of old 480)
#[test]
fn a_second_settle_posts_no_second_incomplete_fill() {
    let mut fx = buy_fixture();
    use_hook(&mut fx);
    fx.mock.fill(SPY_ID, 4, "141");
    fx.mock.expire(SPY_ID);
    settle(&fx.ctx()).expect("first settle");
    settle(&fx.ctx()).expect("second settle");
    assert_eq!(hook_posts(&fx).len(), 1);
    assert_eq!(stored(&fx, "incomplete_fill").len(), 1);
}

// R-562
#[test]
fn a_blocked_alert_store_fails_settle_and_leaves_the_order_submitted() {
    let fx = buy_fixture();
    fx.mock.fill(SPY_ID, 4, "141");
    fx.mock.expire(SPY_ID);
    let before = fx.store.order(SPY_ID).expect("read").expect("row");
    assert_eq!(before.state, OrderState::Submitted);
    fx.store.execute_raw(BLOCK).expect("trigger");
    let err = settle(&fx.ctx()).expect_err("settle fails");
    assert!(err.to_string().contains("blocked"), "error: {err}");
    let after = fx.store.order(SPY_ID).expect("read").expect("row");
    assert_eq!(after.state, OrderState::Submitted);
    assert_eq!(after.filled_qty, before.filled_qty);
    assert!(stored(&fx, "incomplete_fill").is_empty());
}

// R-561
#[test]
fn order_abandoned_is_posted_once_at_warn_and_stored_once_with_the_hook() {
    let mut fx = legs_fixture();
    use_hook(&mut fx);
    fx.mock.expire(SPY_ID);
    settle(&fx.ctx()).expect("settle");
    let leg2 = fx.store.order(LEG2_ID).expect("read").expect("leg 2");
    assert_eq!(leg2.state, OrderState::Abandoned);
    let posts = hook_posts(&fx);
    assert_eq!(posts.len(), 1, "posts: {posts:?}");
    assert_eq!(posts[0]["level"], "warn");
    assert_eq!(posts[0]["code"], "order_abandoned");
    let rows = stored(&fx, "order_abandoned");
    assert_eq!(rows.len(), 1, "alerts: {rows:?}");
    assert_eq!(rows[0].0, "warn");
    assert!(!rows[0].3, "the hook answers 404, so delivered is false");
}

// R-561
#[test]
fn order_abandoned_is_stored_undelivered_without_a_webhook() {
    let fx = legs_fixture();
    fx.mock.expire(SPY_ID);
    settle(&fx.ctx()).expect("settle");
    assert!(hook_posts(&fx).is_empty());
    let rows = stored(&fx, "order_abandoned");
    assert_eq!(rows.len(), 1, "alerts: {rows:?}");
    assert_eq!(rows[0].0, "warn");
    assert!(!rows[0].3);
}

// R-562
#[test]
fn a_blocked_alert_store_fails_settle_and_leaves_leg_two_an_intent() {
    let fx = legs_fixture();
    fx.mock.expire(SPY_ID);
    fx.store.execute_raw(BLOCK).expect("trigger");
    let err = settle(&fx.ctx()).expect_err("settle fails");
    assert!(err.to_string().contains("blocked"), "error: {err}");
    let leg2 = fx.store.order(LEG2_ID).expect("read").expect("leg 2");
    assert_eq!(leg2.state, OrderState::Intent);
    assert!(stored(&fx, "order_abandoned").is_empty());
}
