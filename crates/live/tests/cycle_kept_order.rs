//! R-568: an order the broker kept while answering with an error is adopted, not
//! sent again (S1-R46, S1-R76; card alpaca-paper).

mod common;

use chrono::{DateTime, Utc};
use common::LiveFixture;
use pt_alpaca::orders_read::orders_since;
use pt_core::order_state::OrderState;
use pt_gate::owner::Stage;
use pt_live::cycle::{run_cycle, RunStatus};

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

// R-568
#[test]
fn an_order_kept_by_the_broker_behind_a_500_is_adopted_by_the_next_run() {
    let fx = LiveFixture::new(Stage::Paper);
    fx.mock.reject_but_keep_next_order(500);

    let first = run_cycle(&fx.ctx()).expect("first run");
    assert_eq!(first.status, RunStatus::Failed);

    let held = orders_since(&fx.http, DateTime::<Utc>::UNIX_EPOCH).expect("orders at the mock");
    assert_eq!(held.len(), 1, "the mock kept exactly the first order");
    let kept = held[0].clone();
    let rows = fx.store.orders_in_states(&ALL_STATES).expect("orders");
    let row = rows
        .iter()
        .find(|o| o.client_order_id == kept.client_order_id)
        .expect("row of the kept order");
    assert_eq!(row.state, OrderState::Intent);

    let second = run_cycle(&fx.ctx()).expect("second run");
    assert_eq!(second.status, RunStatus::Ok);

    let rows = fx.store.orders_in_states(&ALL_STATES).expect("orders");
    let row = rows
        .iter()
        .find(|o| o.client_order_id == kept.client_order_id)
        .expect("row of the kept order");
    assert_eq!(row.state, OrderState::Submitted);
    assert_eq!(row.broker_order_id.as_deref(), Some(kept.id.as_str()));

    let after = orders_since(&fx.http, DateTime::<Utc>::UNIX_EPOCH).expect("orders at the mock");
    let same = after
        .iter()
        .filter(|o| o.client_order_id == kept.client_order_id)
        .count();
    assert_eq!(same, 1, "the client order id is held once");
}
