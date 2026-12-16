//! The token and latency totals of `evaluate_agent` (R-854, D-155, S154-X08, Arch 6.12).

mod common;

use chrono::NaiveDate;
use common::agent::{agent_config, seeded_store, AGENT};
use common::{date, fetched_at};
use pt_store::agent::NewModelCall;
use pt_store::db::Store;
use pt_validate::agent_eval::evaluate_agent;

const HASH: &str = "0000000000000000000000000000000000000000000000000000000000000000";

/// Logs one `ok` model call of `agent` with the given counts and latency.
fn log(st: &Store, agent: &str, session: NaiveDate, seed: i64, counts: (u32, u32), latency: u64) {
    st.log_model_call(&NewModelCall {
        agent_id: agent,
        session,
        seed,
        turn: 0,
        bundle_sha256: HASH,
        prompt_sha256: HASH,
        request_json: "{}",
        response_json: Some("{}"),
        status: "ok",
        prompt_tokens: counts.0,
        completion_tokens: counts.1,
        latency_ms: latency,
        created_at: fetched_at(),
    })
    .expect("model call logged");
}

// R-854 example: rows of 100 and 50 prompt tokens, 10 and 5 completion tokens, 200 and 300 ms.
#[test]
fn two_calls_are_totalled_with_the_latency_total_and_maximum() {
    let st = seeded_store();
    log(&st, AGENT, date(2024, 2, 26), 1, (100, 10), 200);
    log(&st, AGENT, date(2024, 2, 27), 1, (50, 5), 300);
    let eval = evaluate_agent(&st, &agent_config("2024-01-31"), AGENT).unwrap();
    assert_eq!(eval.prompt_tokens, 150);
    assert_eq!(eval.completion_tokens, 15);
    assert_eq!(eval.latency_ms_total, 500);
    assert_eq!(eval.latency_ms_max, 300);
    assert_eq!(eval.model_calls, 2);
}

// R-854: the maximum is the largest latency, not the last row's.
#[test]
fn the_latency_maximum_is_the_largest_whatever_the_row_order() {
    let st = seeded_store();
    log(&st, AGENT, date(2024, 2, 26), 1, (1, 1), 700);
    log(&st, AGENT, date(2024, 2, 27), 2, (2, 2), 20);
    log(&st, AGENT, date(2024, 2, 28), 1, (4, 4), 5);
    let eval = evaluate_agent(&st, &agent_config("2024-01-31"), AGENT).unwrap();
    assert_eq!(eval.prompt_tokens, 7);
    assert_eq!(eval.completion_tokens, 7);
    assert_eq!(eval.latency_ms_total, 725);
    assert_eq!(eval.latency_ms_max, 700);
    assert_eq!(eval.model_calls, 3);
}

// R-854 negative case: an agent with no logged call totals 0 everywhere.
#[test]
fn no_logged_call_gives_zero_totals() {
    let eval = evaluate_agent(&seeded_store(), &agent_config("2024-01-31"), AGENT).unwrap();
    assert_eq!(eval.prompt_tokens, 0);
    assert_eq!(eval.completion_tokens, 0);
    assert_eq!(eval.latency_ms_total, 0);
    assert_eq!(eval.latency_ms_max, 0);
    assert_eq!(eval.model_calls, 0);
}

// R-854: a call of another agent is not totalled.
#[test]
fn a_call_of_another_agent_is_not_counted() {
    let st = seeded_store();
    log(&st, AGENT, date(2024, 2, 26), 1, (100, 10), 200);
    log(&st, "other-agent", date(2024, 2, 26), 1, (900, 90), 9000);
    let eval = evaluate_agent(&st, &agent_config("2024-01-31"), AGENT).unwrap();
    assert_eq!(eval.prompt_tokens, 100);
    assert_eq!(eval.completion_tokens, 10);
    assert_eq!(eval.latency_ms_total, 200);
    assert_eq!(eval.latency_ms_max, 200);
    assert_eq!(eval.model_calls, 1);
}

// R-854: a latency above u32::MAX is summed without wrapping (the totals are u64).
#[test]
fn large_latencies_sum_in_sixty_four_bits() {
    let st = seeded_store();
    let big = u64::from(u32::MAX);
    log(&st, AGENT, date(2024, 2, 26), 1, (u32::MAX, u32::MAX), big);
    log(&st, AGENT, date(2024, 2, 27), 1, (u32::MAX, 1), big);
    let eval = evaluate_agent(&st, &agent_config("2024-01-31"), AGENT).unwrap();
    assert_eq!(eval.prompt_tokens, 2 * u64::from(u32::MAX));
    assert_eq!(eval.completion_tokens, u64::from(u32::MAX) + 1);
    assert_eq!(eval.latency_ms_total, 2 * big);
    assert_eq!(eval.latency_ms_max, big);
}
