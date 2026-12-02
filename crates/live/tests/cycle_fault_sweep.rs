//! R-567: a run that fails at any request is completed by the next run without a
//! duplicate order (S1-R76, S1-R46; S2-C20, S2-R18; card paper-validation).

mod common;

use chrono::{DateTime, Utc};
use common::LiveFixture;
use pt_alpaca::orders_read::{orders_since, WireOrder};
use pt_core::order_state::OrderState;
use pt_gate::owner::Stage;
use pt_live::cycle::{run_cycle, RunStatus};
use pt_store::trading::{Book, LedgerEntry};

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

/// (client order id, state, quantity) of every order row, sorted by id.
fn rows(fx: &LiveFixture) -> Vec<(String, String, u64)> {
    let mut v: Vec<_> = fx
        .store
        .orders_in_states(&ALL_STATES)
        .expect("orders")
        .into_iter()
        .map(|o| (o.client_order_id, format!("{:?}", o.state), o.qty))
        .collect();
    v.sort();
    v
}

fn ledger(fx: &LiveFixture) -> Vec<LedgerEntry> {
    fx.store.ledger(Book::Paper).expect("ledger")
}

fn mock_orders(fx: &LiveFixture) -> Vec<WireOrder> {
    orders_since(&fx.http, DateTime::<Utc>::UNIX_EPOCH).expect("orders at the mock")
}

fn mock_ids(fx: &LiveFixture) -> Vec<String> {
    let mut v: Vec<String> = mock_orders(fx)
        .into_iter()
        .map(|o| o.client_order_id)
        .collect();
    v.sort();
    v
}

fn assert_each_once(ids: &[String]) {
    let mut dedup = ids.to_vec();
    dedup.dedup();
    assert_eq!(dedup, ids, "a client order id is held twice");
    assert_eq!(ids.len(), 2, "two orders in total");
}

// R-567
#[test]
fn a_run_failed_at_any_request_is_completed_by_the_next_run_without_a_duplicate() {
    let clean = LiveFixture::new(Stage::Paper);
    let first = run_cycle(&clean.ctx()).expect("clean run");
    assert_eq!(first.status, RunStatus::Ok);
    let n = clean.mock.requests().len() as u32;
    assert!(n >= 1);
    let clean_rows = rows(&clean);
    let clean_ledger = ledger(&clean);
    assert_eq!(clean_rows.len(), 2);
    let clean_ids = mock_ids(&clean);

    // k past the last request: the run is a clean run.
    let fx = LiveFixture::new(Stage::Paper);
    fx.mock.reject_nth(n + 1, 400);
    let past = run_cycle(&fx.ctx()).expect("run with k past the last request");
    assert_eq!(past.status, RunStatus::Ok, "k = n + 1");
    assert_eq!(
        fx.mock.requests().len() as u32,
        n,
        "k = n + 1 was not reached"
    );
    // Disarm the reject so the probe of the mock below is answered.
    fx.mock.reject_nth(0, 400);
    assert_eq!(rows(&fx), clean_rows, "order rows, k = n + 1");
    assert_eq!(mock_ids(&fx), clean_ids, "orders at the mock, k = n + 1");
    assert_eq!(ledger(&fx), clean_ledger, "paper ledger, k = n + 1");

    for k in 1..=n {
        let fx = LiveFixture::new(Stage::Paper);
        fx.mock.reject_nth(k, 400);
        let _ = run_cycle(&fx.ctx());
        let held = mock_ids(&fx);

        let second = run_cycle(&fx.ctx()).expect("second run");
        assert_eq!(second.status, RunStatus::Ok, "k = {k}");
        assert_eq!(rows(&fx), clean_rows, "order rows, k = {k}");
        let ids = mock_ids(&fx);
        assert_each_once(&ids);
        assert_eq!(ledger(&fx), clean_ledger, "paper ledger, k = {k}");

        if held.is_empty() {
            continue;
        }
        // The first run left an order at the mock: fill 4 shares between the runs.
        let fx = LiveFixture::new(Stage::Paper);
        fx.mock.reject_nth(k, 400);
        let _ = run_cycle(&fx.ctx());
        let target = mock_orders(&fx).remove(0);
        fx.mock.fill(&target.client_order_id, 4, "100");
        let second = run_cycle(&fx.ctx()).expect("second run after fill");
        assert_eq!(second.status, RunStatus::Ok, "k = {k} with fill");
        let fills: Vec<_> = ledger(&fx)
            .into_iter()
            .filter(|e| e.kind == "fill")
            .collect();
        assert_eq!(fills.len(), 1, "one fill entry, k = {k}");
        let signed = match target.side.as_str() {
            "buy" => 4,
            "sell" => -4,
            other => panic!("side {other}, k = {k}"),
        };
        assert_eq!(fills[0].qty, signed, "fill of 4 shares, k = {k}");
        assert_eq!(
            fills[0].symbol.as_ref().map(|s| s.as_str()),
            Some(target.symbol.as_str()),
            "fill symbol, k = {k}"
        );
        assert_each_once(&mock_ids(&fx));
    }
}
