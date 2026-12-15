//! The dated daily returns of the simulated agent (R-1051, R-849).

mod common;

use chrono::{Datelike, NaiveDate, Weekday};
use common::agent::{agent_config, put_range, seeded_store, AGENT};
use common::{date, store, store_with};
use pt_store::agent::NewProposal;
use pt_store::db::Store;
use pt_validate::agent_eval::{agent_returns, evaluate_agent};
use pt_validate::error::ValidateError;
use rust_decimal::Decimal;

const ALL_CASH: &str = r#"{"allocation":{},"cash":"1"}"#;
const ALL_BIH: &str = r#"{"allocation":{"bh-volscaled-v1":"1","tsmom-v1":"0"},"cash":"0"}"#;
// Two series of one simulation path differ by rounding only (standards row 93; ST-28).
const TOL: f64 = 1e-12;

fn weekdays(from: NaiveDate, to: NaiveDate) -> Vec<NaiveDate> {
    from.iter_days()
        .take_while(|d| *d <= to)
        .filter(|d| !matches!(d.weekday(), Weekday::Sat | Weekday::Sun))
        .collect()
}

// One valid proposal of `allocation` on every weekday 2024-02-26 to 03-08 for `seed`.
fn put_allocation(store: &Store, seed: i64, allocation: &str) {
    for session in weekdays(date(2024, 2, 26), date(2024, 3, 8)) {
        let stored = store
            .put_proposal(&NewProposal {
                agent_id: AGENT,
                session,
                seed,
                bundle_sha256: &"0".repeat(64),
                status: "valid",
                reason: None,
                allocation_json: Some(allocation),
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

fn nine_dates() -> Vec<NaiveDate> {
    vec![
        date(2024, 2, 28),
        date(2024, 2, 29),
        date(2024, 3, 1),
        date(2024, 3, 4),
        date(2024, 3, 5),
        date(2024, 3, 6),
        date(2024, 3, 7),
        date(2024, 3, 8),
        date(2024, 3, 11),
    ]
}

// R-1051 (1): nine dated, finite, not all zero returns; agrees with evaluate_agent.
#[test]
fn base_rows_give_nine_dated_finite_returns_not_all_zero() {
    let st = seeded_store();
    let cfg = agent_config("2024-01-31");
    let got = agent_returns(&st, &cfg, AGENT).unwrap();
    assert_eq!(got.dates, nine_dates());
    assert_eq!(got.agent.len(), 9);
    assert!(got.agent.iter().all(|r| r.is_finite()));
    assert!(got.agent.iter().any(|r| r.abs() > TOL));
    assert_eq!(evaluate_agent(&st, &cfg, AGENT).unwrap().scored_sessions, 9);
}

// R-1051 (2): all cash returns exactly 0 on every date.
#[test]
fn all_cash_rows_return_exactly_zero_on_every_date() {
    let st = store();
    put_allocation(&st, 1, ALL_CASH);
    let got = agent_returns(&st, &agent_config("2024-01-31"), AGENT).unwrap();
    assert_eq!(got.dates, nine_dates());
    assert!(got.agent.iter().all(|r| *r == 0.0));
}

// R-1051 (3): rows of seed 2 never change the agent series.
#[test]
fn rows_of_the_second_seed_do_not_change_the_returns() {
    let st = store();
    put_allocation(&st, 1, ALL_CASH);
    put_allocation(&st, 2, ALL_BIH);
    let got = agent_returns(&st, &agent_config("2024-01-31"), AGENT).unwrap();
    assert_eq!(got.agent.len(), 9);
    assert!(got.agent.iter().all(|r| *r == 0.0));
}

// R-1051 (4): a cutoff on the last session scores nothing: Ok with empty vectors.
#[test]
fn cutoff_on_the_last_session_gives_empty_series() {
    let got = agent_returns(&seeded_store(), &agent_config("2024-03-08"), AGENT).unwrap();
    assert!(got.dates.is_empty());
    assert!(got.agent.is_empty());
}

// R-1051 (5): no stored row is Invalid.
#[test]
fn no_stored_proposal_is_invalid() {
    let err = agent_returns(&store(), &agent_config("2024-01-31"), AGENT).err();
    assert!(
        matches!(err, Some(ValidateError::Invalid(_))),
        "got {err:?}"
    );
}

// R-1051 (6): the shadow cost lowers the first return; the research cost changes nothing.
#[test]
fn shadow_cost_is_charged_and_research_cost_is_not() {
    let st = seeded_store();
    let base_cfg = agent_config("2024-01-31");
    let base = agent_returns(&st, &base_cfg, AGENT).unwrap();

    let mut shadow = agent_config("2024-01-31");
    shadow.cost.shadow.spread_bps = Decimal::new(50, 0);
    let costly = agent_returns(&st, &shadow, AGENT).unwrap();
    assert!(costly.agent[0] < base.agent[0]);

    let mut research = agent_config("2024-01-31");
    research.cost.research.spread_bps = Decimal::new(50, 0);
    research.cost.research.impact_coeff = Decimal::ZERO;
    let same = agent_returns(&st, &research, AGENT).unwrap();
    assert_eq!(same.dates, base.dates);
    assert_series_close(&same.agent, &base.agent);
}

// R-1051 (7): two calls on the same inputs return equal results.
#[test]
fn two_calls_return_equal_results() {
    let st = seeded_store();
    let cfg = agent_config("2024-01-31");
    let first = agent_returns(&st, &cfg, AGENT).unwrap();
    let second = agent_returns(&st, &cfg, AGENT).unwrap();
    assert_eq!(first.dates, second.dates);
    assert_series_close(&first.agent, &second.agent);
}

// R-1051 (8): a missing bar on 03-07 ends the dates at 03-06.
#[test]
fn a_bar_bound_shortens_the_dates() {
    let st = store_with(&[("S3", date(2024, 3, 7))], Decimal::ONE);
    put_range(&st, AGENT, date(2024, 2, 26), date(2024, 3, 8));
    let got = agent_returns(&st, &agent_config("2024-01-31"), AGENT).unwrap();
    assert_eq!(
        got.dates,
        vec![
            date(2024, 2, 28),
            date(2024, 2, 29),
            date(2024, 3, 1),
            date(2024, 3, 4),
            date(2024, 3, 5),
            date(2024, 3, 6),
        ]
    );
    assert_eq!(got.agent.len(), 6);
}
