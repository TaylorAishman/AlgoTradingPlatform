//! Pins the normalised output of `redact` (R-583, R-626, R-627, R-629).

use pt_data::capture::redact;

fn fake(names: &[&str]) -> Vec<String> {
    names.iter().map(|s| s.to_string()).collect()
}

// R-626: keys sorted, numbers normalised, two-space indent, no trailing line feed.
#[test]
fn json_body_is_sorted_and_pretty_printed() {
    let out = redact(
        "clock.json",
        r#"{"b":1.50,"a":[1e2,2],"c":{},"d":[],"e":null,"f":true}"#,
        &[],
    );
    assert_eq!(
        out,
        "{\n  \"a\": [\n    100.0,\n    2\n  ],\n  \"b\": 1.5,\n  \"c\": {},\n  \"d\": [],\n  \"e\": null,\n  \"f\": true\n}"
    );
}

// R-626: surrounding whitespace and separators are dropped.
#[test]
fn json_body_whitespace_is_normalised() {
    let out = redact(
        "clock.json",
        r#" {"timestamp" : "t","is_open":false} "#,
        &[],
    );
    assert_eq!(out, "{\n  \"is_open\": false,\n  \"timestamp\": \"t\"\n}");
}

// R-626: scalars and empty containers.
#[test]
fn scalar_and_empty_json_bodies_are_normalised() {
    assert_eq!(redact("clock.json", "7", &[]), "7");
    assert_eq!(redact("orders.json", "[]", &[]), "[]");
    assert_eq!(redact("orders.json", "{}", &[]), "{}");
}

// R-626 edge: an integer above u64::MAX is re-serialised as a float.
#[test]
fn huge_integer_becomes_float() {
    let out = redact("clock.json", "123456789012345678901234567890", &[]);
    assert_eq!(out, "1.2345678901234568e+29");
}

// R-626 edge: escapes are normalised.
#[test]
fn string_escapes_are_normalised() {
    let out = redact("clock.json", r#"{"note":"a\nbé\/"}"#, &[]);
    assert_eq!(out, "{\n  \"note\": \"a\\nbé/\"\n}");
}

// R-627: a body that is not JSON is returned byte for byte.
#[test]
fn non_json_body_is_returned_unchanged() {
    assert_eq!(
        redact("clock.json", " plain {text\n", &fake(&["FAKEKEY"])),
        " plain {text\n"
    );
    assert_eq!(redact("clock.json", "", &fake(&["FAKEKEY"])), "");
    assert_eq!(redact("clock.json", "   ", &[]), "   ");
}

// R-627: no file name redacts identifiers in a body that is not JSON.
#[test]
fn non_json_account_body_keeps_identifier_text() {
    assert_eq!(
        redact("account.json", "id=abc account_number=PA1", &[]),
        "id=abc account_number=PA1"
    );
}

// R-627: scrub strings still apply to a body that is not JSON.
#[test]
fn non_json_body_is_scrubbed() {
    assert_eq!(
        redact("clock.json", "a FAKEKEY b FAKEKEY", &fake(&["FAKEKEY"])),
        "a *** b ***"
    );
}

// R-583: an `id` that is not a string is still replaced in account.json; a
// non-string `account_number` is replaced; output is sorted and pretty.
#[test]
fn account_non_string_identifiers_are_redacted() {
    let out = redact(
        "account.json",
        r#"{"id":7,"account_number":{"x":1},"cash":"1"}"#,
        &[],
    );
    assert_eq!(
        out,
        "{\n  \"account_number\": \"REDACTED\",\n  \"cash\": \"1\",\n  \"id\": \"REDACTED\"\n}"
    );
}

// R-583: the same body in orders.json keeps `id` as 7.
#[test]
fn orders_keeps_numeric_id() {
    let out = redact(
        "orders.json",
        r#"{"id":7,"account_number":{"x":1},"cash":"1"}"#,
        &[],
    );
    assert_eq!(
        out,
        "{\n  \"account_number\": \"REDACTED\",\n  \"cash\": \"1\",\n  \"id\": 7\n}"
    );
}

// R-629: of two keys equal after scrubbing, the one later in byte order wins.
#[test]
fn colliding_scrubbed_keys_keep_later_byte_order() {
    assert_eq!(
        redact(
            "clock.json",
            r#"{"aFAKEKEY":1,"a***":2}"#,
            &fake(&["FAKEKEY"])
        ),
        "{\n  \"a***\": 1\n}"
    );
    assert_eq!(
        redact(
            "clock.json",
            r#"{"FAKEKEYb":1,"***b":2,"FAKESECRETb":3}"#,
            &fake(&["FAKEKEY", "FAKESECRET"])
        ),
        "{\n  \"***b\": 3\n}"
    );
}

// R-629: a duplicate key keeps the last value.
#[test]
fn duplicate_key_keeps_last_value() {
    assert_eq!(
        redact("clock.json", r#"{"k":1,"k":2}"#, &[]),
        "{\n  \"k\": 2\n}"
    );
}
