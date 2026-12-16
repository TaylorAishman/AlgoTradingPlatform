//! The scored calendar sessions of `evaluate_agent` (R-1049).

mod common;

use common::agent::{agent_config, put, put_range, seeded_store, AGENT};
use common::{date, store};
use pt_store::db::Store;
use pt_validate::agent_eval::{evaluate_agent, AgentEval};
use pt_validate::error::ValidateError;
fn base() -> AgentEval {
    evaluate_agent(&seeded_store(), &agent_config("2024-01-31"), AGENT).unwrap()
}

// R-1049 (1): the base rows.
#[test]
fn base_rows_count_nine_proposals_of_nine_sessions() {
    let eval = base();
    assert_eq!(eval.scored_sessions, 9);
    assert_eq!(eval.proposals, 9);
    assert_eq!(eval.invalid, 0);
    assert_eq!(eval.errors, 0);
    assert_eq!(eval.first_session, date(2024, 2, 26));
}

// R-1049 (2): sessions without a row up to the last row are scored.
#[test]
fn sessions_between_the_rows_are_scored_without_a_proposal() {
    let st = store();
    for d in [date(2024, 2, 26), date(2024, 2, 27), date(2024, 3, 1)] {
        put(&st, AGENT, d, 1, "valid");
    }
    let eval = evaluate_agent(&st, &agent_config("2024-01-31"), AGENT).unwrap();
    assert_eq!(eval.scored_sessions, 4);
    assert_eq!(eval.proposals, 2);
}

// R-1049 (3): a row of seed 2 after the last primary row does not extend the range.
#[test]
fn secondary_seed_row_after_the_last_primary_row_is_not_scored() {
    let st = store();
    for d in [date(2024, 2, 26), date(2024, 2, 27), date(2024, 3, 1)] {
        put(&st, AGENT, d, 1, "valid");
    }
    put(&st, AGENT, date(2024, 3, 11), 2, "valid");
    let eval = evaluate_agent(&st, &agent_config("2024-01-31"), AGENT).unwrap();
    assert_eq!(eval.scored_sessions, 4);
    assert_eq!(eval.proposals, 2);
}

// R-1049 (4): an earlier row of seed 2 sets first_session and the start.
#[test]
fn earlier_secondary_seed_row_sets_the_first_session() {
    let st = seeded_store();
    put(&st, AGENT, date(2024, 2, 23), 2, "invalid");
    let eval = evaluate_agent(&st, &agent_config("2024-01-31"), AGENT).unwrap();
    assert_eq!(eval.first_session, date(2024, 2, 23));
    assert_eq!(eval.scored_sessions, 10);
    assert_eq!(eval.proposals, 10);
}

// R-1049 (5): the three statuses are counted; a session without a row is scored, not a proposal.
#[test]
fn statuses_are_counted_and_a_missing_row_is_scored() {
    let st = store();
    put(&st, AGENT, date(2024, 2, 26), 1, "valid");
    put(&st, AGENT, date(2024, 2, 27), 1, "invalid");
    put(&st, AGENT, date(2024, 2, 28), 1, "error");
    put(&st, AGENT, date(2024, 3, 1), 1, "valid");
    let eval = evaluate_agent(&st, &agent_config("2024-01-31"), AGENT).unwrap();
    assert_eq!(eval.scored_sessions, 4);
    assert_eq!(eval.proposals, 3);
    assert_eq!(eval.invalid, 1);
    assert_eq!(eval.errors, 1);
}

// R-1049 (6): rows of seed 2 only score nothing and leave every statistic None.
#[test]
fn rows_of_the_secondary_seed_only_score_nothing() {
    let st2 = store();
    for d in [
        (2, 26),
        (2, 27),
        (2, 28),
        (2, 29),
        (3, 1),
        (3, 4),
        (3, 5),
        (3, 6),
        (3, 7),
        (3, 8),
    ] {
        put(&st2, AGENT, date(2024, d.0, d.1), 2, "valid");
    }
    let eval = evaluate_agent(&st2, &agent_config("2024-01-31"), AGENT).unwrap();
    assert_eq!(eval.first_session, date(2024, 2, 26));
    assert_eq!(eval.scored_sessions, 0);
    assert_eq!(eval.proposals, 0);
    assert_eq!(eval.invalid, 0);
    assert_eq!(eval.errors, 0);
    assert_eq!(eval.sharpe, None);
    assert_eq!(eval.vs_static_blend, None);
    assert_eq!(eval.vs_benchmark, None);
    assert_eq!(eval.seed_l1_mean, None);
}

// R-1049 (7): an unset cutoff starts at the first session.
#[test]
fn unset_cutoff_starts_at_the_first_session() {
    let mut cfg = agent_config("2024-01-31");
    cfg.model.training_cutoff = None;
    let eval = evaluate_agent(&seeded_store(), &cfg, AGENT).unwrap();
    assert_eq!(eval.first_session, date(2024, 2, 26));
    assert_eq!(eval.scored_sessions, 9);
    assert_eq!(eval.proposals, 9);
}

// R-1049 (8): a row on a Saturday is no session.
#[test]
fn row_on_a_non_session_day_is_not_scored() {
    let st = seeded_store();
    put(&st, AGENT, date(2024, 3, 9), 1, "valid");
    let eval = evaluate_agent(&st, &agent_config("2024-01-31"), AGENT).unwrap();
    assert_eq!(eval.scored_sessions, 9);
    assert_eq!(eval.proposals, 9);
}

// R-1049 (9): rows of another agent ID change nothing.
#[test]
fn rows_of_another_agent_do_not_change_the_scored_range() {
    let st = seeded_store();
    put_range(&st, "other-agent", date(2024, 2, 19), date(2024, 3, 15));
    let eval = evaluate_agent(&st, &agent_config("2024-01-31"), AGENT).unwrap();
    assert_eq!(eval.first_session, date(2024, 2, 26));
    assert_eq!(eval.scored_sessions, 9);
    assert_eq!(eval.proposals, 9);
}

// R-1049 (10): no stored calendar with a row is a store error; without a row it is Invalid.
#[test]
fn store_without_a_calendar_is_a_store_error_with_a_row() {
    let st = Store::open_in_memory().unwrap();
    put(&st, AGENT, date(2024, 2, 26), 1, "valid");
    let result = evaluate_agent(&st, &agent_config("2024-01-31"), AGENT);
    assert!(matches!(result, Err(ValidateError::Store(_))), "{result:?}");
}

#[test]
fn store_without_a_calendar_or_a_row_is_invalid() {
    let st = Store::open_in_memory().unwrap();
    let result = evaluate_agent(&st, &agent_config("2024-01-31"), AGENT);
    assert!(
        matches!(result, Err(ValidateError::Invalid(_))),
        "{result:?}"
    );
}
