//! The evaluation with no scored session (R-1061; D-366, D-352): the checks of the
//! inputs run, the counts and the absent statistics are returned, and the
//! strategies of `agent_returns` are not built. Test-only pins.

mod common;

use chrono::{Datelike, Weekday};
use common::agent::{agent_config, seeded_store, AGENT, PRIMARY_SEED};
use common::{date, fetched_at, store};
use pt_store::agent::NewProposal;
use pt_store::db::Store;
use pt_validate::agent_eval::{agent_returns, evaluate_agent};
use pt_validate::error::ValidateError;

const BUNDLE: &str = "0000000000000000000000000000000000000000000000000000000000000000";

/// Valid rows on every weekday of 2024-02-26 to 2024-03-08 whose allocatable text is no JSON.
fn unreadable_sets() -> Store {
    let st = store();
    let days = date(2024, 2, 26)
        .iter_days()
        .take_while(|d| *d <= date(2024, 3, 8))
        .filter(|d| !matches!(d.weekday(), Weekday::Sat | Weekday::Sun));
    for d in days {
        let stored = st
            .put_proposal(&NewProposal {
                agent_id: AGENT,
                session: d,
                seed: PRIMARY_SEED,
                bundle_sha256: BUNDLE,
                status: "valid",
                reason: None,
                allocation_json: Some(common::agent::ALL_BIH),
                allocatable_json: "not json",
                created_at: fetched_at(),
            })
            .expect("proposal stored");
        assert!(stored, "a fresh proposal row");
    }
    st
}

// R-1061 (1): the cutoff on the last row leaves no scored session; the counts are 0 and
// every statistic is absent, although the unreadable sets would fail `agent_returns`.
#[test]
fn no_scored_session_returns_zero_counts_and_absent_statistics() {
    let st = unreadable_sets();
    let cfg = agent_config("2024-03-08");
    let eval = evaluate_agent(&st, &cfg, AGENT).expect("evaluate_agent returns Ok");
    assert_eq!(eval.agent_id, AGENT);
    assert_eq!(eval.first_session, date(2024, 2, 26));
    assert_eq!(eval.scored_sessions, 0);
    assert_eq!(eval.proposals, 0);
    assert_eq!(eval.invalid, 0);
    assert_eq!(eval.errors, 0);
    assert_eq!(eval.seed_missing, 0);
    assert_eq!(eval.sharpe, None);
    assert_eq!(eval.vs_benchmark, None);
    assert_eq!(eval.vs_static_blend, None);
    assert_eq!(eval.seed_l1_mean, None);
}

// R-1061 (1): `agent_returns` on the same inputs reads the sets and refuses them.
#[test]
fn agent_returns_refuses_the_unreadable_sets_the_empty_evaluation_skips() {
    let st = unreadable_sets();
    let cfg = agent_config("2024-03-08");
    let err = agent_returns(&st, &cfg, AGENT).expect_err("agent_returns refuses");
    assert!(matches!(err, ValidateError::Invalid(_)), "{err:?}");
}

// R-1061 (2): with the cutoff before the rows the same sets are scored and refused.
#[test]
fn scored_unreadable_sets_are_refused_by_evaluate_agent() {
    let st = unreadable_sets();
    let cfg = agent_config("2024-01-31");
    let err = evaluate_agent(&st, &cfg, AGENT).expect_err("evaluate_agent refuses");
    assert!(matches!(err, ValidateError::Invalid(_)), "{err:?}");
}

// R-1061 (3): the symbol check runs although no session is scored; the first failing
// check is returned.
#[test]
fn lower_case_symbol_is_refused_with_no_scored_session() {
    let mut cfg = agent_config("2024-03-08");
    cfg.universe[2].symbol = "s3".to_string();
    let err = evaluate_agent(&seeded_store(), &cfg, AGENT).expect_err("evaluate_agent refuses");
    assert!(matches!(err, ValidateError::Invalid(_)), "{err:?}");
    let text = err.to_string();
    assert!(
        text.starts_with("invalid validation input: symbol \"s3\": "),
        "{text}"
    );
}
