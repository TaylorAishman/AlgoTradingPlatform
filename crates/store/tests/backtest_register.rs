//! D45: a backtest, its equity curve and its trial registration are stored together or not at all.

use chrono::{NaiveDate, TimeZone, Utc};
use pt_store::db::Store;
use pt_store::error::StoreError;
use pt_store::ops::{BacktestSave, TrialRow};
use rust_decimal::Decimal;

/// Largest difference allowed between a stored and an expected Sharpe (ST-28).
const SHARPE_TOLERANCE: f64 = 1e-12;

fn assert_sharpe(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() <= SHARPE_TOLERANCE,
        "sharpe {actual} differs from {expected} by more than {SHARPE_TOLERANCE}"
    );
}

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

fn trial(sharpe: f64) -> TrialRow {
    TrialRow {
        family: "tsmom-v1".to_string(),
        trial_hash: "h".to_string(),
        sharpe,
        n_obs: 2,
        runs: 1,
    }
}

fn save(store: &Store, eq: &[(NaiveDate, Decimal)], sharpe: f64) -> Result<i64, StoreError> {
    let run = BacktestSave {
        family: "tsmom-v1",
        trial_hash: "h",
        config_hash: "c",
        initial_capital: Decimal::from(50000),
        capital_source: "flag",
        equity: eq,
        at: Utc.with_ymd_and_hms(2024, 2, 1, 12, 0, 0).unwrap(),
    };
    store.save_backtest_and_register(&run, &trial(sharpe))
}

#[test]
fn run_equity_capital_and_trial_are_stored_together() {
    // R-597
    let store = Store::open_in_memory().unwrap();
    let eq = equity();
    let id = save(&store, &eq, 0.1).unwrap();
    assert_eq!(store.backtest_equity(id).unwrap(), eq);
    assert_eq!(
        store.backtest_capital(id).unwrap(),
        Some((Decimal::from(50000), "flag".to_string()))
    );
    assert_eq!(store.backtest_family(id).unwrap(), "tsmom-v1");
    let rows = store.trials("tsmom-v1").unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].runs, 1);
}

#[test]
fn second_call_gets_a_new_id_and_raises_runs() {
    // R-597
    let store = Store::open_in_memory().unwrap();
    let eq = equity();
    let first = save(&store, &eq, 0.1).unwrap();
    let second = save(&store, &eq, 0.2).unwrap();
    assert_ne!(first, second);
    let rows = store.trials("tsmom-v1").unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].runs, 2);
    assert_sharpe(rows[0].sharpe, 0.2);
}

#[test]
fn nan_sharpe_fails_and_leaves_no_run_and_no_trial_change() {
    // R-597
    let store = Store::open_in_memory().unwrap();
    let eq = equity();
    save(&store, &eq, 0.1).unwrap();
    let id = save(&store, &eq, 0.2).unwrap();
    assert!(save(&store, &eq, f64::NAN).is_err());
    assert!(matches!(
        store.backtest_family(id + 2),
        Err(StoreError::NotFound(_))
    ));
    assert!(matches!(
        store.backtest_family(id + 1),
        Err(StoreError::NotFound(_))
    ));
    let rows = store.trials("tsmom-v1").unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].runs, 2);
    assert_sharpe(rows[0].sharpe, 0.2);
}

#[test]
fn empty_equity_stores_the_run_and_the_trial() {
    // R-597 edge: empty equity
    let store = Store::open_in_memory().unwrap();
    let id = save(&store, &[], 0.1).unwrap();
    assert!(store.backtest_equity(id).unwrap().is_empty());
    assert_eq!(store.trials("tsmom-v1").unwrap()[0].runs, 1);
}

#[test]
fn empty_equity_with_nan_sharpe_stores_no_run() {
    // R-597 edge: empty equity, NaN Sharpe
    let store = Store::open_in_memory().unwrap();
    assert!(save(&store, &[], f64::NAN).is_err());
    assert!(matches!(
        store.backtest_family(1),
        Err(StoreError::NotFound(_))
    ));
    assert!(store.trials("tsmom-v1").unwrap().is_empty());
}

#[test]
fn at_is_stored_to_the_second() {
    // R-597 edge: `at` stored to the second
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("t.db");
    let store = Store::open(&path).unwrap();
    let at =
        Utc.with_ymd_and_hms(2024, 2, 1, 12, 0, 5).unwrap() + chrono::Duration::milliseconds(678);
    let eq = equity();
    let run = BacktestSave {
        family: "tsmom-v1",
        trial_hash: "h",
        config_hash: "c",
        initial_capital: Decimal::from(50000),
        capital_source: "flag",
        equity: &eq,
        at,
    };
    let id = store.save_backtest_and_register(&run, &trial(0.1)).unwrap();
    drop(store);
    let conn = rusqlite::Connection::open(&path).unwrap();
    let created_at: String = conn
        .query_row(
            "SELECT created_at FROM backtest_runs WHERE id = ?1",
            [id],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(created_at, "2024-02-01T12:00:05Z");
}
