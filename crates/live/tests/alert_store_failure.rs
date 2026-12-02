//! R-654: a warning of `rebalance` or `settle` that cannot be stored fails the call with
//! the store's error, `LiveError::Store`, whose text holds the trigger's message.

mod alert_common;
mod common;

use alert_common::{bar_rows, snapshot};
use chrono::DateTime;
use common::{d, sym, LiveFixture};
use pt_alpaca::reference::WireClock;
use pt_core::order_state::OrderState;
use pt_core::types::Side;
use pt_data::reference::sync_assets;
use pt_gate::gate::AuthContext;
use pt_gate::owner::Stage;
use pt_live::error::LiveError;
use pt_live::rebalance::rebalance;
use pt_live::reconcile::reconcile;
use pt_live::settle::settle;
use pt_live::submit::submit_planned;
use pt_store::trading::{DecisionRow, Mode, OrderRow};
use rust_decimal::Decimal;

const SPY_ID: &str = "pt-tsmom-v1-20240229-SPY-1";
const BLOCK: &str = "CREATE TRIGGER block_alerts BEFORE INSERT ON alerts \
                     BEGIN SELECT RAISE(ABORT, 'blocked'); END";

fn pre_open(date: &str) -> WireClock {
    let at = |t: &str| DateTime::parse_from_rfc3339(&format!("{date}T{t}-05:00")).expect("time");
    WireClock {
        timestamp: at("08:00:00"),
        is_open: false,
        next_open: at("09:30:00"),
        next_close: at("16:00:00"),
    }
}

/// The late setup of old 305: four sessions late with a limit of two, an earlier decision.
fn late_fixture() -> LiveFixture {
    let mut fx = LiveFixture::new(Stage::Paper);
    assert!(reconcile(&fx.ctx()).expect("reconcile").clean);
    fx.store.upsert_bars(&bar_rows(45), fx.now()).expect("bars");
    sync_assets(&fx.store, &fx.http, &fx.cfg, fx.now()).expect("assets");
    for (m, day) in [(2, 29), (3, 1), (3, 4), (3, 5), (3, 6)] {
        fx.store
            .put_equity_snapshot(&snapshot(&fx, d(2024, m, day)))
            .expect("snapshot");
    }
    fx.store
        .insert_decision(&DecisionRow {
            id: 0,
            strategy_id: "tsmom-v1".to_string(),
            signal_date: d(2024, 1, 31),
            trade_date: Some(d(2024, 2, 1)),
            mode: Mode::Paper,
            status: "planned".to_string(),
            inputs_json: "{}".to_string(),
            outputs_json: "{\"orders\":[]}".to_string(),
            created_at: fx.now(),
        })
        .expect("earlier decision");
    fx.cfg.risk.max_rebalance_delay_sessions = 2;
    fx
}

/// A submitted order to buy 10 SPY.
fn buy_fixture() -> LiveFixture {
    let fx = LiveFixture::new(Stage::Paper);
    fx.store
        .insert_order(&OrderRow {
            client_order_id: SPY_ID.to_string(),
            decision_id: None,
            symbol: sym("SPY"),
            side: Side::Buy,
            qty: 10,
            leg: 1,
            state: OrderState::Intent,
            broker_order_id: None,
            filled_qty: 0,
            reference_price: Decimal::from(100),
            trade_date: d(2024, 3, 1),
        })
        .expect("insert");
    let auth = AuthContext {
        strategy_id: "tsmom-v1".to_string(),
        today: d(2024, 3, 1),
        halted: false,
        risk_reducing: false,
        is_first_order: false,
        first_order_already_sent: false,
    };
    submit_planned(&fx.ctx(), &auth).expect("submit");
    fx
}

// R-654
#[test]
fn a_late_rebalance_whose_warning_is_blocked_returns_the_store_error() {
    let fx = late_fixture();
    fx.store.execute_raw(BLOCK).expect("trigger");
    let err = rebalance(&fx.ctx(), &pre_open("2024-03-07")).expect_err("rebalance fails");
    assert!(matches!(err, LiveError::Store(_)), "error: {err:?}");
    assert!(err.to_string().contains("blocked"), "error: {err}");
}

// R-654
#[test]
fn a_settle_whose_incomplete_fill_warning_is_blocked_returns_the_store_error() {
    let fx = buy_fixture();
    fx.mock.fill(SPY_ID, 4, "141");
    fx.mock.expire(SPY_ID);
    fx.store.execute_raw(BLOCK).expect("trigger");
    let err = settle(&fx.ctx()).expect_err("settle fails");
    assert!(matches!(err, LiveError::Store(_)), "error: {err:?}");
    assert!(err.to_string().contains("blocked"), "error: {err}");
}
