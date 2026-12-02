//! R-565: a cleared equity halt is set again while the breach persists.

mod common;

use common::LiveFixture;
use pt_gate::owner::Stage;
use pt_live::snapshot::check_halts;
use pt_risk::halts::HaltReason;
use pt_store::trading::{Book, EquitySnapshot};
use rust_decimal::Decimal;
use std::str::FromStr;

fn dec(s: &str) -> Decimal {
    Decimal::from_str(s).expect("decimal")
}

fn snapshot(fx: &LiveFixture, date: &str, equity: &str) {
    fx.store
        .put_equity_snapshot(&EquitySnapshot {
            book: Book::Paper,
            date: date.parse().expect("date"),
            cash: dec(equity),
            positions_value: Decimal::ZERO,
            equity: dec(equity),
            recorded_at: fx.now(),
        })
        .expect("snapshot");
}

fn halt_set_alerts(fx: &LiveFixture) -> usize {
    fx.store
        .alerts()
        .expect("alerts")
        .into_iter()
        .filter(|a| a.1 == "halt_set")
        .count()
}

// R-565, D-58
#[test]
fn a_cleared_daily_loss_halt_is_set_again_while_the_breach_persists() {
    for stage in [Stage::Paper, Stage::FirstOrder] {
        cleared_halt_is_set_again(stage);
    }
}

fn cleared_halt_is_set_again(stage: Stage) {
    let fx = LiveFixture::new(stage);
    snapshot(&fx, "2024-02-29", "100000");
    snapshot(&fx, "2024-03-01", "96900");

    assert_eq!(
        check_halts(&fx.ctx()).expect("first"),
        Some(HaltReason::DailyLoss),
        "{stage:?}"
    );
    let first = fx.store.active_halts().expect("halts");
    assert_eq!(first.len(), 1);
    fx.store
        .clear_halt(first[0].id, "operator", fx.now())
        .expect("clear");
    assert!(fx.store.active_halts().expect("halts").is_empty());

    assert_eq!(
        check_halts(&fx.ctx()).expect("second"),
        Some(HaltReason::DailyLoss),
        "{stage:?}"
    );

    let active = fx.store.active_halts().expect("halts");
    assert_eq!(active.len(), 1, "{stage:?}");
    assert_eq!(active[0].reason, "daily_loss", "{stage:?}");
    assert_eq!(halt_set_alerts(&fx), 2, "{stage:?}");
}

// R-565, D-58
#[test]
fn a_further_flat_snapshot_ends_the_breach() {
    let fx = LiveFixture::new(Stage::Paper);
    snapshot(&fx, "2024-02-29", "100000");
    snapshot(&fx, "2024-03-01", "96900");
    check_halts(&fx.ctx()).expect("first");
    let id = fx.store.active_halts().expect("halts")[0].id;
    fx.store
        .clear_halt(id, "operator", fx.now())
        .expect("clear");
    check_halts(&fx.ctx()).expect("second");

    snapshot(&fx, "2024-03-04", "96900");

    assert_eq!(check_halts(&fx.ctx()).expect("third"), None);
}
