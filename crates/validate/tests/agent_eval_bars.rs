//! The end of the scored sessions at a missing bar of the next session (R-1050).

mod common;

use chrono::NaiveDate;
use common::agent::{agent_config, put, put_range, AGENT};
use common::{date, store, store_with};
use pt_store::db::Store;
use pt_validate::agent_eval::{evaluate_agent, AgentEval};
use rust_decimal::Decimal;

fn base_rows(skip: &[(&str, NaiveDate)]) -> Store {
    let st = store_with(skip, Decimal::ONE);
    put_range(&st, AGENT, date(2024, 2, 26), date(2024, 3, 8));
    st
}

fn eval(st: &Store) -> AgentEval {
    evaluate_agent(st, &agent_config("2024-01-31"), AGENT).expect("the evaluation is Ok")
}

// R-1050 (1): a universe symbol lacks the bar of 03-07, so 03-06 is not scored.
#[test]
fn universe_bar_missing_on_a_next_session_ends_the_range_before_it() {
    let got = eval(&base_rows(&[("S3", date(2024, 3, 7))]));
    assert_eq!(got.scored_sessions, 6);
    assert_eq!(got.proposals, 6);
}

// R-1050 (2): the risk-free symbol lacks the bar of 03-07.
#[test]
fn risk_free_bar_missing_on_a_next_session_ends_the_range_before_it() {
    let got = eval(&base_rows(&[("BIL", date(2024, 3, 7))]));
    assert_eq!(got.scored_sessions, 6);
    assert_eq!(got.proposals, 6);
}

// R-1050 (3): the last stored session has no next session and is not scored.
#[test]
fn session_without_a_next_session_is_not_scored() {
    let st = store();
    put_range(&st, AGENT, date(2024, 12, 23), date(2024, 12, 31));
    let got = eval(&st);
    assert_eq!(got.scored_sessions, 5);
    assert_eq!(got.proposals, 5);
    assert_eq!(got.first_session, date(2024, 12, 23));
}

// R-1050 (4): the next session of the first candidate lacks a bar, nothing is scored.
#[test]
fn first_candidate_without_a_next_bar_scores_nothing() {
    let got = eval(&base_rows(&[("S1", date(2024, 2, 28))]));
    assert_eq!(got.scored_sessions, 0);
    assert_eq!(got.proposals, 0);
    assert_eq!(got.first_session, date(2024, 2, 26));
    assert_eq!(got.sharpe, None);
}

// R-1050 (5): a bar missing after the range changes nothing.
#[test]
fn bar_missing_after_the_range_keeps_every_session() {
    let got = eval(&base_rows(&[("S3", date(2024, 3, 12))]));
    assert_eq!(got.scored_sessions, 9);
    assert_eq!(got.proposals, 9);
}

// R-1050 (6): of two missing bars the earlier one ends the range.
#[test]
fn the_earlier_of_two_missing_bars_ends_the_range() {
    let got = eval(&base_rows(&[
        ("S3", date(2024, 3, 7)),
        ("S1", date(2024, 3, 5)),
    ]));
    assert_eq!(got.scored_sessions, 4);
    assert_eq!(got.proposals, 4);
}

// R-1050 (negative): a session whose next bar is present is scored; a stored session
// with a proposal never errors when a bar is missing.
#[test]
fn a_missing_bar_is_not_an_error_and_keeps_the_earlier_sessions() {
    let st = store_with(&[("S2", date(2024, 3, 1))], Decimal::ONE);
    put(&st, AGENT, date(2024, 2, 26), 1, "valid");
    put(&st, AGENT, date(2024, 3, 8), 1, "invalid");
    let got = eval(&st);
    assert_eq!(got.scored_sessions, 2);
    assert_eq!(got.proposals, 0);
    assert_eq!(got.invalid, 0);
}
