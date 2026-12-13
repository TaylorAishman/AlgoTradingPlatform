//! R-748: every output outside the schema of 6.9 is refused with its reason (D-157, S9-X20,
//! S154-X27; value rule of R-952).

use pt_agent::error::AgentError;
use pt_agent::proposal::{parse, to_json};
use std::collections::BTreeSet;

fn allocatable() -> BTreeSet<String> {
    ["tsmom-v1", "bh-volscaled-v1"]
        .iter()
        .map(|s| (*s).to_string())
        .collect()
}

fn check(cases: &[(&str, &str)]) {
    for (reply, reason) in cases {
        assert_eq!(
            parse(reply, &allocatable()),
            Err(AgentError::Proposal((*reason).to_string())),
            "reply {reply:?}"
        );
    }
}

fn value(v: &str) -> String {
    format!(r#"{{"allocation":{{"tsmom-v1":{v}}},"cash":"0.4"}}"#)
}

#[test]
fn text_that_is_not_one_object_is_not_json() {
    check(&[
        ("hello", "not_json"),
        ("", "not_json"),
        ("\u{feff}{\"allocation\":{},\"cash\":\"1\"}", "not_json"),
        (r#"x {"allocation":{},"cash":"1"}"#, "not_json"),
        (r#"{"allocation":{},"cash":"1"} x"#, "not_json"),
        (
            r#"{"allocation":{},"cash":"1"}{"allocation":{},"cash":"1"}"#,
            "not_json",
        ),
        (r#"[{"allocation":{},"cash":"1"}]"#, "not_json"),
        ("{}", "not_json"),
        (r#"{"cash":"1"}"#, "not_json"),
        (r#"{"allocation":[],"cash":"1"}"#, "not_json"),
        (r#"{"allocation":"x","cash":"1"}"#, "not_json"),
        (r#"{"allocation":1,"cash":"1"}"#, "not_json"),
        (r#"{"allocation":null,"cash":"1"}"#, "not_json"),
    ]);
}

#[test]
fn a_value_that_is_not_a_decimal_is_not_json() {
    for v in [
        "NaN",
        "1e400",
        "\"NaN\"",
        "\"1e400\"",
        r#"{"a":1}"#,
        "[1]",
        "true",
        "null",
        "\"\"",
        "\" 0.6\"",
        "\"0,6\"",
    ] {
        check(&[(&value(v), "not_json")]);
    }
}

#[test]
fn a_value_outside_zero_to_one_is_out_of_range() {
    check(&[
        (&value("\"1.2\""), "out_of_range"),
        (&value("\"-0.1\""), "out_of_range"),
    ]);
}

#[test]
fn a_value_needing_five_places_is_too_many_decimals() {
    check(&[(&value("\"0.33333\""), "too_many_decimals")]);
}

#[test]
fn a_sum_off_one_is_sum_not_one() {
    check(&[
        (
            r#"{"allocation":{"tsmom-v1":"0.59"},"cash":"0.4"}"#,
            "sum_not_one",
        ),
        (
            r#"{"allocation":{"tsmom-v1":"0.61"},"cash":"0.4"}"#,
            "sum_not_one",
        ),
    ]);
}

#[test]
fn keys_are_checked_exactly() {
    check(&[
        (
            r#"{"symbol":"X","allocation":{},"cash":"1"}"#,
            "unknown_key",
        ),
        (r#"{"orders":[],"allocation":{},"cash":"1"}"#, "unknown_key"),
        (r#"{"allocation":{},"cash":"1","Cash":"0"}"#, "unknown_key"),
        (
            r#"{"allocation":{"erc-v1":"0.6"},"cash":"0.4"}"#,
            "unknown_strategy",
        ),
        (
            r#"{"allocation":{"TSMOM-V1":"0.6"},"cash":"0.4"}"#,
            "unknown_strategy",
        ),
        (
            r#"{"allocation":{},"cash":"1","cash":"1"}"#,
            "duplicate_key",
        ),
        (
            r#"{"allocation":{"tsmom-v1":"0.6","tsmom-v1":"0"},"cash":"0.4"}"#,
            "duplicate_key",
        ),
        (r#"{"allocation":{"tsmom-v1":"1"}}"#, "missing_cash"),
    ]);
}

#[test]
fn keys_are_compared_after_json_unescaping() {
    let escaped = r#"{"allocation":{"tsmom-v1":"0.6","tsmom\u002dv1":"0"},"cash":"0.4"}"#;
    assert!(escaped.contains(r"tsmom\u002dv1"), "input {escaped:?}");
    check(&[(escaped, "duplicate_key")]);
}

#[test]
fn each_adjacent_pair_of_the_reason_order_is_pinned() {
    check(&[
        (r#"{"symbol":1,"allocation":[],"cash":"1"}"#, "not_json"),
        (r#"{"cash":"1","cash":"1","symbol":1}"#, "duplicate_key"),
        (r#"{"symbol":1,"cash":"1","cash":"1"}"#, "unknown_key"),
        (r#"{"symbol":1}"#, "unknown_key"),
        (
            r#"{"allocation":{"tsmom-v1":"0.5","tsmom-v1":"0.5"}}"#,
            "duplicate_key",
        ),
        (
            r#"{"allocation":{"erc-v1":"0.5","erc-v1":"0.5"},"cash":"0"}"#,
            "duplicate_key",
        ),
        (r#"{"allocation":{"erc-v1":"x"}}"#, "missing_cash"),
        (
            r#"{"allocation":{"erc-v1":"x"},"cash":"1"}"#,
            "unknown_strategy",
        ),
        (
            r#"{"allocation":{"tsmom-v1":"x","bh-volscaled-v1":"7"},"cash":"1"}"#,
            "not_json",
        ),
        (
            r#"{"allocation":{"bh-volscaled-v1":"x","tsmom-v1":"7"},"cash":"1"}"#,
            "not_json",
        ),
        (
            r#"{"allocation":{"tsmom-v1":"7","bh-volscaled-v1":"x"},"cash":"1"}"#,
            "out_of_range",
        ),
        (
            r#"{"allocation":{"tsmom-v1":"1.33333"},"cash":"1"}"#,
            "out_of_range",
        ),
        (
            r#"{"allocation":{"tsmom-v1":"0.33333"},"cash":"x"}"#,
            "too_many_decimals",
        ),
        (
            r#"{"allocation":{"tsmom-v1":"0.5"},"cash":"0.33333"}"#,
            "too_many_decimals",
        ),
        (
            r#"{"allocation":{"tsmom-v1":"1","bh-volscaled-v1":"1"},"cash":"1"}"#,
            "sum_not_one",
        ),
    ]);
}

#[test]
fn spellings_of_a_valid_value_and_surrounding_white_space_are_accepted() {
    let sixty = r#"{"allocation":{"bh-volscaled-v1":"0","tsmom-v1":"0.6"},"cash":"0.4"}"#;
    for v in ["\"+0.6\"", "\".6\"", "\"6e-1\""] {
        let a = parse(&value(v), &allocatable()).expect("a valid proposal");
        assert_eq!(to_json(&a), sixty, "value {v}");
    }
    let padded = format!("\u{a0}{sixty}\u{2028}");
    assert_eq!(to_json(&parse(&padded, &allocatable()).unwrap()), sixty);
    let minus_zero = r#"{"allocation":{"tsmom-v1":"-0"},"cash":"1"}"#;
    let a = parse(minus_zero, &allocatable()).expect("a valid proposal");
    assert_eq!(
        to_json(&a),
        r#"{"allocation":{"bh-volscaled-v1":"0","tsmom-v1":"0"},"cash":"1"}"#
    );
}

#[test]
fn an_empty_allocatable_set_accepts_only_all_cash() {
    let none = BTreeSet::new();
    let ok = parse(r#"{"allocation":{},"cash":"1"}"#, &none).expect("all cash");
    assert_eq!(to_json(&ok), r#"{"allocation":{},"cash":"1"}"#);
    assert_eq!(
        parse(r#"{"allocation":{"tsmom-v1":"1"},"cash":"0"}"#, &none),
        Err(AgentError::Proposal("unknown_strategy".to_string()))
    );
}
