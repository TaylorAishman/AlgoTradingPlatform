//! The baseline `static-blend` series of `agent_returns` (R-1054, R-849; D-355, D-354).

mod common;

use chrono::{Datelike, NaiveDate, Weekday};
use common::agent::{agent_config, AGENT, PRIMARY_SEED};
use common::{date, store};
use pt_store::agent::NewProposal;
use pt_store::db::Store;
use pt_validate::agent_eval::{agent_returns, AgentReturns};

const ALL_CASH: &str = r#"{"allocation":{},"cash":"1"}"#;
const HALF: &str = r#"{"allocation":{"bh-volscaled-v1":"0.5","tsmom-v1":"0.5"},"cash":"0"}"#;
const ALL_BIH: &str = r#"{"allocation":{"bh-volscaled-v1":"1","tsmom-v1":"0"},"cash":"0"}"#;
const BOTH: &str = r#"["bh-volscaled-v1","tsmom-v1"]"#;
const CUTOFF: &str = "2024-01-31";
const TOLERANCE: f64 = 1e-12; // R-1054 (1), (3)

fn weekdays(from: NaiveDate, to: NaiveDate) -> Vec<NaiveDate> {
    from.iter_days()
        .take_while(|d| *d <= to)
        .filter(|d| !matches!(d.weekday(), Weekday::Sat | Weekday::Sun))
        .collect()
}

// The base rows (2024-02-26 to 03-08, valid, primary seed) with `allocation` and `allocatable`.
fn rows(allocation: &str, allocatable: &str) -> Store {
    let st = store();
    for session in weekdays(date(2024, 2, 26), date(2024, 3, 8)) {
        let stored = st
            .put_proposal(&NewProposal {
                agent_id: AGENT,
                session,
                seed: PRIMARY_SEED,
                bundle_sha256: &"0".repeat(64),
                status: "valid",
                reason: None,
                allocation_json: Some(allocation),
                allocatable_json: allocatable,
                created_at: common::fetched_at(),
            })
            .expect("proposal stored");
        assert!(stored, "a fresh proposal row");
    }
    st
}

fn run(st: &Store, cutoff: &str) -> AgentReturns {
    agent_returns(st, &agent_config(cutoff), AGENT).expect("series")
}

// R-1054 (6): `dates`, `agent`, `benchmark` and `static_blend` all have length `n`.
fn assert_lengths(got: &AgentReturns, n: usize) {
    assert_eq!(got.dates.len(), n, "dates");
    assert_eq!(got.agent.len(), n, "agent");
    assert_eq!(got.benchmark.len(), n, "benchmark");
    assert_eq!(got.static_blend.len(), n, "static_blend");
}

fn worst(a: &[f64], b: &[f64]) -> f64 {
    a.iter()
        .zip(b)
        .map(|(x, y)| (x - y).abs())
        .fold(0.0_f64, f64::max)
}

// R-1054 (1), (6): one ID equals the benchmark.
#[test]
fn one_allocatable_id_gives_the_benchmark_series() {
    let got = run(&rows(ALL_BIH, r#"["bh-volscaled-v1"]"#), CUTOFF);
    assert_eq!(got.static_blend.len(), 9);
    assert_eq!(got.benchmark.len(), 9);
    assert_lengths(&got, 9);
    assert!(got.benchmark.iter().any(|r| r.abs() > TOLERANCE));
    let w = worst(&got.static_blend, &got.benchmark);
    assert!(w <= TOLERANCE, "largest difference {w}");
}

// R-1054 (2): the empty set holds no position.
#[test]
fn empty_allocatable_set_gives_exact_zero_returns() {
    let got = run(&rows(ALL_BIH, "[]"), CUTOFF);
    assert_eq!(got.static_blend, vec![0.0; 9]);
    assert_lengths(&got, 9);
    assert!(got.benchmark.iter().any(|r| r.abs() > TOLERANCE));
}

// R-1054 (3), (6): two IDs at 0.5 each equal the agent with that allocation.
#[test]
fn two_ids_equal_the_half_half_agent() {
    let got = run(&rows(HALF, BOTH), CUTOFF);
    assert_eq!(got.static_blend.len(), 9);
    assert_eq!(got.agent.len(), 9);
    assert_eq!(got.dates.len(), 9);
    assert_lengths(&got, 9);
    assert!(got.static_blend.iter().any(|r| r.abs() > TOLERANCE));
    let w = worst(&got.agent, &got.static_blend);
    assert!(w <= TOLERANCE, "largest difference {w}");
}

// R-1054 (3) negative: the blend of two IDs is not the single-ID series.
#[test]
fn two_ids_differ_from_the_one_id_series() {
    let two = run(&rows(HALF, BOTH), CUTOFF);
    let one = run(&rows(HALF, r#"["bh-volscaled-v1"]"#), CUTOFF);
    assert_lengths(&two, 9);
    assert_lengths(&one, 9);
    assert!(worst(&two.static_blend, &one.static_blend) > TOLERANCE);
}

// R-1054 (4): the agent's cash does not change the static blend.
#[test]
fn all_cash_agent_leaves_the_static_blend_unchanged() {
    let cash = run(&rows(ALL_CASH, BOTH), CUTOFF);
    let half = run(&rows(HALF, BOTH), CUTOFF);
    assert_eq!(cash.static_blend.len(), half.static_blend.len());
    assert_lengths(&cash, 9);
    assert_lengths(&half, 9);
    let w = worst(&cash.static_blend, &half.static_blend);
    assert!(w <= TOLERANCE, "largest difference {w}");
    assert!(cash.agent.iter().all(|r| *r == 0.0));
    assert!(cash.static_blend.iter().any(|r| r.abs() > TOLERANCE));
}

// R-1054 (5): no scored session gives an empty series.
#[test]
fn cutoff_on_the_last_session_gives_an_empty_static_blend() {
    let got = run(&rows(HALF, BOTH), "2024-03-08");
    assert!(got.static_blend.is_empty());
    assert!(got.agent.is_empty());
    assert!(got.benchmark.is_empty());
    assert!(got.dates.is_empty());
    assert_lengths(&got, 0);
}
