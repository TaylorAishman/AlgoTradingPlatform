//! The dispersion across seeds of `evaluate_agent` (R-851, D-351, Arch 6.12 "Seed dispersion").

mod common;

use chrono::NaiveDate;
use common::agent::{agent_config, put, put_range, seeded_store, AGENT, ALL_BIH, PRIMARY_SEED};
use common::{date, fetched_at, store};
use pt_store::agent::NewProposal;
use pt_store::db::Store;
use pt_validate::agent_eval::evaluate_agent;

/// Tolerance of the distances: sums of a few decimal fractions, exact to rounding (R-851 states 2.0, 0, 1.0).
const L1_TOL: f64 = 1e-12;

const ALL_CASH: &str = r#"{"allocation":{"bh-volscaled-v1":"0","tsmom-v1":"0"},"cash":"1"}"#;
const MIXED: &str = r#"{"allocation":{"bh-volscaled-v1":"0.75","tsmom-v1":"0.25"},"cash":"0"}"#;
const HASH: &str = "0000000000000000000000000000000000000000000000000000000000000000";

/// A proposal of `seed` on `session` with the given status and allocation.
fn put_alloc(st: &Store, session: NaiveDate, seed: i64, status: &str, alloc: &str) {
    let valid = status == "valid";
    let stored = st
        .put_proposal(&NewProposal {
            agent_id: AGENT,
            session,
            seed,
            bundle_sha256: HASH,
            status,
            reason: if valid { None } else { Some("not_json") },
            allocation_json: valid.then_some(alloc),
            allocatable_json: r#"["bh-volscaled-v1","tsmom-v1"]"#,
            created_at: fetched_at(),
        })
        .expect("proposal stored");
    assert!(stored, "a fresh proposal row");
}

// R-851 example: all cash vs ALL_BIH is 2.0, ALL_BIH vs ALL_BIH is 0; mean 1.0, seven sessions missing.
#[test]
fn two_valid_seed_two_sessions_give_the_mean_and_count_the_rest_missing() {
    let st = seeded_store();
    put_alloc(&st, date(2024, 2, 27), 2, "valid", ALL_CASH);
    put_alloc(&st, date(2024, 2, 28), 2, "valid", ALL_BIH);
    let eval = evaluate_agent(&st, &agent_config("2024-01-31"), AGENT).unwrap();
    assert_eq!(eval.scored_sessions, 9);
    let mean = eval.seed_l1_mean.expect("two sessions are defined");
    assert!((mean - 1.0).abs() < L1_TOL, "{mean}");
    assert_eq!(eval.seed_missing, 7);
}

// R-851: equal seeds give a distance of 0, which is a defined value and not a missing one.
#[test]
fn equal_seeds_give_a_zero_distance() {
    let st = seeded_store();
    put_alloc(&st, date(2024, 2, 27), 2, "valid", ALL_BIH);
    let eval = evaluate_agent(&st, &agent_config("2024-01-31"), AGENT).unwrap();
    let mean = eval.seed_l1_mean.expect("one session is defined");
    assert!(mean.abs() < L1_TOL, "{mean}");
    assert_eq!(eval.seed_missing, 8);
}

// R-851 "base rows alone": only the primary seed is valid, so the mean is None and nine are missing.
#[test]
fn only_the_primary_seed_leaves_the_mean_none_and_every_session_missing() {
    let eval = evaluate_agent(&seeded_store(), &agent_config("2024-01-31"), AGENT).unwrap();
    assert_eq!(eval.scored_sessions, 9);
    assert_eq!(eval.seed_l1_mean, None);
    assert_eq!(eval.seed_missing, 9);
}

// R-851: the distance sums the absolute differences over the strategy fractions and the cash.
#[test]
fn a_partial_difference_sums_the_absolute_fraction_differences() {
    let st = seeded_store();
    put_alloc(&st, date(2024, 3, 1), 2, "valid", MIXED);
    let eval = evaluate_agent(&st, &agent_config("2024-01-31"), AGENT).unwrap();
    let mean = eval.seed_l1_mean.expect("one session is defined");
    assert!((mean - 0.5).abs() < L1_TOL, "{mean}");
    assert_eq!(eval.seed_missing, 8);
}

// R-851: an invalid or error row of another seed is not valid, so the session is missing.
#[test]
fn a_non_valid_other_seed_row_leaves_the_session_missing() {
    let st = seeded_store();
    put_alloc(&st, date(2024, 2, 27), 2, "invalid", "");
    put_alloc(&st, date(2024, 2, 28), 2, "error", "");
    let eval = evaluate_agent(&st, &agent_config("2024-01-31"), AGENT).unwrap();
    assert_eq!(eval.seed_l1_mean, None);
    assert_eq!(eval.seed_missing, 9);
}

// R-851 (Revision 23): with two other valid seeds the distance is the mean of their distances.
#[test]
fn two_other_valid_seeds_are_averaged_per_session() {
    let st = seeded_store();
    let day = date(2024, 2, 27);
    put_alloc(&st, day, 2, "valid", ALL_CASH);
    put_alloc(&st, day, 3, "valid", ALL_BIH);
    let mut cfg = agent_config("2024-01-31");
    cfg.model.seeds = vec![1, 2, 3];
    let eval = evaluate_agent(&st, &cfg, AGENT).unwrap();
    let mean = eval.seed_l1_mean.expect("one session is defined");
    assert!((mean - 1.0).abs() < L1_TOL, "{mean}");
    assert_eq!(eval.seed_missing, 8);
}

// R-851 (Revision 23): a scored session whose primary-seed row is invalid is missing, whatever seed 2 holds.
#[test]
fn an_invalid_primary_row_makes_the_session_missing() {
    let st = store();
    put(&st, AGENT, date(2024, 2, 26), PRIMARY_SEED, "valid");
    put(&st, AGENT, date(2024, 2, 27), PRIMARY_SEED, "invalid");
    put_range(&st, AGENT, date(2024, 2, 28), date(2024, 2, 29));
    put_alloc(&st, date(2024, 2, 27), 2, "valid", ALL_CASH);
    let eval = evaluate_agent(&st, &agent_config("2024-01-31"), AGENT).unwrap();
    assert_eq!(eval.scored_sessions, 3);
    assert_eq!(eval.seed_l1_mean, None);
    assert_eq!(eval.seed_missing, 3);
}

// R-851 (Revision 23): a scored session without a primary-seed row is missing, even with a valid seed 2 row.
#[test]
fn a_session_without_a_primary_row_is_missing() {
    let st = store();
    put(&st, AGENT, date(2024, 2, 26), PRIMARY_SEED, "valid");
    put(&st, AGENT, date(2024, 2, 28), PRIMARY_SEED, "valid");
    put_alloc(&st, date(2024, 2, 27), 2, "valid", ALL_CASH);
    let eval = evaluate_agent(&st, &agent_config("2024-01-31"), AGENT).unwrap();
    assert_eq!(eval.scored_sessions, 2);
    assert_eq!(eval.seed_l1_mean, None);
    assert_eq!(eval.seed_missing, 2);
}
