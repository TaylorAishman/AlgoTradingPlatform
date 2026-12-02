//! R-559: completing the orders of a stored decision reproduces their legs, and a stored order
//! without a `leg` is invalid.

mod common;

use chrono::Utc;
use common::{d, sessions_2024, sym, LiveFixture};
use pt_alpaca::reference::clock;
use pt_core::money::Price;
use pt_core::order_state::OrderState;
use pt_core::types::{Adjustment, Bar};
use pt_data::reference::sync_assets;
use pt_gate::owner::Stage;
use pt_live::error::LiveError;
use pt_live::rebalance::{rebalance, RebalanceOutcome};
use pt_live::reconcile::reconcile;
use pt_store::market::BarRow;
use pt_store::trading::{Book, EquitySnapshot, LedgerEntry, Mode, OrderRow};
use rust_decimal::Decimal;

fn price(x: f64) -> Price {
    Price::from_f64_shortest(x).expect("price")
}

/// The fixture's closes for the first 41 sessions (through 2024-02-29).
fn seed_bars(fx: &LiveFixture) {
    let sessions = sessions_2024();
    let mut rows = Vec::new();
    let mut prev: [Option<f64>; 3] = [None; 3];
    for (i, date) in sessions.iter().take(41).enumerate() {
        let i = i as i64;
        let closes = [
            (100 + i + (i % 2)) as f64,
            (1000 - 5 * i + 2 * (i % 3)) as f64 / 10.0,
            (10000 + i) as f64 / 100.0,
        ];
        for (k, name) in ["SPY", "TLT", "BIL"].iter().enumerate() {
            let close = closes[k];
            let open = prev[k].unwrap_or(close);
            prev[k] = Some(close);
            for adjustment in [Adjustment::Raw, Adjustment::All] {
                rows.push(BarRow {
                    bar: Bar {
                        symbol: sym(name),
                        date: *date,
                        open: price(open),
                        high: price(open.max(close)),
                        low: price(open.min(close)),
                        close: price(close),
                        volume: 1_000_000,
                    },
                    adjustment,
                    feed: "sip".to_string(),
                });
            }
        }
    }
    fx.store.upsert_bars(&rows, Utc::now()).expect("bars");
}

fn long_tlt_fill(fx: &LiveFixture) {
    fx.store
        .append_ledger(&LedgerEntry {
            book: Book::Paper,
            date: d(2024, 2, 28),
            kind: "fill".to_string(),
            symbol: Some(sym("TLT")),
            qty: 5,
            price: None,
            cash_delta: Decimal::ZERO,
            ref_id: None,
        })
        .expect("ledger TLT");
}

fn ready_paper_fixture() -> LiveFixture {
    let fx = LiveFixture::new(Stage::Paper);
    assert!(reconcile(&fx.ctx()).expect("reconcile").clean);
    seed_bars(&fx);
    sync_assets(&fx.store, &fx.http, &fx.cfg, fx.now()).expect("assets");
    fx.store
        .put_equity_snapshot(&EquitySnapshot {
            book: Book::Paper,
            date: d(2024, 2, 29),
            cash: Decimal::from(100000),
            positions_value: Decimal::ZERO,
            equity: Decimal::from(100000),
            recorded_at: fx.now(),
        })
        .expect("snapshot");
    long_tlt_fill(&fx);
    fx
}

fn all_orders(fx: &LiveFixture) -> Vec<OrderRow> {
    let mut rows = fx
        .store
        .orders_in_states(&[OrderState::Intent, OrderState::Submitted])
        .expect("orders");
    rows.sort_by(|a, b| a.client_order_id.cmp(&b.client_order_id));
    rows
}

/// The decision a complete run records, and the orders it writes, from a source fixture.
fn source() -> (pt_store::trading::DecisionRow, Vec<OrderRow>) {
    let fx = ready_paper_fixture();
    let wire = clock(&fx.http).expect("clock");
    rebalance(&fx.ctx(), &wire).expect("source rebalance");
    let decision = fx
        .store
        .decision_for("tsmom-v1", d(2024, 2, 29), Mode::Paper)
        .expect("lookup")
        .expect("decision");
    (decision, all_orders(&fx))
}

// R-559
#[test]
fn completing_a_stored_decision_writes_the_missing_leg_two_row_with_leg_two() {
    let (decision, complete) = source();
    assert_eq!(complete.len(), 3);
    let fx = ready_paper_fixture();
    let decision_id = fx.store.insert_decision(&decision).expect("decision");
    let expected: Vec<OrderRow> = complete
        .into_iter()
        .map(|mut o| {
            o.decision_id = Some(decision_id);
            o
        })
        .collect();
    for o in expected.iter().filter(|o| o.leg == 1) {
        fx.store.insert_order(o).expect("kept");
    }
    let wire = clock(&fx.http).expect("clock");
    let outcome = rebalance(&fx.ctx(), &wire).expect("rebalance");
    assert_eq!(outcome, RebalanceOutcome::NotDue);

    let tlt2 = fx
        .store
        .order("pt-tsmom-v1-20240229-TLT-2")
        .expect("lookup")
        .expect("TLT-2 written");
    assert_eq!(tlt2.leg, 2);
    assert_eq!(all_orders(&fx), expected);
}

// R-559
#[test]
fn a_stored_order_without_a_leg_is_invalid_and_writes_no_order() {
    let (mut decision, _) = source();
    let mut v: serde_json::Value = serde_json::from_str(&decision.outputs_json).expect("json");
    for o in v["orders"].as_array_mut().expect("orders") {
        o.as_object_mut().expect("order").remove("leg");
    }
    decision.outputs_json = v.to_string();
    let fx = ready_paper_fixture();
    fx.store.insert_decision(&decision).expect("decision");
    let wire = clock(&fx.http).expect("clock");
    let result = rebalance(&fx.ctx(), &wire);
    assert!(
        matches!(result, Err(LiveError::Invalid(_))),
        "expected Invalid, got {result:?}"
    );
    assert!(all_orders(&fx).is_empty());
}

// R-559 edge: leg 0 or 3
#[test]
fn a_stored_order_with_leg_zero_or_three_is_invalid_and_writes_no_order() {
    for bad in [0, 3] {
        let (mut decision, _) = source();
        let mut v: serde_json::Value = serde_json::from_str(&decision.outputs_json).expect("json");
        v["orders"][0]["leg"] = serde_json::json!(bad);
        decision.outputs_json = v.to_string();
        let fx = ready_paper_fixture();
        fx.store.insert_decision(&decision).expect("decision");
        let wire = clock(&fx.http).expect("clock");
        let result = rebalance(&fx.ctx(), &wire);
        assert!(
            matches!(result, Err(LiveError::Invalid(_))),
            "leg {bad}: expected Invalid, got {result:?}"
        );
        assert!(all_orders(&fx).is_empty(), "leg {bad}");
    }
}

// R-559 edge: a stored decision with no orders
#[test]
fn completing_a_stored_decision_with_no_orders_writes_no_order() {
    let (mut decision, _) = source();
    let mut v: serde_json::Value = serde_json::from_str(&decision.outputs_json).expect("json");
    v["orders"] = serde_json::json!([]);
    decision.outputs_json = v.to_string();
    let fx = ready_paper_fixture();
    fx.store.insert_decision(&decision).expect("decision");
    let wire = clock(&fx.http).expect("clock");
    let outcome = rebalance(&fx.ctx(), &wire).expect("rebalance");
    assert_eq!(outcome, RebalanceOutcome::NotDue);
    assert!(all_orders(&fx).is_empty());
}
