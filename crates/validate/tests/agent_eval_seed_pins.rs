//! The seed dispersion of `evaluate_agent` (R-1062, R-1063, R-1064; D-366, Arch 6.12 "Seed
//! dispersion"). Test-only pins of the behaviour as built.

mod common;

use chrono::NaiveDate;
use common::agent::{agent_config, put, put_range, seeded_store, AGENT, ALL_BIH, PRIMARY_SEED};
use common::{date, fetched_at, store};
use pt_store::agent::NewProposal;
use pt_store::db::Store;
use pt_validate::agent_eval::{agent_returns, evaluate_agent};
use pt_validate::error::ValidateError;

/// Tolerance of the means: sums of a few decimal fractions, exact to rounding; R-1062 to R-1064 state 1e-12.
const L1_TOL: f64 = 1e-12;

const ALL_CASH: &str = r#"{"allocation":{"bh-volscaled-v1":"0","tsmom-v1":"0"},"cash":"1"}"#;
const HALVES: &str = r#"{"allocation":{"bh-volscaled-v1":"0.5","sma10-v1":"0.5"},"cash":"0"}"#;
const HASH: &str = "0000000000000000000000000000000000000000000000000000000000000000";

/// A `valid` proposal of `seed` on `session` with the given allocation text (None is NULL).
fn put_alloc(st: &Store, session: NaiveDate, seed: i64, alloc: Option<&str>) {
    let stored = st
        .put_proposal(&NewProposal {
            agent_id: AGENT,
            session,
            seed,
            bundle_sha256: HASH,
            status: "valid",
            reason: None,
            allocation_json: alloc,
            allocatable_json: r#"["bh-volscaled-v1","tsmom-v1"]"#,
            created_at: fetched_at(),
        })
        .expect("proposal stored");
    assert!(stored, "a fresh proposal row");
}

fn assert_mean(mean: Option<f64>, want: f64) {
    let mean = mean.expect("the mean is defined");
    assert!((mean - want).abs() < L1_TOL, "{mean} vs {want}");
}

/// Valid primary rows on every weekday of the fixture but 2024-02-27.
fn all_but_the_27th() -> Store {
    let st = store();
    put_range(&st, AGENT, date(2024, 2, 26), date(2024, 2, 26));
    put_range(&st, AGENT, date(2024, 2, 28), date(2024, 3, 8));
    st
}

// R-1062 (1): a seed that model.seeds does not list still counts.
#[test]
fn a_seed_outside_model_seeds_is_compared() {
    let st = seeded_store();
    put_alloc(&st, date(2024, 2, 27), 3, Some(ALL_CASH));
    let eval = evaluate_agent(&st, &agent_config("2024-01-31"), AGENT).unwrap();
    assert_mean(eval.seed_l1_mean, 2.0);
    assert_eq!(eval.seed_missing, 8);
}

// R-1062 (2): model.seeds of one seed does not hide the stored rows of seed 2.
#[test]
fn model_seeds_of_one_seed_still_compares_stored_rows() {
    let st = seeded_store();
    put_alloc(&st, date(2024, 2, 27), 2, Some(ALL_CASH));
    let mut cfg = agent_config("2024-01-31");
    cfg.model.seeds = vec![1];
    let eval = evaluate_agent(&st, &cfg, AGENT).unwrap();
    assert_mean(eval.seed_l1_mean, 2.0);
    assert_eq!(eval.seed_missing, 8);
}

// R-1062 (3): a listed seed with no rows gives no dispersion.
#[test]
fn listed_seeds_without_rows_leave_the_mean_none() {
    let mut cfg = agent_config("2024-01-31");
    cfg.model.seeds = vec![1, 2, 3];
    let eval = evaluate_agent(&seeded_store(), &cfg, AGENT).unwrap();
    assert_eq!(eval.seed_l1_mean, None);
    assert_eq!(eval.seed_missing, 9);
}

// R-1063 (1): a NULL allocation of another seed is Invalid; agent_returns does not read it.
#[test]
fn a_null_other_seed_allocation_is_invalid_but_agent_returns_is_ok() {
    let st = seeded_store();
    put_alloc(&st, date(2024, 2, 27), 2, None);
    let cfg = agent_config("2024-01-31");
    let err = evaluate_agent(&st, &cfg, AGENT).expect_err("a NULL allocation is refused");
    assert!(matches!(err, ValidateError::Invalid(_)), "{err:?}");
    let returns = agent_returns(&st, &cfg, AGENT).expect("agent_returns reads no seed 2");
    assert_eq!(returns.dates.len(), 9);
}

