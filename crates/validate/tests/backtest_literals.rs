//! V39 (R-1013): `tsmom` and `benchmark` on a config without `[[stocks]]` keep the trial
//! hash, the family and the metrics they have at `bb699fa`.

mod common;

use common::{config, date, fetched_at, request, store};
use pt_core::clock::FixedClock;
use pt_validate::runner::{run_and_record, BacktestOutcome};
use rust_decimal::Decimal;

/// Tolerance for a literal `f64` metric (standards section 4 row 79).
const METRIC_TOL: f64 = 1e-12;

struct Literals {
    strategy: &'static str,
    hash: &'static str,
    family: &'static str,
    sharpe: f64,
    cagr: f64,
    vol: f64,
    max_drawdown: f64,
    turnover: f64,
    cost_total: Decimal,
    borrow_total: Decimal,
    fills: usize,
    last_equity: Decimal,
    trial_sharpe: f64,
}

fn near(name: &str, got: f64, want: f64) {
    assert!(
        (got - want).abs() <= METRIC_TOL,
        "{name}: got {got}, want {want} within {METRIC_TOL}"
    );
}

fn check(l: &Literals) -> BacktestOutcome {
    let store = store();
    let mut req = request();
    req.strategy = l.strategy.into();
    let out = run_and_record(&store, &config(), &req, &FixedClock(fetched_at())).expect("run");

    assert_eq!(out.trial_hash, l.hash);
    assert_eq!(store.backtest_family(out.run_id).expect("family"), l.family);
    let m = &out.metrics;
    near("sharpe", m.sharpe, l.sharpe);
    near("cagr", m.cagr, l.cagr);
    near("vol", m.vol, l.vol);
    near("max_drawdown", m.max_drawdown, l.max_drawdown);
    near("turnover", m.turnover, l.turnover);
    assert_eq!(m.cost_total, l.cost_total);
    assert_eq!(m.borrow_total, l.borrow_total);
    assert_eq!(m.n_obs, 216);
    assert_eq!(out.result.fills.len(), l.fills);
    assert!(out.result.rejected.is_empty());
    assert_eq!(out.result.equity.len(), 217);
    assert_eq!(
        out.result.equity.last(),
        Some(&(date(2024, 12, 30), l.last_equity))
    );

    let rows = store.trials(l.family).expect("trials");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].trial_hash, l.hash);
    assert_eq!(rows[0].n_obs, 216);
    assert_eq!(rows[0].runs, 1);
    near("trial sharpe", rows[0].sharpe, l.trial_sharpe);
    out
}

#[test]
fn tsmom_keeps_its_hash_family_and_metrics_without_stocks() {
    // R-1013 (1)
    check(&Literals {
        strategy: "tsmom",
        hash: "a6f7ecf2dd81628742a354bc7a58fcf0846142e0bb7d533e9ba6e827982ff151",
        family: "tsmom-v1",
        sharpe: 0.9218611216581903,
        cagr: 0.1351347801711984,
        vol: 0.11814835336294495,
        max_drawdown: 0.09516217373536798,
        turnover: 1.5016289868628985,
        cost_total: Decimal::new(255_810_764, 6),
        borrow_total: Decimal::new(27_321_221, 6),
        fills: 60,
        last_equity: Decimal::new(111_476_548_015, 6),
        trial_sharpe: 0.058071792172538834,
    });
}

#[test]
fn benchmark_keeps_its_hash_family_and_metrics_without_stocks() {
    // R-1013 (2)
    check(&Literals {
        strategy: "benchmark",
        hash: "23506502f64cbffa039a4ff1b28e09211fa395e1caf321bcac73430ec3c22e49",
        family: "bh-volscaled-v1",
        sharpe: 1.209568726682353,
        cagr: 0.17112375482276376,
        vol: 0.11561376917902937,
        max_drawdown: 0.06711583061416955,
        turnover: 0.8831675713247678,
        cost_total: Decimal::new(126_536_001, 6),
        borrow_total: Decimal::ZERO,
        fills: 45,
        last_equity: Decimal::new(114_499_183_999, 6),
        trial_sharpe: 0.07619566772482292,
    });
}
