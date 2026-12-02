//! R-561: `data_not_ready` (raw bar, adjusted close), `asset_missing` and `not_tradable` are
//! raised through `Alerter::try_alert`: with the hook one POST at `warn` and one stored alert;
//! without a webhook the same alert with `delivered == false`. The hook answers 404.

mod alert_common;
mod common;

use alert_common::{bar_rows, hook_posts, snapshot, stored, use_hook};
use common::{d, sym, LiveFixture};
use pt_alpaca::reference::clock;
use pt_core::types::Adjustment;
use pt_data::reference::sync_assets;
use pt_gate::owner::Stage;
use pt_live::rebalance::{rebalance, RebalanceOutcome};
use pt_live::reconcile::reconcile;
use pt_store::market::{AssetSnapshot, BarRow};

#[derive(Clone, Copy)]
enum Case {
    MissingRawBar,
    MissingAdjustedClose,
    AssetMissing,
    NotTradable,
}

impl Case {
    fn code(self) -> &'static str {
        match self {
            Case::MissingRawBar | Case::MissingAdjustedClose => "data_not_ready",
            Case::AssetMissing => "asset_missing",
            Case::NotTradable => "not_tradable",
        }
    }
}

/// The paper fixture of old 303 with the one defect of `case`; `hook` selects the webhook.
fn fixture(case: Case, hook: bool) -> LiveFixture {
    let mut fx = LiveFixture::new(Stage::Paper);
    if matches!(case, Case::NotTradable) {
        fx.mock.seed_asset("TLT", false, true, true);
    }
    assert!(reconcile(&fx.ctx()).expect("reconcile").clean);
    let signal = d(2024, 2, 29);
    let rows: Vec<BarRow> = bar_rows(41)
        .into_iter()
        .filter(|r| {
            let tlt_signal = r.bar.symbol == sym("TLT") && r.bar.date == signal;
            match case {
                Case::MissingRawBar => !tlt_signal,
                Case::MissingAdjustedClose => !(tlt_signal && r.adjustment == Adjustment::All),
                _ => true,
            }
        })
        .collect();
    fx.store.upsert_bars(&rows, fx.now()).expect("bars");
    if matches!(case, Case::AssetMissing) {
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
        .put_equity_snapshot(&snapshot(&fx, signal))
        .expect("snapshot");
    if hook {
        use_hook(&mut fx);
    }
    fx
}

fn run(fx: &LiveFixture) -> RebalanceOutcome {
    let wire = clock(&fx.http).expect("clock");
    rebalance(&fx.ctx(), &wire).expect("rebalance")
}

fn expect_outcome(case: Case, outcome: &RebalanceOutcome) {
    match case {
        Case::MissingRawBar | Case::MissingAdjustedClose => {
            assert_eq!(*outcome, RebalanceOutcome::DataNotReady)
        }
        _ => assert!(
            matches!(outcome, RebalanceOutcome::Recorded { .. }),
            "outcome: {outcome:?}"
        ),
    }
}

fn with_hook(case: Case) -> LiveFixture {
    let fx = fixture(case, true);
    expect_outcome(case, &run(&fx));
    let posts = hook_posts(&fx);
    assert_eq!(posts.len(), 1, "posts: {posts:?}");
    assert_eq!(posts[0]["level"], "warn");
    assert_eq!(posts[0]["code"], case.code());
    let rows = stored(&fx, case.code());
    assert_eq!(rows.len(), 1, "alerts: {rows:?}");
    assert_eq!(rows[0].0, "warn");
    assert!(!rows[0].3, "the hook answers 404, so delivered is false");
    fx
}

fn without_webhook(case: Case) -> LiveFixture {
    let fx = fixture(case, false);
    expect_outcome(case, &run(&fx));
    assert!(hook_posts(&fx).is_empty());
    let rows = stored(&fx, case.code());
    assert_eq!(rows.len(), 1, "alerts: {rows:?}");
    assert_eq!(rows[0].0, "warn");
    assert!(!rows[0].3);
    fx
}

// R-561
#[test]
fn a_missing_raw_bar_is_posted_and_stored_with_the_hook() {
    let fx = with_hook(Case::MissingRawBar);
    let rows = stored(&fx, "data_not_ready");
    assert_eq!(rows[0].2, "no bar for TLT on 2024-02-29");
}

// R-561
#[test]
fn a_missing_raw_bar_is_stored_undelivered_without_a_webhook() {
    without_webhook(Case::MissingRawBar);
}

// R-561, R-560
#[test]
fn a_missing_adjusted_close_is_posted_and_stored_with_the_hook() {
    let fx = with_hook(Case::MissingAdjustedClose);
    let rows = stored(&fx, "data_not_ready");
    assert_eq!(rows[0].2, "no adjusted close for TLT on 2024-02-29");
}

// R-561, R-560
#[test]
fn a_missing_adjusted_close_is_stored_undelivered_without_a_webhook() {
    let fx = without_webhook(Case::MissingAdjustedClose);
    let rows = stored(&fx, "data_not_ready");
    assert_eq!(rows[0].2, "no adjusted close for TLT on 2024-02-29");
}

// R-561
#[test]
fn asset_missing_is_posted_and_stored_with_the_hook() {
    with_hook(Case::AssetMissing);
}

// R-561
#[test]
fn asset_missing_is_stored_undelivered_without_a_webhook() {
    without_webhook(Case::AssetMissing);
}

// R-561, old 507 repeat rule
#[test]
fn a_second_call_records_no_second_asset_missing_post() {
    let fx = with_hook(Case::AssetMissing);
    let wire = clock(&fx.http).expect("clock");
    rebalance(&fx.ctx(), &wire).expect("second rebalance");
    assert_eq!(hook_posts(&fx).len(), 1);
    assert_eq!(stored(&fx, "asset_missing").len(), 1);
}

// R-561
#[test]
fn not_tradable_is_posted_and_stored_with_the_hook() {
    with_hook(Case::NotTradable);
}

// R-561
#[test]
fn not_tradable_is_stored_undelivered_without_a_webhook() {
    without_webhook(Case::NotTradable);
}
