//! R-958: the exact `to_json` text, the `from_json` reading and the bare refusal reasons
//! (Arch 6.9 "Proposal, exact", D-259, D-157).

use pt_agent::error::AgentError;
use pt_agent::proposal::{from_json, parse, to_json};
use std::collections::BTreeSet;

fn ids(names: &[&str]) -> BTreeSet<String> {
    names.iter().map(|s| (*s).to_string()).collect()
}

fn refusal(text: &str) -> Result<(), AgentError> {
    from_json(text).map(|_| ())
}

fn refused(reason: &str) -> Result<(), AgentError> {
    Err(AgentError::Proposal(reason.to_string()))
}

#[test]
fn parse_of_a_spaced_reply_is_written_with_every_id_and_sorted_keys() {
    let text = r#" { "cash" : "0.4", "allocation" : { "tsmom-v1" : 0.6 } } "#;
    let a = parse(text, &ids(&["tsmom-v1", "bh-volscaled-v1"])).expect("valid");
    assert_eq!(
        to_json(&a),
        r#"{"allocation":{"bh-volscaled-v1":"0","tsmom-v1":"0.6"},"cash":"0.4"}"#
    );
}

#[test]
fn parse_of_an_empty_allocation_is_written_with_no_weight_and_cash_one() {
    let a = parse(r#"{"allocation":{},"cash":1}"#, &BTreeSet::new()).expect("valid");
    assert_eq!(to_json(&a), r#"{"allocation":{},"cash":"1"}"#);
}

#[test]
fn from_json_keeps_exactly_the_written_ids_and_writes_them_in_byte_order() {
    let a = from_json(r#" {"cash":"0","allocation":{"zz":"0.6","aa":"0.4"}} "#).expect("valid");
    let keys: Vec<&str> = a.weights.keys().map(String::as_str).collect();
    assert_eq!(keys, ["aa", "zz"]);
    assert_eq!(
        to_json(&a),
        r#"{"allocation":{"aa":"0.4","zz":"0.6"},"cash":"0"}"#
    );
}

#[test]
fn an_id_with_a_quote_and_a_backslash_round_trips_through_the_escaped_text() {
    let text = r#"{"allocation":{"a\"b\\c":"1"},"cash":"0"}"#;
    assert!(text.contains(r#"a\"b\\c"#), "the escapes are in the text");
    let a = from_json(text).expect("valid");
    let keys: Vec<&String> = a.weights.keys().collect();
    assert_eq!(keys, ["a\"b\\c"]);
    assert_eq!(keys[0].chars().count(), 5);
    assert_eq!(to_json(&a), text);
}

#[test]
fn from_json_refuses_with_the_bare_reason_name() {
    assert_eq!(refusal("x"), refused("not_json"));
    assert_eq!(refusal(r#"{"cash":"1"}"#), refused("not_json"));
    assert_eq!(
        refusal(r#"{"allocation":{"x":"1"},"cash":"0","y":1}"#),
        refused("unknown_key")
    );
    assert_eq!(
        refusal(r#"{"allocation":{"x":"0.5","x":"0.5"},"cash":"0"}"#),
        refused("duplicate_key")
    );
    assert_eq!(
        refusal(r#"{"allocation":{"x":"1"}}"#),
        refused("missing_cash")
    );
    assert_eq!(
        refusal(r#"{"allocation":{"x":"1.5"},"cash":"0"}"#),
        refused("out_of_range")
    );
    assert_eq!(
        refusal(r#"{"allocation":{"x":"0.5"},"cash":"0.4"}"#),
        refused("sum_not_one")
    );
}

#[test]
fn parse_refusals_carry_the_bare_reason_and_its_display_text() {
    let err = parse("hello", &BTreeSet::new()).expect_err("not json");
    assert_eq!(err, AgentError::Proposal("not_json".to_string()));
    assert_eq!(err.to_string(), "proposal refused: not_json");
    assert_eq!(
        parse(r#"{"allocation":{}}"#, &BTreeSet::new()).map(|_| ()),
        refused("missing_cash")
    );
}

#[test]
fn to_json_of_from_json_of_a_written_text_is_that_text() {
    let text = r#"{"allocation":{"a":"0.1234","b":"0"},"cash":"0.8766"}"#;
    assert_eq!(to_json(&from_json(text).expect("valid")), text);
}
