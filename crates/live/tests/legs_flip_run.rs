//! R-556: a position that changes sign is traded as close, then open, through a whole run:
//! `rebalance` stores both legs, `submit_planned` posts leg 1 only, and `settle` of the filled
//! closing leg releases leg 2. Card S1-R46 (client order ids make submission idempotent).

mod common;

use chrono::Utc;
use common::{d, sessions_2024, sym, LiveFixture};
use pt_alpaca::reference::clock;
use pt_core::money::Price;
use pt_core::order_state::OrderState;
use pt_core::types::{Adjustment, Bar};
use pt_data::reference::sync_assets;
use pt_gate::gate::AuthContext;
use pt_gate::owner::Stage;
use pt_live::rebalance::{rebalance, RebalanceOutcome};
use pt_live::reconcile::reconcile;
use pt_live::settle::settle;
use pt_live::submit::submit_planned;
use pt_store::market::BarRow;
use pt_store::trading::{Book, EquitySnapshot, LedgerEntry};
use rust_decimal::Decimal;

const TLT1: &str = "pt-tsmom-v1-20240229-TLT-1";
const TLT2: &str = "pt-tsmom-v1-20240229-TLT-2";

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

fn posted_ids(fx: &LiveFixture) -> Vec<String> {
    fx.mock
        .requests()
        .into_iter()
        .filter(|r| r.method == "POST" && r.path == "/v2/orders")
        .map(|r| {
            let body: serde_json::Value = serde_json::from_str(&r.body).expect("json body");
            body["client_order_id"]
                .as_str()
                .expect("client order id")
                .to_string()
        })
        .collect()
}

/// The R-557 setup, rebalanced, with the mock holding +5 TLT as the ledger does.
fn recorded_fixture() -> LiveFixture {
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
    fx.mock.seed_position("TLT", 5);
    let wire = clock(&fx.http).expect("clock");
    let outcome = rebalance(&fx.ctx(), &wire).expect("rebalance");
    assert!(
        matches!(outcome, RebalanceOutcome::Recorded { .. }),
        "expected Recorded, got {outcome:?}"
    );
    fx
}

// R-556, S1-R46
#[test]
fn a_sign_change_posts_the_close_then_the_open_once_each() {
    let fx = recorded_fixture();

    submit_planned(&fx.ctx(), &auth()).expect("first submit");

    let first = posted_ids(&fx);
    assert!(first.contains(&TLT1.to_string()));
    assert!(!first.contains(&TLT2.to_string()));
    let leg2 = fx.store.order(TLT2).expect("read").expect("leg 2 row");
    assert_eq!(leg2.state, OrderState::Intent);

    fx.mock.fill(TLT1, 5, "90");
    let report = settle(&fx.ctx()).expect("settle");
    assert_eq!(report.legs_released, 1);

    submit_planned(&fx.ctx(), &auth()).expect("second submit");

    let all = posted_ids(&fx);
    assert_eq!(all.iter().filter(|i| *i == TLT1).count(), 1);
    assert_eq!(all.iter().filter(|i| *i == TLT2).count(), 1);
    let mut unique = all.clone();
    unique.sort();
    unique.dedup();
    assert_eq!(unique.len(), all.len());
    let leg2 = fx.store.order(TLT2).expect("read").expect("leg 2 row");
    assert_eq!(leg2.state, OrderState::Submitted);
}
