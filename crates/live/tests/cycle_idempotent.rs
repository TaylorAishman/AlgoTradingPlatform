//! R-566: a second run with nothing new changes nothing (S1-R46).

mod common;

use chrono::{DateTime, Utc};
use common::LiveFixture;
use pt_alpaca::orders_read::orders_since;
use pt_core::order_state::OrderState;
use pt_gate::owner::Stage;
use pt_live::cycle::{run_cycle, RunStatus};
use pt_store::trading::{Book, Mode};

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

fn post_count(fx: &LiveFixture) -> usize {
    fx.mock
        .requests()
        .into_iter()
        .filter(|r| r.method == "POST")
        .count()
}

/// decisions, orders, fills, ledger entries, alerts.
fn counts(fx: &LiveFixture) -> [usize; 5] {
    [
        fx.store.decisions(Mode::Paper).expect("decisions").len(),
        fx.store
            .orders_in_states(&ALL_STATES)
            .expect("orders")
            .len(),
        fx.store.fills().expect("fills").len(),
        fx.store.ledger(Book::Paper).expect("ledger").len(),
        fx.store.alerts().expect("alerts").len(),
    ]
}

// R-566
#[test]
fn a_second_run_with_nothing_new_posts_nothing_and_changes_no_count() {
    let fx = LiveFixture::new(Stage::Paper);

    let first = run_cycle(&fx.ctx()).expect("first run");
    assert_eq!(first.status, RunStatus::Ok);
    assert_eq!(post_count(&fx), 2);
    let held = orders_since(&fx.http, DateTime::<Utc>::UNIX_EPOCH).expect("orders at the mock");
    assert_eq!(held.len(), 2, "the mock holds two orders");
    let after_first = counts(&fx);
    assert_eq!(after_first[0], 1);
    assert_eq!(after_first[1], 2);

    let second = run_cycle(&fx.ctx()).expect("second run");

    assert_eq!(second.status, RunStatus::Ok);
    assert_eq!(post_count(&fx), 2, "second run posted");
    assert_eq!(counts(&fx), after_first);
}
