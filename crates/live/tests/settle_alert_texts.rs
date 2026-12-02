//! R-656: the stored message of each `settle` warning is the pinned text; with the hook
//! the `message` of the one POST body is the same text.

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

const SPY_ID: &str = "pt-tsmom-v1-20240229-SPY-1";
const LEG2_ID: &str = "pt-tsmom-v1-20240229-SPY-2";
const INCOMPLETE: &str = "SPY order pt-tsmom-v1-20240229-SPY-1 ended Expired with 4 of 10 filled";
const ABANDONED: &str = "SPY order pt-tsmom-v1-20240229-SPY-2 abandoned: leg 1 pt-tsmom-v1-20240229-SPY-1 ended Expired with 0 of 10 filled";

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

// R-656
#[test]
fn incomplete_fill_message_is_pinned_in_store_and_post_with_the_hook() {
    let mut fx = buy_fixture();
    use_hook(&mut fx);
    fx.mock.fill(SPY_ID, 4, "141");
    fx.mock.expire(SPY_ID);
    settle(&fx.ctx()).expect("settle");
    let rows = stored(&fx, "incomplete_fill");
    assert_eq!(rows.len(), 1, "alerts: {rows:?}");
    assert_eq!(rows[0].2, INCOMPLETE);
    let posts = hook_posts(&fx);
    assert_eq!(posts.len(), 1, "posts: {posts:?}");
    assert_eq!(posts[0]["message"], INCOMPLETE);
}

// R-656
#[test]
fn incomplete_fill_message_is_pinned_in_store_without_a_webhook() {
    let fx = buy_fixture();
    fx.mock.fill(SPY_ID, 4, "141");
    fx.mock.expire(SPY_ID);
    settle(&fx.ctx()).expect("settle");
    let rows = stored(&fx, "incomplete_fill");
    assert_eq!(rows.len(), 1, "alerts: {rows:?}");
    assert_eq!(rows[0].2, INCOMPLETE);
}

// R-656
#[test]
fn order_abandoned_message_is_pinned_in_store_and_post_with_the_hook() {
    let mut fx = legs_fixture();
    use_hook(&mut fx);
    fx.mock.expire(SPY_ID);
    settle(&fx.ctx()).expect("settle");
    let rows = stored(&fx, "order_abandoned");
    assert_eq!(rows.len(), 1, "alerts: {rows:?}");
    assert_eq!(rows[0].2, ABANDONED);
    let posts = hook_posts(&fx);
    assert_eq!(posts.len(), 1, "posts: {posts:?}");
    assert_eq!(posts[0]["message"], ABANDONED);
}

// R-656
#[test]
fn order_abandoned_message_is_pinned_in_store_without_a_webhook() {
    let fx = legs_fixture();
    fx.mock.expire(SPY_ID);
    settle(&fx.ctx()).expect("settle");
    let rows = stored(&fx, "order_abandoned");
    assert_eq!(rows.len(), 1, "alerts: {rows:?}");
    assert_eq!(rows[0].2, ABANDONED);
}
