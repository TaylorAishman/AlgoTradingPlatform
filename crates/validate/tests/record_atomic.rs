//! V18 (R-609, D-46): `run_and_record_with` stores the run and registers its trial through
//! `save_backtest_and_register`, in one transaction.

mod common;

use common::{config, request, store};
use pt_core::clock::FixedClock;
use pt_validate::runner::{run_and_record, run_and_record_with, CapitalSource};
use rust_decimal::Decimal;

fn clock() -> FixedClock {
    FixedClock(common::fetched_at())
}

#[test]
fn the_runner_source_calls_neither_separate_store_operation() {
    // R-609: the scan of runner.rs.
    let src = include_str!("../src/runner.rs");
    assert!(
        !src.contains("register_trial("),
        "runner.rs still calls register_trial("
    );
    assert!(
        !src.contains("save_backtest_with_capital("),
        "runner.rs still calls save_backtest_with_capital("
    );
    assert!(
        src.contains("save_backtest_and_register("),
        "runner.rs does not call save_backtest_and_register("
    );
}

#[test]
fn one_run_stores_its_row_capital_source_and_one_trial() {
    // R-609 (old 365, 366, 526 unchanged)
    let store = store();
    let mut req = request();
    req.initial_capital = Decimal::new(250_000, 0);
    let out =
        run_and_record_with(&store, &config(), &req, CapitalSource::Flag, &clock()).expect("run");

    assert_eq!(
        store.backtest_equity(out.run_id).expect("equity"),
        out.result.equity
    );
    assert_eq!(
        store.backtest_capital(out.run_id).expect("capital"),
        Some((Decimal::new(250_000, 0), "flag".to_string()))
    );
    let trials = store.trials("tsmom-v1").expect("trials");
    assert_eq!(trials.len(), 1);
    assert_eq!(trials[0].trial_hash, out.trial_hash);
    assert_eq!(trials[0].runs, 1);
}

#[test]
fn a_repeat_makes_two_runs_of_one_trial() {
    // R-609 (old 366)
    let store = store();
    let first = run_and_record(&store, &config(), &request(), &clock()).expect("first");
    let second = run_and_record(&store, &config(), &request(), &clock()).expect("second");
    assert_ne!(first.run_id, second.run_id);
    let trials = store.trials("tsmom-v1").expect("trials");
    assert_eq!(trials.len(), 1);
    assert_eq!(trials[0].runs, 2);
}
