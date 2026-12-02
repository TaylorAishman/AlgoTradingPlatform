//! R-561, R-562: `late_rebalance_skipped` is raised through `Alerter::try_alert`, so it is
//! posted, stored and a failed store write stops the rebalance.

mod alert_common;
mod common;

use alert_common::{bar_rows, hook_posts, snapshot, stored, use_hook};
use chrono::DateTime;
use common::{d, LiveFixture};
use pt_alpaca::reference::WireClock;
use pt_data::reference::sync_assets;
use pt_gate::owner::Stage;
use pt_live::rebalance::{rebalance, RebalanceOutcome};
use pt_live::reconcile::reconcile;
use pt_store::trading::{DecisionRow, Mode};
use std::path::Path;

const CODE: &str = "late_rebalance_skipped";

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

// R-561, D-98
#[test]
fn rebalance_source_has_no_direct_record_alert_call() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let text = std::fs::read_to_string(root.join("crates/live/src/rebalance.rs")).expect("source");
    let hits = text.matches(".record_alert(").count();
    assert_eq!(
        hits, 0,
        "`.record_alert(` found {hits} times in rebalance.rs"
    );
}

// R-561
#[test]
fn late_rebalance_skipped_is_posted_once_at_warn_and_stored_once_with_the_hook() {
    let mut fx = late_fixture();
    use_hook(&mut fx);
    let outcome = rebalance(&fx.ctx(), &pre_open("2024-03-07")).expect("rebalance");
    assert_eq!(outcome, RebalanceOutcome::SkippedLate);
    let posts = hook_posts(&fx);
    assert_eq!(posts.len(), 1, "posts: {posts:?}");
    assert_eq!(posts[0]["level"], "warn");
    assert_eq!(posts[0]["code"], CODE);
    let rows = stored(&fx, CODE);
    assert_eq!(rows.len(), 1, "alerts: {rows:?}");
    assert_eq!(rows[0].0, "warn");
    assert!(!rows[0].3, "the hook answers 404, so delivered is false");
}

// R-561
#[test]
fn late_rebalance_skipped_is_stored_undelivered_without_a_webhook() {
    let fx = late_fixture();
    let outcome = rebalance(&fx.ctx(), &pre_open("2024-03-07")).expect("rebalance");
    assert_eq!(outcome, RebalanceOutcome::SkippedLate);
    assert!(hook_posts(&fx).is_empty());
    let rows = stored(&fx, CODE);
    assert_eq!(rows.len(), 1, "alerts: {rows:?}");
    assert_eq!(rows[0].0, "warn");
    assert!(!rows[0].3);
}

// R-562
#[test]
fn a_blocked_alert_store_fails_the_late_rebalance_and_writes_no_decision() {
    let fx = late_fixture();
    fx.store
        .execute_raw(
            "CREATE TRIGGER block_alerts BEFORE INSERT ON alerts \
             BEGIN SELECT RAISE(ABORT, 'blocked'); END",
        )
        .expect("trigger");
    let err = rebalance(&fx.ctx(), &pre_open("2024-03-07")).expect_err("rebalance fails");
    assert!(err.to_string().contains("blocked"), "error: {err}");
    let row = fx
        .store
        .decision_for("tsmom-v1", d(2024, 2, 29), Mode::Paper)
        .expect("lookup");
    assert_eq!(row, None);
    assert!(stored(&fx, CODE).is_empty());
}
