//! R-583 (S1-X15, S2-X07): `redact` removes the account identifiers and every scrub string.

use pt_data::capture::redact;
use serde_json::{json, Value};

fn parse(s: &str) -> Value {
    serde_json::from_str(s).expect("redact output must be JSON")
}

// R-583: account.json hides `id` and `account_number` only.
#[test]
fn account_file_hides_id_and_account_number() {
    let out = redact(
        "account.json",
        r#"{"id":"abc","account_number":"PA123","cash":"1"}"#,
        &[],
    );
    let v = parse(&out);
    assert_eq!(v["id"], "REDACTED");
    assert_eq!(v["account_number"], "REDACTED");
    assert_eq!(v["cash"], "1");
}

// R-583: other files keep `id` and hide `account_id` / `account_number` at any depth.
#[test]
fn other_files_keep_id_and_hide_nested_account_fields() {
    let out = redact(
        "orders.json",
        r#"[{"id":"o1","account_id":"abc","nested":{"account_number":"PA1"}}]"#,
        &[],
    );
    let v = parse(&out);
    assert_eq!(v[0]["id"], "o1");
    assert_eq!(v[0]["account_id"], "REDACTED");
    assert_eq!(v[0]["nested"]["account_number"], "REDACTED");
}

// R-583: scrub strings become `***`.
#[test]
fn scrub_strings_become_stars() {
    let out = redact(
        "clock.json",
        "key FAKEKEY and FAKESECRET",
        &["FAKEKEY".to_string(), "FAKESECRET".to_string()],
    );
    assert_eq!(out, "key *** and ***");
}

// R-583 edge: empty body gives an empty result.
#[test]
fn empty_body_gives_empty_result() {
    assert_eq!(redact("clock.json", "", &["FAKEKEY".to_string()]), "");
}

// R-583 edge: a body that is not JSON changes only by the scrub strings.
#[test]
fn non_json_body_is_changed_only_by_scrub() {
    assert_eq!(redact("clock.json", "plain text", &[]), "plain text");
    assert_eq!(
        redact(
            "clock.json",
            "a FAKEKEY b FAKEKEY",
            &["FAKEKEY".to_string()]
        ),
        "a *** b ***"
    );
}

// R-583 edge: a scrub string inside a JSON string does not break the JSON.
#[test]
fn scrub_inside_json_string_keeps_json_valid() {
    let out = redact(
        "clock.json",
        r#"{"note":"key FAKEKEY"}"#,
        &["FAKEKEY".to_string()],
    );
    assert_eq!(parse(&out), json!({"note": "key ***"}));
}

// R-583 edge: redaction is idempotent.
#[test]
fn redact_is_idempotent() {
    let scrub = vec!["FAKEKEY".to_string()];
    let body = r#"{"id":"abc","account_number":"PA1","k":"FAKEKEY"}"#;
    let once = redact("account.json", body, &scrub);
    assert_eq!(redact("account.json", &once, &scrub), once);
}
