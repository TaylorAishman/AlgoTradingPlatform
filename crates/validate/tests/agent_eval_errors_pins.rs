//! The errors of `evaluate_agent` and `agent_returns` and their order (R-1059; D-352, D-351).
//! Test-only pins: each case calls both functions with the same inputs.

mod common;

use common::agent::{agent_config, put, seeded_store, AGENT};
use common::date;
use pt_config::config::Config;
use pt_store::db::Store;
use pt_validate::agent_eval::{agent_returns, evaluate_agent};
use pt_validate::error::ValidateError;

fn errors_of(store: &Store, cfg: &Config) -> [ValidateError; 2] {
    let eval = evaluate_agent(store, cfg, AGENT).expect_err("evaluate_agent refuses");
    let returns = agent_returns(store, cfg, AGENT).expect_err("agent_returns refuses");
    [eval, returns]
}

fn assert_invalid_text(errors: [ValidateError; 2], prefix: &str) {
    for err in errors {
        assert!(matches!(err, ValidateError::Invalid(_)), "{err:?}");
        let text = err.to_string();
        assert!(text.starts_with(prefix), "{text}");
    }
}

// R-1059 (a): no stored session and a row of seed 2 only is a store error.
#[test]
fn no_stored_session_with_a_secondary_seed_row_is_a_store_error() {
    let st = Store::open_in_memory().unwrap();
    put(&st, AGENT, date(2024, 2, 26), 2, "valid");
    let cfg = agent_config("2024-01-31");
    for err in errors_of(&st, &cfg) {
        assert!(matches!(err, ValidateError::Store(_)), "{err:?}");
    }
}

// R-1059 (b): a lower-case universe symbol is refused with the quoted symbol.
#[test]
fn lower_case_universe_symbol_is_refused() {
    let mut cfg = agent_config("2024-01-31");
    cfg.universe[2].symbol = "s3".to_string();
    assert_invalid_text(
        errors_of(&seeded_store(), &cfg),
        "invalid validation input: symbol \"s3\": ",
    );
}

// R-1059 (b): of two refused universe symbols the first in config order is named.
#[test]
fn first_refused_universe_symbol_in_config_order_is_named() {
    let mut cfg = agent_config("2024-01-31");
    cfg.universe[1].symbol = "s2".to_string();
    cfg.universe[3].symbol = "s4".to_string();
    assert_invalid_text(
        errors_of(&seeded_store(), &cfg),
        "invalid validation input: symbol \"s2\": ",
    );
}

// R-1059 (c): a lower-case risk-free symbol is refused with the quoted symbol.
#[test]
fn lower_case_risk_free_symbol_is_refused() {
    let mut cfg = agent_config("2024-01-31");
    cfg.strategy.risk_free_symbol = "bil".to_string();
    assert_invalid_text(
        errors_of(&seeded_store(), &cfg),
        "invalid validation input: symbol \"bil\": ",
    );
}

// R-1059 (d): the calendar is read before the symbols, so a store error comes first.
#[test]
fn missing_calendar_is_reported_before_a_refused_symbol() {
    let st = Store::open_in_memory().unwrap();
    put(&st, AGENT, date(2024, 2, 26), 1, "valid");
    let mut cfg = agent_config("2024-01-31");
    cfg.universe[0].symbol = "s1".to_string();
    for err in errors_of(&st, &cfg) {
        assert!(matches!(err, ValidateError::Store(_)), "{err:?}");
    }
}
