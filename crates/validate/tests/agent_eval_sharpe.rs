//! `AgentEval.sharpe`: the per-period Sharpe of the agent's daily excess returns (R-1056, D-356).

mod common;

use chrono::{Datelike, NaiveDate, Weekday};
use common::agent::{agent_config, put, seeded_store, AGENT, PRIMARY_SEED};
use common::{date, sessions, store, FEED};
use pt_core::types::{Adjustment, Symbol};
use pt_stats::perf::sharpe;
use pt_store::agent::NewProposal;
use pt_store::db::Store;
use pt_validate::agent_eval::{agent_returns, evaluate_agent};
use rust_decimal::prelude::ToPrimitive;

const ALL_CASH: &str = r#"{"allocation":{},"cash":"1"}"#;
const CUTOFF: &str = "2024-01-31";
// The absolute tolerance of R-1056 (1) and (3) (D-356; ST-28).
const TOL: f64 = 1e-9;
// The relative tolerance of R-1056 (2): the deviations of the series are near 1e-8 (standards row 93).
const REL_TOL: f64 = 1e-6;

// rf[i]: the adjusted BIL close of dates[i] over that of the previous session, minus 1.
fn risk_free(store: &Store, dates: &[NaiveDate]) -> Vec<f64> {
    let all = sessions();
    let bil = Symbol::new("BIL").unwrap();
    let bars = store
        .bars_asof(
            &bil,
            Adjustment::All,
            FEED,
            date(2024, 1, 1),
            date(2024, 12, 31),
            None,
        )
        .unwrap();
    let close = |d: NaiveDate| {
        bars.iter()
            .find(|b| b.date == d)
            .and_then(|b| b.close.value().to_f64())
            .unwrap()
    };
    dates
        .iter()
        .map(|d| {
            let pos = all.iter().position(|s| s == d).unwrap();
            close(*d) / close(all[pos - 1]) - 1.0
        })
        .collect()
}

fn weekdays(from: NaiveDate, to: NaiveDate) -> Vec<NaiveDate> {
    from.iter_days()
        .take_while(|d| *d <= to)
        .filter(|d| !matches!(d.weekday(), Weekday::Sat | Weekday::Sun))
        .collect()
}

// R-1056 (1): the base rows give the Sharpe of agent minus risk-free, within 1e-9 (D-356).
#[test]
fn base_rows_sharpe_is_that_of_the_excess_over_the_risk_free_returns() {
    let st = seeded_store();
    let cfg = agent_config(CUTOFF);
    let got = agent_returns(&st, &cfg, AGENT).unwrap();
    let rf = risk_free(&st, &got.dates);
    let excess: Vec<f64> = got.agent.iter().zip(&rf).map(|(a, r)| a - r).collect();
    let want = sharpe(&excess);
    assert!(want.abs() > TOL, "the fixture has a varying excess series");
    let eval = evaluate_agent(&st, &cfg, AGENT).unwrap();
    assert_eq!(eval.scored_sessions, 9);
    let x = eval.sharpe.expect("a Sharpe with scored sessions");
    assert!((x - want).abs() <= TOL, "sharpe {x} against {want}");
}

// R-1056 (2): all cash gives the Sharpe of minus the risk-free returns, below 0 (1e-6 relative).
#[test]
fn all_cash_sharpe_is_that_of_minus_the_risk_free_returns_and_negative() {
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
                allocation_json: Some(ALL_CASH),
                allocatable_json: r#"["bh-volscaled-v1","tsmom-v1"]"#,
                created_at: common::fetched_at(),
            })
            .unwrap();
        assert!(stored);
    }
    let cfg = agent_config(CUTOFF);
    let dates = agent_returns(&st, &cfg, AGENT).unwrap().dates;
    let excess: Vec<f64> = risk_free(&st, &dates).iter().map(|r| -r).collect();
    let want = sharpe(&excess);
    let x = evaluate_agent(&st, &cfg, AGENT)
        .unwrap()
        .sharpe
        .expect("Some");
    assert!(x < 0.0, "sharpe {x}");
    assert!(
        ((x - want) / want).abs() <= REL_TOL,
        "sharpe {x} against {want}"
    );
}

// R-1056 (3): one scored session gives one return and a Sharpe of exactly 0.
#[test]
fn one_scored_session_has_a_sharpe_of_zero() {
    let st = store();
    put(&st, AGENT, date(2024, 2, 26), PRIMARY_SEED, "valid");
    put(&st, AGENT, date(2024, 2, 27), PRIMARY_SEED, "valid");
    let eval = evaluate_agent(&st, &agent_config(CUTOFF), AGENT).unwrap();
    assert_eq!(eval.scored_sessions, 1);
    let x = eval.sharpe.expect("a Sharpe with one scored session");
    assert!(x.abs() <= TOL, "sharpe {x}");
}

// R-1056 (4): no scored session gives None.
#[test]
fn no_scored_session_has_no_sharpe() {
    let eval = evaluate_agent(&seeded_store(), &agent_config("2024-03-08"), AGENT).unwrap();
    assert_eq!(eval.scored_sessions, 0);
    assert_eq!(eval.sharpe, None);
}
