//! V17 (R-608): backtest metrics annualise with `stats.periods_per_year`.

mod common;

use common::{config, request, store};
use pt_core::clock::FixedClock;
use pt_validate::runner::{run_and_record, BacktestOutcome};

const TOL: f64 = 1e-9;

fn run_with(periods_per_year: u32) -> (pt_store::db::Store, BacktestOutcome) {
    let store = store();
    let mut cfg = config();
    cfg.stats.periods_per_year = periods_per_year;
    let clock = FixedClock(common::fetched_at());
    let out = run_and_record(&store, &cfg, &request(), &clock).expect("run");
    (store, out)
}

fn close_to(name: &str, got: f64, want: f64) {
    assert!(
        (got - want).abs() <= TOL,
        "{name}: got {got}, want {want} (tolerance {TOL})"
    );
}

#[test]
fn halving_periods_per_year_rescales_every_metric() {
    // R-608: tolerance 1e-9 from the acceptance check.
    let (_, first) = run_with(252);
    let (_, second) = run_with(126);
    let (a, b) = (&first.metrics, &second.metrics);
    let root_half = 0.5_f64.sqrt();

    assert!(
        a.sharpe != 0.0,
        "the fixture run has a nonzero Sharpe ratio"
    );
    assert!(a.vol > 0.0, "the fixture run has varying equity");
    assert!(a.turnover > 0.0, "the fixture run trades");
    assert!(a.cagr != 0.0, "the fixture run changes equity");

    close_to("sharpe", b.sharpe, a.sharpe * root_half);
    close_to("vol", b.vol, a.vol * root_half);
    close_to("turnover", b.turnover, a.turnover * 0.5);
    close_to("cagr", b.cagr, (1.0 + a.cagr).powf(0.5) - 1.0);
}

#[test]
fn periods_per_year_changes_neither_the_trial_hash_nor_the_stored_sharpe() {
    // R-608
    let (store_a, first) = run_with(252);
    let (store_b, second) = run_with(126);
    assert_eq!(first.trial_hash, second.trial_hash);

    let ta = store_a.trials("tsmom-v1").expect("trials");
    let tb = store_b.trials("tsmom-v1").expect("trials");
    assert_eq!(ta.len(), 1);
    assert_eq!(tb.len(), 1);
    assert_eq!(ta[0].trial_hash, tb[0].trial_hash);
    close_to("stored sharpe", tb[0].sharpe, ta[0].sharpe);
}
