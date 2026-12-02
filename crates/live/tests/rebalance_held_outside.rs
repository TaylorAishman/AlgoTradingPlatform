//! R-650: a held symbol outside the decision universe (TLT, not tradable at its asset snapshot)
//! fails `rebalance` with the portfolio error `no price for TLT`; nothing is written and nothing
//! is posted, also on a second call. Pins behaviour as built (G-03).

mod common;

use chrono::Utc;
use common::{d, sessions_2024, sym, LiveFixture};
use pt_alpaca::reference::clock;
use pt_core::money::Price;
use pt_core::order_state::OrderState;
use pt_core::types::{Adjustment, Bar};
use pt_data::reference::sync_assets;
use pt_engine::error::EngineError;
use pt_gate::owner::Stage;
use pt_live::error::LiveError;
use pt_live::rebalance::rebalance;
use pt_live::reconcile::reconcile;
use pt_store::market::BarRow;
use pt_store::trading::{Book, EquitySnapshot, LedgerEntry, Mode};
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
    fx.mock.seed_asset("TLT", false, true, true);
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

fn assert_nothing_written(fx: &LiveFixture) {
    for mode in [Mode::Paper, Mode::DryRun] {
        assert!(fx
            .store
            .decision_for("tsmom-v1", d(2024, 2, 29), mode)
            .expect("decision_for")
            .is_none());
    }
    let orders = fx
        .store
        .orders_in_states(&[
            OrderState::Intent,
            OrderState::Submitted,
            OrderState::DryRun,
        ])
        .expect("orders");
    assert!(orders.is_empty(), "orders: {orders:?}");
    let alerts: Vec<_> = fx
        .store
        .alerts()
        .expect("alerts")
        .into_iter()
        .filter(|a| a.1 == "data_not_ready")
        .collect();
    assert!(alerts.is_empty(), "alerts: {alerts:?}");
    let posts = fx
        .mock
        .requests()
        .iter()
        .filter(|r| r.method == "POST")
        .count();
    assert_eq!(posts, 0);
}

fn assert_no_price_for_tlt(fx: &LiveFixture) {
    let wire = clock(&fx.http).expect("clock");
    let err = rebalance(&fx.ctx(), &wire).expect_err("held TLT outside the universe must fail");
    assert!(
        matches!(err, LiveError::Engine(EngineError::Portfolio(_))),
        "unexpected error: {err:?}"
    );
    assert!(
        err.to_string().contains("no price for TLT"),
        "unexpected text: {err}"
    );
}

// R-650
#[test]
fn a_held_symbol_outside_the_decision_universe_fails_rebalance_and_writes_nothing() {
    let fx = ready_paper_fixture();
    assert_no_price_for_tlt(&fx);
    assert_nothing_written(&fx);
}

// R-650
#[test]
fn a_second_rebalance_returns_the_same_error_and_writes_nothing() {
    let fx = ready_paper_fixture();
    assert_no_price_for_tlt(&fx);
    assert_no_price_for_tlt(&fx);
    assert_nothing_written(&fx);
}
