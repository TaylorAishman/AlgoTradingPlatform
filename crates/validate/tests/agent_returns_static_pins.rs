//! The allocatable sets of the baseline `static-blend` of `agent_returns` (R-1055; D-355).

mod common;

use chrono::{Datelike, NaiveDate, Weekday};
use common::agent::{agent_config, AGENT, ALL_BIH};
use common::{date, store};
use pt_store::agent::NewProposal;
use pt_store::db::Store;
use pt_validate::agent_eval::{agent_returns, AgentReturns};
use pt_validate::error::ValidateError;

const BH: &str = r#"["bh-volscaled-v1"]"#;
const TOLERANCE: f64 = 1e-12; // R-1055 (3), (5)

fn weekdays(from: NaiveDate, to: NaiveDate) -> Vec<NaiveDate> {
    from.iter_days()
        .take_while(|d| *d <= to)
        .filter(|d| !matches!(d.weekday(), Weekday::Sat | Weekday::Sun))
        .collect()
}

// One row for the agent: `valid` rows hold ALL_BIH, others no allocation.
fn put(st: &Store, session: NaiveDate, seed: i64, status: &str, allocatable: &str) {
    let valid = status == "valid";
    let stored = st
        .put_proposal(&NewProposal {
            agent_id: AGENT,
            session,
            seed,
            bundle_sha256: &"0".repeat(64),
            status,
            reason: if valid { None } else { Some("not_json") },
            allocation_json: if valid { Some(ALL_BIH) } else { None },
            allocatable_json: allocatable,
            created_at: common::fetched_at(),
        })
        .expect("proposal stored");
    assert!(stored, "a fresh proposal row");
}

// A primary-seed `valid` row with `allocatable` on every weekday from `from` to `to`.
fn put_span(st: &Store, from: NaiveDate, to: NaiveDate, allocatable: &str) {
    for session in weekdays(from, to) {
        put(st, session, 1, "valid", allocatable);
    }
}

// The base rows (02-26 to 03-08) with `allocatable`.
fn base(allocatable: &str) -> Store {
    let st = store();
    put_span(&st, date(2024, 2, 26), date(2024, 3, 8), allocatable);
    st
}

fn run(st: &Store) -> Result<AgentReturns, ValidateError> {
    agent_returns(st, &agent_config("2024-01-31"), AGENT)
}

fn worst(a: &[f64], b: &[f64]) -> f64 {
    a.iter()
        .zip(b)
        .map(|(x, y)| (x - y).abs())
        .fold(0.0_f64, f64::max)
}

// R-1055 (1): the set in force changes at the row dated on or before the session.
#[test]
fn empty_set_holds_no_position_until_a_later_row_with_ids() {
    let st = store();
    put_span(&st, date(2024, 2, 26), date(2024, 3, 1), "[]");
    put_span(&st, date(2024, 3, 4), date(2024, 3, 8), BH);
    let got = run(&st).expect("series");
    assert_eq!(got.static_blend.len(), 9);
    assert_eq!(got.static_blend[..4], [0.0; 4]);
    assert!(
        got.static_blend[4].abs() > TOLERANCE,
        "{:?}",
        got.static_blend
    );
}

// R-1055 (2): a row of any status gives the set in force.
#[test]
fn an_invalid_row_still_gives_the_allocatable_set() {
    let st = store();
    put_span(&st, date(2024, 2, 26), date(2024, 3, 1), "[]");
    put(&st, date(2024, 3, 4), 1, "invalid", BH);
    put(&st, date(2024, 3, 8), 1, "valid", BH);
    let got = run(&st).expect("series");
    assert_eq!(got.static_blend.len(), 9);
    assert!(
        got.static_blend[4].abs() > TOLERANCE,
        "{:?}",
        got.static_blend
    );
}

// R-1055 (3): a session between rows uses the row in force, not a later one.
#[test]
fn sessions_without_a_row_use_the_row_in_force() {
    let st = store();
    put(&st, date(2024, 2, 26), 1, "valid", BH);
    put(&st, date(2024, 3, 8), 1, "valid", BH);
    let got = run(&st).expect("series");
    assert_eq!(got.static_blend.len(), 9);
    assert!(got.benchmark.iter().any(|r| r.abs() > TOLERANCE));
    let w = worst(&got.static_blend, &got.benchmark);
    assert!(w <= TOLERANCE, "largest difference {w}");
}

// R-1055 (4): only the primary seed gives a set.
#[test]
fn a_set_of_another_seed_gives_no_position() {
    let st = base("[]");
    for session in weekdays(date(2024, 2, 26), date(2024, 3, 8)) {
        put(&st, session, 2, "valid", BH);
    }
    let got = run(&st).expect("series");
    assert_eq!(got.static_blend, vec![0.0; 9]);
    assert!(got.benchmark.iter().any(|r| r.abs() > TOLERANCE));
}

// R-1055 (5): an ID twice is held once.
#[test]
fn a_repeated_id_gives_the_benchmark_series() {
    let got = run(&base(r#"["bh-volscaled-v1","bh-volscaled-v1"]"#)).expect("series");
    assert_eq!(got.static_blend.len(), 9);
    assert!(got.benchmark.iter().any(|r| r.abs() > TOLERANCE));
    let w = worst(&got.static_blend, &got.benchmark);
    assert!(w <= TOLERANCE, "largest difference {w}");
}

// R-1055 (6): a refused ID fails the call and the text names it.
#[test]
fn an_unknown_allocatable_id_fails_with_the_quoted_id() {
    let err = run(&base(r#"["nope-v1"]"#)).expect_err("a refused ID");
    let text = err.to_string();
    assert!(text.ends_with(r#"unknown strategy "nope-v1""#), "{text}");
}

// R-1055 (7): a set that is not a JSON array of IDs fails as Invalid.
#[test]
fn an_unreadable_allocatable_set_fails_as_invalid() {
    for text in [r#"{"a":1}"#, "not json"] {
        let err = run(&base(text)).expect_err("an unreadable set");
        assert!(matches!(err, ValidateError::Invalid(_)), "{text}: {err}");
    }
}
