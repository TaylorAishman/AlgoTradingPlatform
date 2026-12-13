//! R-952: a proposal value is judged on the value read and held normalised (D-256, Q-R18, S154-X27).

use pt_agent::error::AgentError;
use pt_agent::proposal::{from_json, parse, to_json};
use std::collections::BTreeSet;

fn allocatable() -> BTreeSet<String> {
    ["tsmom-v1", "bh-volscaled-v1"]
        .iter()
        .map(|s| (*s).to_string())
        .collect()
}

fn text(reply: &str) -> String {
    to_json(&parse(reply, &allocatable()).expect("a valid proposal"))
}

fn refusal(reply: &str) -> AgentError {
    parse(reply, &allocatable()).expect_err("a refusal")
}

const SIXTY: &str = r#"{"allocation":{"bh-volscaled-v1":"0","tsmom-v1":"0.6"},"cash":"0.4"}"#;
const ALL_TSMOM: &str = r#"{"allocation":{"bh-volscaled-v1":"0","tsmom-v1":"1"},"cash":"0"}"#;
const ONE_BP: &str =
    r#"{"allocation":{"bh-volscaled-v1":"0","tsmom-v1":"0.0001"},"cash":"0.9999"}"#;

#[test]
fn a_string_with_trailing_zeros_is_stored_normalised() {
    assert_eq!(
        text(r#"{"allocation":{"tsmom-v1":"0.60000"},"cash":"0.4"}"#),
        SIXTY
    );
}

#[test]
fn numbers_with_trailing_zeros_give_the_same_text() {
    assert_eq!(
        text(r#"{"allocation":{"tsmom-v1":0.60000},"cash":0.4}"#),
        SIXTY
    );
}

#[test]
fn zero_and_one_with_extra_places_and_negative_zero_are_stored_as_0_and_1() {
    let reply = r#"{"allocation":{"tsmom-v1":"1.0000","bh-volscaled-v1":"0.00000"},"cash":"-0.0"}"#;
    assert_eq!(text(reply), ALL_TSMOM);
}

#[test]
fn json_numbers_one_point_zero_and_negative_zero_are_stored_as_1_and_0() {
    assert_eq!(
        text(r#"{"allocation":{"tsmom-v1":1.0},"cash":0.0}"#),
        ALL_TSMOM
    );
    assert_eq!(
        text(r#"{"allocation":{"tsmom-v1":1},"cash":-0}"#),
        ALL_TSMOM
    );
}

#[test]
fn one_basis_point_is_accepted_in_every_spelling() {
    let plain = r#"{"allocation":{"tsmom-v1":"0.00010"},"cash":"0.9999"}"#;
    let exponent = r#"{"allocation":{"tsmom-v1":"1e-4"},"cash":"9999e-4"}"#;
    assert_eq!(text(plain), ONE_BP);
    assert_eq!(text(exponent), ONE_BP);
}

#[test]
fn a_value_that_needs_five_places_is_too_many_decimals() {
    for reply in [
        r#"{"allocation":{"tsmom-v1":"0.33333"},"cash":"0.66667"}"#,
        r#"{"allocation":{"tsmom-v1":"0.00001"},"cash":"0.99999"}"#,
        r#"{"allocation":{"tsmom-v1":1e-5},"cash":"0.99999"}"#,
    ] {
        assert_eq!(
            refusal(reply),
            AgentError::Proposal("too_many_decimals".to_string()),
            "{reply}"
        );
    }
}

#[test]
fn one_point_zero_zero_zero_zero_one_is_out_of_range() {
    let reply = r#"{"allocation":{"tsmom-v1":"1.00001"},"cash":"0"}"#;
    assert_eq!(
        refusal(reply),
        AgentError::Proposal("out_of_range".to_string())
    );
}

#[test]
fn from_json_normalises_and_orders_the_keys() {
    let stored = r#"{"allocation":{"zz":"0.60","aa":"0.4000"},"cash":"0.0"}"#;
    let a = from_json(stored).expect("a stored proposal");
    assert_eq!(
        to_json(&a),
        r#"{"allocation":{"aa":"0.4","zz":"0.6"},"cash":"0"}"#
    );
}

#[test]
fn three_replies_of_one_allocation_give_one_text() {
    let replies = [
        r#"{"allocation":{"tsmom-v1":"0.60000"},"cash":"0.4"}"#,
        r#"{"allocation":{"tsmom-v1":0.60000},"cash":0.4}"#,
        r#"{"allocation":{"tsmom-v1":"0.6","bh-volscaled-v1":"0.0"},"cash":"0.40"}"#,
    ];
    for reply in replies {
        assert_eq!(text(reply), SIXTY, "{reply}");
    }
}

#[test]
fn forty_decimal_places_of_zero_point_six_are_accepted() {
    let reply = format!(
        r#"{{"allocation":{{"tsmom-v1":"0.6{}"}},"cash":"0.4"}}"#,
        "0".repeat(39)
    );
    assert_eq!(text(&reply), SIXTY);
}
