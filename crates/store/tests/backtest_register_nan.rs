//! R-644: a NaN trial Sharpe fails `save_backtest_and_register` with
//! `StoreError::Sql`. Pins as-built behaviour (D-84); the error text is not
//! asserted.

use chrono::{NaiveDate, TimeZone, Utc};
use pt_store::db::Store;
use pt_store::error::StoreError;
use pt_store::ops::{BacktestSave, TrialRow};
use rust_decimal::Decimal;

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
    let trial = TrialRow {
        family: "tsmom-v1".to_string(),
        trial_hash: "h".to_string(),
        sharpe,
        n_obs: 2,
        runs: 1,
    };
    store.save_backtest_and_register(&run, &trial)
}

#[test]
fn nan_sharpe_is_sql_error() {
    let store = Store::open_in_memory().unwrap();
    let r = save(&store, &equity(), f64::NAN);
    assert!(matches!(r, Err(StoreError::Sql(_))), "got {r:?}");
}

#[test]
fn negative_nan_sharpe_is_sql_error() {
    let store = Store::open_in_memory().unwrap();
    let r = save(&store, &equity(), -f64::NAN);
    assert!(matches!(r, Err(StoreError::Sql(_))), "got {r:?}");
}

#[test]
fn nan_sharpe_with_no_equity_is_sql_error() {
    let store = Store::open_in_memory().unwrap();
    let r = save(&store, &[], f64::NAN);
    assert!(matches!(r, Err(StoreError::Sql(_))), "got {r:?}");
}

#[test]
fn nan_sharpe_after_two_stored_runs_is_sql_error() {
    let store = Store::open_in_memory().unwrap();
    save(&store, &equity(), 0.1).unwrap();
    save(&store, &equity(), 0.2).unwrap();
    let r = save(&store, &equity(), f64::NAN);
    assert!(matches!(r, Err(StoreError::Sql(_))), "got {r:?}");
}
