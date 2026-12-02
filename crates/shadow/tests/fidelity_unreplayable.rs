//! P23 (R-605; S1-R73): a decision that cannot be replayed counts as a replay mismatch.

mod replay_fixture;

use pt_core::types::Adjustment;
use pt_shadow::fidelity::fidelity;
use pt_store::db::Store;
use pt_store::trading::DecisionRow;
use replay_fixture::{bar_rows, d, sessions, t1, Fixture};
use rust_decimal::Decimal;

/// A copy of the fixture store in which BIL, the risk-free symbol, has no bars.
fn store_without_risk_free() -> Store {
    let store = Store::open_in_memory().unwrap();
    store.put_sessions(&sessions()).unwrap();
    for symbol in ["SPY", "TLT"] {
        for adj in [Adjustment::Raw, Adjustment::All] {
            store
                .upsert_bars(&bar_rows(symbol, adj, d(2100, 1, 1), Decimal::ONE), t1())
                .unwrap();
        }
    }
    store
}

/// A paper decision whose inputs are `{}`, under another strategy id so it does
/// not clash with the fixture row.
fn empty_inputs_row(f: &Fixture) -> DecisionRow {
    DecisionRow {
        id: 0,
        strategy_id: "tsmom-v1-empty".to_string(),
        inputs_json: "{}".to_string(),
        ..f.row.clone()
    }
}

#[test]
fn a_replayable_decision_is_not_a_mismatch() {
    // R-605: the unchanged case.
    let f = replay_fixture::build();
    let result = fidelity(&f.store, &f.cfg, &f.strategy).unwrap();
    assert_eq!(result.replay_mismatches, 0);
}

#[test]
fn a_decision_with_empty_inputs_counts_as_one_mismatch_and_not_late() {
    // R-605
    let f = replay_fixture::build();
    let store = Store::open_in_memory().unwrap();
    store.put_sessions(&sessions()).unwrap();
    store.insert_decision(&empty_inputs_row(&f)).unwrap();

    let result = fidelity(&store, &f.cfg, &f.strategy).unwrap();
    assert_eq!(result.replay_mismatches, 1);
    assert_eq!(result.late_rebalances, 0);
}

#[test]
fn a_decision_whose_risk_free_bars_are_missing_counts_as_one_mismatch() {
    // R-605
    let f = replay_fixture::build();
    let store = store_without_risk_free();
    store.insert_decision(&f.row).unwrap();

    let result = fidelity(&store, &f.cfg, &f.strategy).unwrap();
    assert_eq!(result.replay_mismatches, 1);
}

#[test]
fn both_kinds_of_unreplayable_decision_count_two() {
    // R-605
    let f = replay_fixture::build();
    let store = store_without_risk_free();
    store.insert_decision(&f.row).unwrap();
    store.insert_decision(&empty_inputs_row(&f)).unwrap();

    let result = fidelity(&store, &f.cfg, &f.strategy).unwrap();
    assert_eq!(result.replay_mismatches, 2);
}
