//! The scored sessions of `evaluate_agent` (R-848).

mod common;

use common::agent::{agent_config, put, put_range, seeded_store, AGENT};
use common::{date, store};
use pt_validate::agent_eval::evaluate_agent;
use pt_validate::error::ValidateError;

// R-848: cutoff 2024-01-31, proposals 02-26 to 03-08: scored 02-27 to 03-08, nine sessions.
#[test]
fn cutoff_before_the_first_proposal_scores_from_the_session_after_it() {
    let eval = evaluate_agent(&seeded_store(), &agent_config("2024-01-31"), AGENT).unwrap();
    assert_eq!(eval.agent_id, AGENT);
    assert_eq!(eval.first_session, date(2024, 2, 26));
    assert_eq!(eval.scored_sessions, 9);
}

// R-848: cutoff 2024-03-04 scores 03-05 to 03-08, four sessions.
#[test]
fn cutoff_inside_the_proposals_scores_from_the_session_after_it() {
    let eval = evaluate_agent(&seeded_store(), &agent_config("2024-03-04"), AGENT).unwrap();
    assert_eq!(eval.first_session, date(2024, 2, 26));
    assert_eq!(eval.scored_sessions, 4);
}

// R-848 "strictly after": a cutoff on the first proposal session gives the same nine sessions.
#[test]
fn cutoff_on_the_first_session_leaves_the_session_itself_unscored() {
    let eval = evaluate_agent(&seeded_store(), &agent_config("2024-02-26"), AGENT).unwrap();
    assert_eq!(eval.scored_sessions, 9);
}

// R-848 "strictly after": a cutoff on the last proposal session scores nothing.
#[test]
fn cutoff_on_the_last_session_scores_nothing() {
    let eval = evaluate_agent(&seeded_store(), &agent_config("2024-03-08"), AGENT).unwrap();
    assert_eq!(eval.scored_sessions, 0);
}

// R-848: with the cutoff after the last proposal, no session is scored and every statistic is None.
#[test]
fn cutoff_after_the_last_proposal_has_no_statistics() {
    let eval = evaluate_agent(&seeded_store(), &agent_config("2024-06-28"), AGENT).unwrap();
    assert_eq!(eval.first_session, date(2024, 2, 26));
    assert_eq!(eval.scored_sessions, 0);
    assert_eq!(eval.sharpe, None);
    assert_eq!(eval.vs_static_blend, None);
    assert_eq!(eval.vs_benchmark, None);
    assert_eq!(eval.seed_l1_mean, None);
}

// R-848: an agent without proposals is Invalid.
#[test]
fn agent_without_proposals_is_invalid() {
    let result = evaluate_agent(&store(), &agent_config("2024-01-31"), AGENT);
    assert!(
        matches!(result, Err(ValidateError::Invalid(_))),
        "{result:?}"
    );
}

// R-848: the proposals of another agent are not this agent's.
#[test]
fn proposals_of_another_agent_do_not_count() {
    let st = store();
    put_range(&st, "other-agent", date(2024, 2, 26), date(2024, 3, 8));
    let result = evaluate_agent(&st, &agent_config("2024-01-31"), AGENT);
    assert!(
        matches!(result, Err(ValidateError::Invalid(_))),
        "{result:?}"
    );
}

// R-848: the later of the cutoff and the first proposal session; a later first proposal wins.
#[test]
fn first_proposal_after_the_cutoff_sets_the_first_session() {
    let st = store();
    put_range(&st, AGENT, date(2024, 4, 1), date(2024, 4, 5));
    put(&st, AGENT, date(2024, 4, 8), 1, "valid");
    let eval = evaluate_agent(&st, &agent_config("2024-01-31"), AGENT).unwrap();
    assert_eq!(eval.first_session, date(2024, 4, 1));
    assert_eq!(eval.scored_sessions, 5);
}
