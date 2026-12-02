//! R-564: a flatten order stored while the paper ledger is empty is off-ledger
//! from the moment its row exists (one transaction, R-596).

mod common;

use common::LiveFixture;
use pt_core::order_state::OrderState;
use pt_gate::gate::Gate;
use pt_gate::owner::{OwnerFile, Stage};
use pt_live::error::LiveError;
use pt_live::killswitch::flatten;
use pt_store::error::StoreError;
use pt_store::trading::Book;

const SPY_ID: &str = "pt-flatten-20240301-SPY";
const TLT_ID: &str = "pt-flatten-20240301-TLT";

const EVERY_STATE: [OrderState; 9] = [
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

/// The client order ids of every stored `pt-flatten-` row, in any state.
fn flatten_row_ids(fx: &LiveFixture) -> Vec<String> {
    let mut ids: Vec<String> = fx
        .store
        .orders_in_states(&EVERY_STATE)
        .expect("orders")
        .into_iter()
        .map(|row| row.client_order_id)
        .filter(|id| id.starts_with("pt-flatten-"))
        .collect();
    ids.sort();
    ids
}

/// The number of order POSTs the mock broker received.
fn order_posts(fx: &LiveFixture) -> usize {
    fx.mock
        .requests()
        .iter()
        .filter(|r| r.method == "POST" && r.path == "/v2/orders")
        .count()
}

// R-564 edge "Every stage" (G-53): in each stage `flatten` runs in, with an
// empty paper ledger, every flatten row it stores is off-ledger. Each stage
// stores a row per closed position; none stores no row by design.
#[test]
fn flatten_rows_are_off_ledger_in_every_stage() {
    for stage in [
        Stage::Backtest,
        Stage::Ingest,
        Stage::DryRun,
        Stage::FirstOrder,
        Stage::Paper,
    ] {
        let mut fx = LiveFixture::new(stage);
        fx.gate = Gate::new(OwnerFile {
            stage,
            strategy_allowlist: Vec::new(),
            account_flat_confirmed_on: None,
            ..OwnerFile::default()
        });
        fx.mock.seed_position("SPY", 10);
        fx.mock.seed_position("TLT", -5);
        assert!(
            fx.store.ledger(Book::Paper).expect("ledger").is_empty(),
            "stage {stage:?}"
        );

        flatten(&fx.ctx()).unwrap_or_else(|e| panic!("flatten in stage {stage:?} failed: {e:?}"));

        assert_eq!(
            flatten_row_ids(&fx),
            vec![SPY_ID.to_string(), TLT_ID.to_string()],
            "flatten rows in stage {stage:?}"
        );
        for id in [SPY_ID, TLT_ID] {
            assert!(
                fx.store.is_off_ledger(id).expect("flag"),
                "{id} should be off-ledger in stage {stage:?}"
            );
        }
    }
}

// R-564 edge "Flat account: no row": with no open position, `flatten` stores
// no flatten row and sends no order.
#[test]
fn flatten_of_a_flat_account_stores_no_row_and_sends_no_order() {
    let fx = LiveFixture::new(Stage::Paper);

    let report = flatten(&fx.ctx()).expect("flatten");

    assert_eq!(report.accepted, 0);
    assert_eq!(report.rejected, 0);
    assert!(
        flatten_row_ids(&fx).is_empty(),
        "{:?}",
        flatten_row_ids(&fx)
    );
    assert_eq!(order_posts(&fx), 0);
}

// R-564: with every write of the off-ledger flag aborted, the row must not
// exist at all, so no on-ledger flatten row is ever visible.
#[test]
fn a_flatten_order_whose_off_ledger_flag_cannot_be_written_leaves_no_row() {
    let fx = LiveFixture::new(Stage::Paper);
    fx.mock.seed_position("SPY", 10);
    fx.store
        .execute_raw(
            "CREATE TRIGGER block_off_ledger BEFORE UPDATE OF off_ledger ON orders \
             BEGIN SELECT RAISE(ABORT, 'off_ledger blocked'); END",
        )
        .expect("trigger");

    let result = flatten(&fx.ctx());

    assert!(
        matches!(result, Err(LiveError::Store(StoreError::Sql(_)))),
        "got {result:?}"
    );
    assert_eq!(fx.store.order(SPY_ID).expect("read"), None);
}

// R-564: scan, killswitch.rs never sets the off-ledger flag after the row is
// stored; `mark_off_ledger` appears in none of its code lines.
#[test]
fn killswitch_code_never_calls_mark_off_ledger() {
    let source = include_str!("../src/killswitch.rs");
    let hits: Vec<&str> = source
        .lines()
        .filter(|line| !line.trim_start().starts_with("//"))
        .filter(|line| line.contains("mark_off_ledger"))
        .collect();
    assert!(
        hits.is_empty(),
        "mark_off_ledger in killswitch.rs: {hits:?}"
    );
}
