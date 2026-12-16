//! The baseline `bh-volscaled-v1` series of `agent_returns` (R-1053, R-849).

mod common;

use chrono::{Datelike, NaiveDate, Weekday};
use common::agent::{agent_config, put, put_range, seeded_store, AGENT, PRIMARY_SEED};
use common::{date, store};
use pt_store::agent::NewProposal;
use pt_store::db::Store;
use pt_validate::agent_eval::agent_returns;
use rust_decimal::Decimal;

const ALL_CASH: &str = r#"{"allocation":{},"cash":"1"}"#;
const CUTOFF: &str = "2024-01-31";
// Two series of one simulation path differ by rounding only (standards row 93; ST-28).
const TOL: f64 = 1e-12;

fn weekdays(from: NaiveDate, to: NaiveDate) -> Vec<NaiveDate> {
    from.iter_days()
        .take_while(|d| *d <= to)
        .filter(|d| !matches!(d.weekday(), Weekday::Sat | Weekday::Sun))
        .collect()
}

// One valid all-cash proposal on every weekday 2024-02-26 to 03-08 for the primary seed.
fn put_all_cash(store: &Store) {
    for session in weekdays(date(2024, 2, 26), date(2024, 3, 8)) {
        let stored = store
            .put_proposal(&NewProposal {
                agent_id: AGENT,
                session,
                seed: PRIMARY_SEED,
                bundle_sha256: &"0".repeat(64),
                status: "valid",
                reason: None,
                allocation_json: Some(ALL_CASH),
                allocatable_json: r#"["bh-volscaled-v1","tsmom-v1"]"#,
                created_at: common::fetched_at(),
            })
            .expect("proposal stored");
        assert!(stored, "a fresh proposal row");
    }
}

// Asserts equal lengths and each pair of returns within `TOL`.
fn assert_series_close(got: &[f64], want: &[f64]) {
    assert_eq!(got.len(), want.len());
    for (g, w) in got.iter().zip(want) {
        assert!((g - w).abs() <= TOL, "{got:?} against {want:?}");
    }
}

// B: the benchmark series of the base rows.
fn base_benchmark() -> Vec<f64> {
    agent_returns(&seeded_store(), &agent_config(CUTOFF), AGENT)
        .unwrap()
        .benchmark
}

// R-1053 (1): nine finite values, one not 0, and the 100% baseline agent equals them (D-355).
#[test]
fn base_rows_benchmark_has_nine_finite_values_and_equals_the_agent() {
    let got = agent_returns(&seeded_store(), &agent_config(CUTOFF), AGENT).unwrap();
    assert_eq!(got.benchmark.len(), 9);
    assert!(got.benchmark.iter().all(|r| r.is_finite()));
    assert!(got.benchmark.iter().any(|r| r.abs() > TOL));
    assert_eq!(got.agent.len(), 9);
    let worst = got
        .agent
        .iter()
        .zip(&got.benchmark)
        .map(|(a, b)| (a - b).abs())
        .fold(0.0_f64, f64::max);
    assert!(worst <= TOL, "largest difference {worst}");
}

// R-1053 (2): all cash leaves the benchmark unchanged.
#[test]
fn all_cash_rows_leave_the_benchmark_unchanged() {
    let st = store();
    put_all_cash(&st);
    let got = agent_returns(&st, &agent_config(CUTOFF), AGENT).unwrap();
    assert!(got.agent.iter().all(|r| *r == 0.0));
    assert_series_close(&got.benchmark, &base_benchmark());
}

// R-1053 (3): invalid proposals leave the benchmark unchanged.
#[test]
fn invalid_rows_leave_the_benchmark_unchanged() {
    let st = store();
    put(&st, AGENT, date(2024, 2, 26), PRIMARY_SEED, "valid");
    weekdays(date(2024, 2, 27), date(2024, 3, 7))
        .into_iter()
        .for_each(|d| put(&st, AGENT, d, PRIMARY_SEED, "invalid"));
    put(&st, AGENT, date(2024, 3, 8), PRIMARY_SEED, "valid");
    let got = agent_returns(&st, &agent_config(CUTOFF), AGENT).unwrap();
    assert_eq!(got.benchmark.len(), 9);
    assert_series_close(&got.benchmark, &base_benchmark());
}

// R-1053 (4): no scored session gives an empty benchmark.
#[test]
fn cutoff_on_the_last_session_gives_an_empty_benchmark() {
    let got = agent_returns(&seeded_store(), &agent_config("2024-03-08"), AGENT).unwrap();
    assert!(got.benchmark.is_empty());
}

// R-1053 (5): the shadow cost is charged to the benchmark.
#[test]
fn shadow_cost_lowers_the_first_benchmark_return() {
    let st = seeded_store();
    let base = base_benchmark();
    let mut cfg = agent_config(CUTOFF);
    cfg.cost.shadow.spread_bps = Decimal::new(50, 0);
    let costly = agent_returns(&st, &cfg, AGENT).unwrap();
    assert!(costly.benchmark[0] < base[0]);
}

// R-1053 (1) negative: the benchmark does not follow the agent's own allocation.
#[test]
fn benchmark_is_not_the_agent_series_under_all_cash() {
    let st = store();
    put_all_cash(&st);
    let got = agent_returns(&st, &agent_config(CUTOFF), AGENT).unwrap();
    assert!(
        got.benchmark
            .iter()
            .zip(&got.agent)
            .any(|(b, a)| (b - a).abs() > TOL),
        "{:?} against {:?}",
        got.benchmark,
        got.agent
    );
}

// R-1053: a range with one extra valid session still yields the same benchmark window.
#[test]
fn benchmark_window_follows_the_scored_sessions() {
    let st = store();
    put_range(&st, AGENT, date(2024, 2, 26), date(2024, 3, 8));
    let got = agent_returns(&st, &agent_config(CUTOFF), AGENT).unwrap();
    assert_eq!(got.benchmark.len(), got.dates.len());
}
