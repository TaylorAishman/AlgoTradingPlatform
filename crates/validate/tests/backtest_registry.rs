//! V28 (R-846): the backtest runner builds any registry ID through `registry::build`
//! and keeps `tsmom` and `benchmark` (card items: `registry::build`, `tool_context`).

mod common;

use common::{config, request, store};
use pt_core::clock::FixedClock;
use pt_core::types::Symbol;
use pt_strategy::benchmark::LongOnly;
use pt_strategy::strategy::Strategy;
use pt_strategy::tsmom::{Tsmom, TsmomParams};
use pt_validate::error::ValidateError;
use pt_validate::runner::{run_and_record, trial_hash, BacktestRequest};
use std::sync::Arc;

fn clock() -> FixedClock {
    FixedClock(common::fetched_at())
}

fn request_for(id: &str) -> BacktestRequest {
    BacktestRequest {
        strategy: id.into(),
        ..request()
    }
}

#[test]
fn a_registry_id_runs_and_registers_a_trial_in_its_own_family() {
    // R-846
    let store = store();
    let out = run_and_record(&store, &config(), &request_for("sma10-v1"), &clock()).expect("run");
    let trials = store.trials("sma10-v1").expect("trials");
    assert_eq!(trials.len(), 1);
    assert_eq!(trials[0].trial_hash, out.trial_hash);
    assert_eq!(trials[0].runs, 1);
    assert_eq!(trials[0].n_obs as usize, out.metrics.n_obs);
    assert!(out.metrics.n_obs > 0);
    assert!(!out.result.equity.is_empty());
    assert!(store.trials("tsmom-v1").expect("tsmom").is_empty());
}

#[test]
fn a_repeated_registry_run_adds_to_runs_not_trials() {
    // R-846 edge case: a repeated run adds to `runs` as landed
    let store = store();
    run_and_record(&store, &config(), &request_for("sma10-v1"), &clock()).expect("first");
    run_and_record(&store, &config(), &request_for("sma10-v1"), &clock()).expect("second");
    let trials = store.trials("sma10-v1").expect("trials");
    assert_eq!(trials.len(), 1);
    assert_eq!(trials[0].runs, 2);
}

#[test]
fn another_etf_id_registers_under_its_own_family() {
    // R-846
    let store = store();
    let out = run_and_record(&store, &config(), &request_for("erc-v1"), &clock()).expect("run");
    let trials = store.trials("erc-v1").expect("trials");
    assert_eq!(trials.len(), 1);
    assert_eq!(trials[0].trial_hash, out.trial_hash);
}

#[test]
fn tsmom_and_benchmark_keep_their_trial_hash_and_family() {
    // R-846: the hash is the landed `trial_hash` of the request and the strategy's params.
    let cfg = config();
    let cal = Arc::new(store().calendar().expect("calendar"));
    let ts = Tsmom::new(
        TsmomParams {
            lookback_months: cfg.strategy.lookback_months.clone(),
            risk_free_symbol: Symbol::new(&cfg.strategy.risk_free_symbol).expect("symbol"),
        },
        Arc::clone(&cal),
    );
    let bench = LongOnly::new(Arc::clone(&cal));
    let st = store();
    let a = run_and_record(&st, &cfg, &request_for("tsmom"), &clock()).expect("tsmom");
    let b = run_and_record(&st, &cfg, &request_for("benchmark"), &clock()).expect("benchmark");
    assert_eq!(
        a.trial_hash,
        trial_hash(&cfg, &request_for("tsmom"), &ts.params_canonical())
    );
    assert_eq!(
        b.trial_hash,
        trial_hash(&cfg, &request_for("benchmark"), &bench.params_canonical())
    );
    assert_eq!(st.trials("tsmom-v1").expect("t").len(), 1);
    assert_eq!(st.trials("bh-volscaled-v1").expect("b").len(), 1);
}

#[test]
fn an_unknown_strategy_is_invalid_and_names_the_id() {
    // R-846
    let store = store();
    let err =
        run_and_record(&store, &config(), &request_for("nope"), &clock()).expect_err("unknown id");
    match err {
        ValidateError::Invalid(text) => assert!(
            text.contains("unknown strategy \"nope\""),
            "text was {text:?}"
        ),
        other => panic!("expected Invalid, got {other:?}"),
    }
}

#[test]
fn an_unknown_strategy_stores_nothing() {
    // R-846 negative: a refused run registers no trial.
    let store = store();
    let _ = run_and_record(&store, &config(), &request_for("nope"), &clock());
    assert!(store.trials("nope").expect("trials").is_empty());
}
