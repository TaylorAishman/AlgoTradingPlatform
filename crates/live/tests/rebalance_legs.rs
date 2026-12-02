//! R-557, R-558: `rebalance` stores each planned order with its leg. A position that changes
//! sign is planned as a close (leg 1) and an open (leg 2); the ids end in `-1` and `-2`.

mod common;

use chrono::Utc;
use common::{d, sessions_2024, sym, LiveFixture};
use pt_alpaca::reference::clock;
use pt_core::money::Price;
use pt_core::order_state::OrderState;
use pt_core::types::{Adjustment, Bar, Side};
use pt_data::reference::sync_assets;
use pt_gate::owner::Stage;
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

fn dry_run_fixture() -> LiveFixture {
    let fx = LiveFixture::new(Stage::DryRun);
    seed_bars(&fx);
    sync_assets(&fx.store, &fx.http, &fx.cfg, fx.now()).expect("assets");
    long_tlt_fill(&fx);
    fx
}

fn all_orders(fx: &LiveFixture) -> Vec<OrderRow> {
    let mut rows = fx
        .store
        .orders_in_states(&[
            OrderState::Intent,
            OrderState::Submitted,
            OrderState::DryRun,
        ])
        .expect("orders");
    rows.sort_by(|a, b| a.client_order_id.cmp(&b.client_order_id));
    rows
}

/// The absolute TLT target in the stored decision's `outputs_json`.
fn tlt_target_abs(fx: &LiveFixture, mode: Mode) -> u64 {
    let decisions = fx.store.decisions(mode).expect("decisions");
    assert_eq!(decisions.len(), 1);
    let v: serde_json::Value = serde_json::from_str(&decisions[0].outputs_json).expect("json");
    v["target"]["TLT"]
        .as_i64()
        .expect("TLT target")
        .unsigned_abs()
}

// R-557
#[test]
fn a_sign_changing_position_is_stored_as_leg_one_and_leg_two_rows() {
    let fx = ready_paper_fixture();
    let wire = clock(&fx.http).expect("clock");
    let outcome = rebalance(&fx.ctx(), &wire).expect("rebalance");
    let RebalanceOutcome::Recorded { decision_id, .. } = outcome else {
        panic!("expected Recorded, got {outcome:?}");
    };
    let rows = all_orders(&fx);
    let ids: Vec<_> = rows.iter().map(|o| o.client_order_id.as_str()).collect();
    assert_eq!(
        ids,
        vec![
            "pt-tsmom-v1-20240229-SPY-1",
            "pt-tsmom-v1-20240229-TLT-1",
            "pt-tsmom-v1-20240229-TLT-2"
        ]
    );
    let target = tlt_target_abs(&fx, Mode::Paper);
    assert!(target > 0);
    let (spy, tlt1, tlt2) = (&rows[0], &rows[1], &rows[2]);
    assert_eq!((spy.symbol.clone(), spy.leg), (sym("SPY"), 1));
    assert_eq!(
        (tlt1.symbol.clone(), tlt1.side, tlt1.qty, tlt1.leg),
        (sym("TLT"), Side::Sell, 5, 1)
    );
    assert_eq!(
        (tlt2.symbol.clone(), tlt2.side, tlt2.qty, tlt2.leg),
        (sym("TLT"), Side::Sell, target, 2)
    );
    for row in &rows {
        assert_eq!(row.state, OrderState::Intent);
        assert_eq!(row.decision_id, Some(decision_id));
    }
}

// R-557
#[test]
fn a_second_rebalance_with_legs_is_not_due_and_adds_no_row() {
    let fx = ready_paper_fixture();
    let wire = clock(&fx.http).expect("clock");
    rebalance(&fx.ctx(), &wire).expect("first");
    let before = all_orders(&fx);
    assert_eq!(before.len(), 3);
    let again = rebalance(&fx.ctx(), &wire).expect("second");
    assert_eq!(again, RebalanceOutcome::NotDue);
    assert_eq!(all_orders(&fx), before);
}

// R-558
#[test]
fn a_dry_run_sign_change_is_stored_as_dry_prefixed_leg_one_and_leg_two_rows() {
    let fx = dry_run_fixture();
    let wire = clock(&fx.http).expect("clock");
    let outcome = rebalance(&fx.ctx(), &wire).expect("rebalance");
    assert!(
        matches!(outcome, RebalanceOutcome::Recorded { .. }),
        "expected Recorded, got {outcome:?}"
    );
    let rows = all_orders(&fx);
    let got: Vec<_> = rows
        .iter()
        .map(|o| (o.client_order_id.as_str(), o.leg, o.state))
        .collect();
    assert_eq!(
        got,
        vec![
            ("dry-pt-tsmom-v1-20240229-SPY-1", 1, OrderState::DryRun),
            ("dry-pt-tsmom-v1-20240229-TLT-1", 1, OrderState::DryRun),
            ("dry-pt-tsmom-v1-20240229-TLT-2", 2, OrderState::DryRun),
        ]
    );
}
