//! R-563 (D-33): the daily cycle never sends a kill-switch order; `submit_planned`
//! abandons a `pt-flatten-` intent with an `order_abandoned` warning.

mod common;

use common::{d, sym, LiveFixture};
use pt_core::order_state::OrderState;
use pt_core::types::Side;
use pt_gate::gate::{AuthContext, Gate};
use pt_gate::owner::{FirstOrderApproval, OwnerFile, Stage};
use pt_live::submit::submit_planned;
use pt_store::trading::OrderRow;
use rust_decimal::Decimal;

const FLATTEN_ID: &str = "pt-flatten-20240301-SPY";
const TLT_ID: &str = "pt-tsmom-v1-20240229-TLT-1";

fn intent(id: &str, symbol: &str) -> OrderRow {
    OrderRow {
        client_order_id: id.to_string(),
        decision_id: None,
        symbol: sym(symbol),
        side: Side::Sell,
        qty: 10,
        leg: 1,
        state: OrderState::Intent,
        broker_order_id: None,
        filled_qty: 0,
        reference_price: Decimal::from(100),
        trade_date: d(2024, 3, 1),
    }
}

fn auth(is_first_order: bool) -> AuthContext {
    AuthContext {
        strategy_id: "tsmom-v1".to_string(),
        today: d(2024, 3, 1),
        halted: false,
        risk_reducing: false,
        is_first_order,
        first_order_already_sent: false,
    }
}

fn posts(fx: &LiveFixture) -> Vec<String> {
    fx.mock
        .requests()
        .into_iter()
        .filter(|r| r.method == "POST" && r.path.starts_with("/v2/orders"))
        .map(|r| r.body)
        .collect()
}

fn abandoned_alerts(fx: &LiveFixture) -> Vec<(String, String, String, bool)> {
    fx.store
        .alerts()
        .expect("alerts")
        .into_iter()
        .filter(|(_, code, _, _)| code == "order_abandoned")
        .collect()
}

// R-563
#[test]
fn a_flatten_intent_is_abandoned_and_the_strategy_order_after_it_is_sent() {
    let fx = LiveFixture::new(Stage::Paper);
    fx.store
        .insert_order(&intent(FLATTEN_ID, "SPY"))
        .expect("insert flatten");
    fx.store
        .insert_order(&intent(TLT_ID, "TLT"))
        .expect("insert TLT");

    let report = submit_planned(&fx.ctx(), &auth(false)).expect("submit carries on");

    assert_eq!(report.abandoned, 1);
    assert_eq!(report.submitted, 1);
    assert_eq!(report.adopted, 0);
    assert_eq!(report.rejected, 0);
    let flatten = fx.store.order(FLATTEN_ID).expect("read").expect("row");
    assert_eq!(flatten.state, OrderState::Abandoned);
    let tlt = fx.store.order(TLT_ID).expect("read").expect("row");
    assert_eq!(tlt.state, OrderState::Submitted);
    let bodies = posts(&fx);
    assert_eq!(bodies.len(), 1, "posts: {bodies:?}");
    assert!(bodies[0].contains(TLT_ID), "body: {}", bodies[0]);
}

// R-563
#[test]
fn abandoning_a_flatten_intent_records_one_order_abandoned_warning_naming_it() {
    let fx = LiveFixture::new(Stage::Paper);
    fx.store
        .insert_order(&intent(FLATTEN_ID, "SPY"))
        .expect("insert flatten");
    fx.store
        .insert_order(&intent(TLT_ID, "TLT"))
        .expect("insert TLT");

    submit_planned(&fx.ctx(), &auth(false)).expect("submit");

    let alerts = abandoned_alerts(&fx);
    assert_eq!(alerts.len(), 1, "alerts: {alerts:?}");
    assert_eq!(alerts[0].0, "warn");
    assert!(alerts[0].2.contains(FLATTEN_ID), "message: {}", alerts[0].2);
}

// R-563
#[test]
fn a_flatten_intent_is_abandoned_in_first_order_stage_and_nothing_is_posted() {
    let mut fx = LiveFixture::new(Stage::FirstOrder);
    fx.gate = Gate::new(OwnerFile {
        stage: Stage::FirstOrder,
        account_flat_confirmed_on: Some(d(2024, 2, 29)),
        first_order: Some(FirstOrderApproval {
            symbol: "SPY".to_string(),
            side: "sell".to_string(),
            qty: 10,
            max_qty: 10,
            valid_on: d(2024, 3, 1),
        }),
        ..OwnerFile::default()
    });
    fx.store
        .insert_order(&intent(FLATTEN_ID, "SPY"))
        .expect("insert flatten");

    let report = submit_planned(&fx.ctx(), &auth(true)).expect("submit");

    assert_eq!(report.abandoned, 1);
    assert_eq!(report.submitted, 0);
    let flatten = fx.store.order(FLATTEN_ID).expect("read").expect("row");
    assert_eq!(flatten.state, OrderState::Abandoned);
    assert!(posts(&fx).is_empty(), "posts: {:?}", posts(&fx));
}

// R-563 edge D: a second call finds the flatten row `Abandoned` and does nothing
// more with it: no alert, no count, no POST.
#[test]
fn a_second_submit_leaves_the_abandoned_flatten_row_alone() {
    let fx = LiveFixture::new(Stage::Paper);
    fx.store
        .insert_order(&intent(FLATTEN_ID, "SPY"))
        .expect("insert flatten");

    let first = submit_planned(&fx.ctx(), &auth(false)).expect("first submit");
    assert_eq!(first.abandoned, 1);

    let second = submit_planned(&fx.ctx(), &auth(false)).expect("second submit");

    assert_eq!(second.abandoned, 0);
    assert_eq!(second.submitted, 0);
    assert_eq!(second.adopted, 0);
    assert_eq!(second.rejected, 0);
    let flatten = fx.store.order(FLATTEN_ID).expect("read").expect("row");
    assert_eq!(flatten.state, OrderState::Abandoned);
    let alerts = abandoned_alerts(&fx);
    assert_eq!(alerts.len(), 1, "alerts: {alerts:?}");
    assert!(posts(&fx).is_empty(), "posts: {:?}", posts(&fx));
}

// R-563 edge P: the `order_abandoned` alert is written before the abandon, so a
// failure between the two leaves the row `Intent` with its alert already stored
// and the next call repeats both. With every order update aborted, the call
// fails, the row is still `Intent` and the alert is there.
#[test]
fn the_abandon_alert_is_stored_before_the_flatten_row_is_abandoned() {
    let fx = LiveFixture::new(Stage::Paper);
    fx.store
        .insert_order(&intent(FLATTEN_ID, "SPY"))
        .expect("insert flatten");
    fx.store
        .execute_raw(
            "CREATE TRIGGER block_order_updates BEFORE UPDATE ON orders \
             BEGIN SELECT RAISE(ABORT, 'order updates blocked'); END",
        )
        .expect("trigger");

    let result = submit_planned(&fx.ctx(), &auth(false));

    assert!(result.is_err(), "got {result:?}");
    let flatten = fx.store.order(FLATTEN_ID).expect("read").expect("row");
    assert_eq!(flatten.state, OrderState::Intent);
    let alerts = abandoned_alerts(&fx);
    assert_eq!(alerts.len(), 1, "alerts: {alerts:?}");
    assert!(alerts[0].2.contains(FLATTEN_ID), "message: {}", alerts[0].2);
    assert!(posts(&fx).is_empty(), "posts: {:?}", posts(&fx));
}
