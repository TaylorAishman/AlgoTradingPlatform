//! R-643: `save_backtest_and_register` stores the run and the trial each as
//! given, without comparing them. Pins as-built behaviour (D-83).

use std::path::Path;

use chrono::{NaiveDate, TimeZone, Utc};
use pt_store::db::Store;
use pt_store::ops::{BacktestSave, TrialRow};
use rusqlite::Connection;
use rust_decimal::Decimal;

/// Largest difference allowed between a stored and an expected Sharpe (R-643: 1e-12).
const SHARPE_TOLERANCE: f64 = 1e-12;

fn equity() -> Vec<(NaiveDate, Decimal)> {
    vec![
        (
            NaiveDate::from_ymd_opt(2024, 1, 2).unwrap(),
            Decimal::from(50000),
        ),
        (
            NaiveDate::from_ymd_opt(2024, 1, 3).unwrap(),
            Decimal::new(5001250, 2),
        ),
        (
            NaiveDate::from_ymd_opt(2024, 1, 4).unwrap(),
            Decimal::new(4999900, 2),
        ),
    ]
}

fn save(store: &Store, eq: &[(NaiveDate, Decimal)]) -> i64 {
    let run = BacktestSave {
        family: "fam-run",
        trial_hash: "h-run",
        config_hash: "c",
        initial_capital: Decimal::from(50000),
        capital_source: "flag",
        equity: eq,
        at: Utc.with_ymd_and_hms(2024, 2, 1, 12, 0, 0).unwrap(),
    };
    let trial = TrialRow {
        family: "fam-trial".to_string(),
        trial_hash: "h-trial".to_string(),
        sharpe: 0.1,
        n_obs: 2,
        runs: 1,
    };
    store.save_backtest_and_register(&run, &trial).unwrap()
}

/// The family and trial hash of the `backtest_runs` row of `id`, read on a second connection.
fn run_row(path: &Path, id: i64) -> (String, String) {
    Connection::open(path)
        .unwrap()
        .query_row(
            "SELECT family, trial_hash FROM backtest_runs WHERE id = ?1",
            [id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap()
}

// R-643
#[test]
fn run_and_trial_are_stored_each_as_given() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("t.db");
    let store = Store::open(&path).unwrap();
    let eq = equity();
    let id = save(&store, &eq);

    assert_eq!(store.backtest_family(id).unwrap(), "fam-run");
    assert_eq!(store.backtest_equity(id).unwrap(), eq);
    let rows = store.trials("fam-trial").unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].family, "fam-trial");
    assert_eq!(rows[0].trial_hash, "h-trial");
    assert!((rows[0].sharpe - 0.1).abs() <= SHARPE_TOLERANCE);
    assert_eq!(rows[0].n_obs, 2);
    assert_eq!(rows[0].runs, 1);
    assert!(store.trials("fam-run").unwrap().is_empty());
    assert_eq!(
        run_row(&path, id),
        ("fam-run".to_string(), "h-run".to_string())
    );
}

// R-643 edge case: a second call with the same run and trial.
#[test]
fn second_identical_call_gets_a_new_id_and_raises_trial_runs() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("t.db");
    let store = Store::open(&path).unwrap();
    let eq = equity();
    let first = save(&store, &eq);
    let second = save(&store, &eq);

    assert_ne!(second, first);
    let rows = store.trials("fam-trial").unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].runs, 2);
    assert!(store.trials("fam-run").unwrap().is_empty());
    assert_eq!(
        run_row(&path, second),
        ("fam-run".to_string(), "h-run".to_string())
    );
}