// R-1063 (2): an allocation that is not JSON is Invalid.
#[test]
fn an_unreadable_other_seed_allocation_is_invalid() {
    let st = seeded_store();
    put_alloc(&st, date(2024, 2, 27), 2, Some("not json"));
    let err = evaluate_agent(&st, &agent_config("2024-01-31"), AGENT).expect_err("refused");
    assert!(matches!(err, ValidateError::Invalid(_)), "{err:?}");
}

// R-1063 (3): no allocation is read on a session whose primary row is not valid.
#[test]
fn a_bad_other_seed_row_on_an_invalid_primary_session_is_not_read() {
    let st = all_but_the_27th();
    put(&st, AGENT, date(2024, 2, 27), PRIMARY_SEED, "invalid");
    put_alloc(&st, date(2024, 2, 27), 2, None);
    let eval = evaluate_agent(&st, &agent_config("2024-01-31"), AGENT).expect("Ok");
    assert_eq!(eval.scored_sessions, 9);
    assert_eq!(eval.seed_l1_mean, None);
    assert_eq!(eval.seed_missing, 9);
}

// R-1063 (4): a row after the last primary row is on no scored session and is not read.
#[test]
fn a_bad_row_after_the_last_primary_row_is_not_read() {
    let st = seeded_store();
    put_alloc(&st, date(2024, 3, 11), 2, None);
    let eval = evaluate_agent(&st, &agent_config("2024-01-31"), AGENT).expect("Ok");
    assert_eq!(eval.scored_sessions, 9);
    assert_eq!(eval.seed_missing, 9);
}

// R-1063 (5): a valid primary row with a NULL allocation is Invalid.
#[test]
fn a_null_primary_allocation_is_invalid() {
    let st = all_but_the_27th();
    put_alloc(&st, date(2024, 2, 27), PRIMARY_SEED, None);
    let err = evaluate_agent(&st, &agent_config("2024-01-31"), AGENT).expect_err("refused");
    assert!(matches!(err, ValidateError::Invalid(_)), "{err:?}");
}

// R-1064 (1): the distance runs over the union of the strategy IDs plus the cash.
#[test]
fn the_distance_covers_a_strategy_absent_on_one_side() {
    let st = seeded_store();
    put_alloc(&st, date(2024, 2, 27), 2, Some(HALVES));
    let eval = evaluate_agent(&st, &agent_config("2024-01-31"), AGENT).unwrap();
    assert_mean(eval.seed_l1_mean, 1.0);
    assert_eq!(eval.seed_missing, 8);
}

// R-1064 (2): two other seeds on a session are averaged first; the session then weighs once.
#[test]
fn the_mean_is_per_session_then_over_sessions() {
    let st = seeded_store();
    put_alloc(&st, date(2024, 2, 27), 2, Some(ALL_CASH));
    put_alloc(&st, date(2024, 2, 27), 3, Some(ALL_BIH));
    put_alloc(&st, date(2024, 2, 28), 2, Some(ALL_BIH));
    let eval = evaluate_agent(&st, &agent_config("2024-01-31"), AGENT).unwrap();
    assert_mean(eval.seed_l1_mean, 0.5);
    assert_eq!(eval.seed_missing, 7);
}

// R-1064 (3): the mean of 2, 0 and 0 is 2/3.
#[test]
fn the_mean_over_three_sessions_is_two_thirds() {
    let st = seeded_store();
    put_alloc(&st, date(2024, 2, 27), 2, Some(ALL_CASH));
    put_alloc(&st, date(2024, 2, 28), 2, Some(ALL_BIH));
    put_alloc(&st, date(2024, 2, 29), 2, Some(ALL_BIH));
    let eval = evaluate_agent(&st, &agent_config("2024-01-31"), AGENT).unwrap();
    assert_mean(eval.seed_l1_mean, 2.0 / 3.0);
    assert_eq!(eval.seed_missing, 6);
}
