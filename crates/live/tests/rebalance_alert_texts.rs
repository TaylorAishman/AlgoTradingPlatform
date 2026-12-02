//! R-655: the stored message of each `rebalance` warning is the pinned text; with the hook
//! the `message` of the one POST body is the same text.

mod alert_common;
mod common;

use alert_common::{bar_rows, hook_posts, snapshot, stored, use_hook};
use chrono::DateTime;
use common::{d, sym, LiveFixture};
use pt_alpaca::reference::{clock, WireClock};
use pt_data::reference::sync_assets;
use pt_gate::owner::Stage;
use pt_live::rebalance::{rebalance, RebalanceOutcome};
use pt_live::reconcile::reconcile;
use pt_store::market::AssetSnapshot;
use pt_store::trading::{DecisionRow, Mode};

const LATE: &str = "rebalance for signal date 2024-02-29 is 4 sessions late on 2024-03-07; skipped";
const MISSING: &str = "TLT has no stored asset snapshot; left out of the universe";
const UNTRADABLE: &str = "TLT is not tradable; left out of the universe";

fn pre_open(date: &str) -> WireClock {
    let at = |t: &str| DateTime::parse_from_rfc3339(&format!("{date}T{t}-05:00")).expect("time");
    WireClock {
        timestamp: at("08:00:00"),
        is_open: false,
        next_open: at("09:30:00"),
        next_close: at("16:00:00"),
    }
}

/// The late setup of old 305.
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

/// The setup of old 303; `missing` stores no snapshot for TLT, else TLT is not tradable.
fn asset_fixture(missing: bool) -> LiveFixture {
    let fx = LiveFixture::new(Stage::Paper);
    if !missing {
        fx.mock.seed_asset("TLT", false, true, true);
    }
    assert!(reconcile(&fx.ctx()).expect("reconcile").clean);
    fx.store.upsert_bars(&bar_rows(41), fx.now()).expect("bars");
    if missing {
        fx.store
            .put_asset_snapshot(
                &AssetSnapshot {
                    symbol: sym("SPY"),
                    tradable: true,
                    shortable: true,
                    easy_to_borrow: true,
                },
                fx.now(),
            )
            .expect("spy snapshot");
    } else {
        sync_assets(&fx.store, &fx.http, &fx.cfg, fx.now()).expect("assets");
    }
    fx.store
        .put_equity_snapshot(&snapshot(&fx, d(2024, 2, 29)))
        .expect("snapshot");
    fx
}

fn run_asset(fx: &LiveFixture) {
    let wire = clock(&fx.http).expect("clock");
    let outcome = rebalance(&fx.ctx(), &wire).expect("rebalance");
    assert!(
        matches!(outcome, RebalanceOutcome::Recorded { .. }),
        "outcome: {outcome:?}"
    );
}

fn check(fx: &LiveFixture, code: &str, text: &str, hook: bool) {
    let rows = stored(fx, code);
    assert_eq!(rows.len(), 1, "alerts: {rows:?}");
    assert_eq!(rows[0].2, text);
    let posts = hook_posts(fx);
    if hook {
        assert_eq!(posts.len(), 1, "posts: {posts:?}");
        assert_eq!(posts[0]["message"], text);
    } else {
        assert!(posts.is_empty());
    }
}

fn late(hook: bool) {
    let mut fx = late_fixture();
    if hook {
        use_hook(&mut fx);
    }
    let outcome = rebalance(&fx.ctx(), &pre_open("2024-03-07")).expect("rebalance");
    assert_eq!(outcome, RebalanceOutcome::SkippedLate);
    check(&fx, "late_rebalance_skipped", LATE, hook);
}

fn asset(missing: bool, hook: bool) {
    let mut fx = asset_fixture(missing);
    if hook {
        use_hook(&mut fx);
    }
    run_asset(&fx);
    let (code, text) = if missing {
        ("asset_missing", MISSING)
    } else {
        ("not_tradable", UNTRADABLE)
    };
    check(&fx, code, text, hook);
}

// R-655
#[test]
fn late_rebalance_skipped_text_is_pinned_with_the_hook() {
    late(true);
}

// R-655
#[test]
fn late_rebalance_skipped_text_is_pinned_without_a_webhook() {
    late(false);
}

// R-655
#[test]
fn asset_missing_text_is_pinned_with_the_hook() {
    asset(true, true);
}

// R-655
#[test]
fn asset_missing_text_is_pinned_without_a_webhook() {
    asset(true, false);
}

// R-655
#[test]
fn not_tradable_text_is_pinned_with_the_hook() {
    asset(false, true);
}

// R-655
#[test]
fn not_tradable_text_is_pinned_without_a_webhook() {
    asset(false, false);
}
