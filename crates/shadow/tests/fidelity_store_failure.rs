//! P24 (R-605, D-105): a store failure inside a replay is returned, not counted.

mod replay_fixture;

use pt_data::error::DataError;
use pt_shadow::error::ShadowError;
use pt_shadow::fidelity::fidelity;
use pt_store::trading::DecisionRow;
use replay_fixture::Fixture;

fn empty_inputs_row(f: &Fixture) -> DecisionRow {
    DecisionRow {
        id: 0,
        strategy_id: "tsmom-v1-empty".to_string(),
        inputs_json: "{}".to_string(),
        ..f.row.clone()
    }
}

#[test]
fn a_dropped_bars_table_fails_the_replay_with_a_data_store_error() {
    // R-605 store-failure clause (D-105)
    let f = replay_fixture::build();
    f.store.execute_raw("DROP TABLE bars").unwrap();

    let result = fidelity(&f.store, &f.cfg, &f.strategy);
    assert!(
        matches!(result, Err(ShadowError::Data(DataError::Store(_)))),
        "got {result:?}"
    );
}

#[test]
fn a_dropped_bars_table_still_fails_with_a_second_empty_inputs_decision() {
    // R-605 store-failure clause (D-105)
    let f = replay_fixture::build();
    f.store.insert_decision(&empty_inputs_row(&f)).unwrap();
    f.store.execute_raw("DROP TABLE bars").unwrap();

    let result = fidelity(&f.store, &f.cfg, &f.strategy);
    assert!(
        matches!(result, Err(ShadowError::Data(DataError::Store(_)))),
        "got {result:?}"
    );
}

#[test]
fn a_dropped_bars_table_with_no_paper_decision_is_ok_with_no_mismatch() {
    // R-605 edge row, E cell: no replay runs
    let f = replay_fixture::build();
    f.store.execute_raw("DELETE FROM decisions").unwrap();
    f.store.execute_raw("DROP TABLE bars").unwrap();

    let result = fidelity(&f.store, &f.cfg, &f.strategy).unwrap();
    assert_eq!(result.replay_mismatches, 0);
}
