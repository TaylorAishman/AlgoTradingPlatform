//! Scrub strings are removed from the whole output of `redact`
//! (R-628, and the idempotency row of R-583).

use pt_data::capture::redact;

fn fake(names: &[&str]) -> Vec<String> {
    names.iter().map(|s| s.to_string()).collect()
}

const ACCOUNT: &str = r#"{"id":"abc","account_number":"PA1","FAKESECRET":1,"k":"x FAKEKEY"}"#;

// R-628: a scrub string that is a whole number is replaced.
#[test]
fn scrub_string_standing_as_a_number_is_replaced() {
    let out = redact("clock.json", r#"{"n":100000,"s":"x"}"#, &fake(&["100000"]));
    assert_eq!(out, "{\n  \"n\": ***,\n  \"s\": \"x\"\n}");
}

// R-628: a scrub string that is part of a number is replaced.
#[test]
fn scrub_string_inside_a_number_is_replaced() {
    let out = redact("clock.json", r#"{"n":12345.5}"#, &fake(&["2345.5"]));
    assert_eq!(out, "{\n  \"n\": 1***\n}");
}

// R-628: a scrub string that spans the pretty-printed layout is replaced.
#[test]
fn scrub_string_spanning_the_layout_is_replaced() {
    let out = redact(
        "clock.json",
        r#"["FAKE","KEY"]"#,
        &fake(&["FAKE\",\n  \"KEY"]),
    );
    assert_eq!(out, "[\n  \"***\"\n]");
}

// R-628: neither scrub string survives; output is JSON with the stated keys.
#[test]
fn account_body_output_holds_no_scrub_string_and_parses() {
    let out = redact("account.json", ACCOUNT, &fake(&["FAKEKEY", "FAKESECRET"]));
    assert!(!out.contains("FAKEKEY"), "{out}");
    assert!(!out.contains("FAKESECRET"), "{out}");
    let v: serde_json::Value = serde_json::from_str(&out).expect("output parses as JSON");
    let mut keys: Vec<&str> = v.as_object().unwrap().keys().map(String::as_str).collect();
    keys.sort();
    assert_eq!(keys, ["***", "account_number", "id", "k"]);
}

// R-628: an empty scrub string changes nothing.
#[test]
fn empty_scrub_string_leaves_body_unchanged() {
    assert_eq!(redact("clock.json", "abc", &fake(&[""])), "abc");
}

// R-628: a scrub string listed twice gives the same output as listed once,
// for a string inside a number and a string spanning the layout.
#[test]
fn scrub_string_listed_twice_matches_listed_once() {
    let in_number = r#"{"n":12345.5}"#;
    let once = redact("clock.json", in_number, &fake(&["2345.5"]));
    let twice = redact("clock.json", in_number, &fake(&["2345.5", "2345.5"]));
    assert_eq!(once, "{\n  \"n\": 1***\n}");
    assert_eq!(twice, once);

    let spanning = r#"["FAKE","KEY"]"#;
    let scrub = "FAKE\",\n  \"KEY";
    let once = redact("clock.json", spanning, &fake(&[scrub]));
    let twice = redact("clock.json", spanning, &fake(&[scrub, scrub]));
    assert_eq!(once, "[\n  \"***\"\n]");
    assert_eq!(twice, once);
}

// R-583 idempotency row: account body with FAKEKEY and FAKESECRET.
#[test]
fn redact_is_idempotent_for_account_body() {
    let s = fake(&["FAKEKEY", "FAKESECRET"]);
    let once = redact("account.json", ACCOUNT, &s);
    assert_eq!(redact("account.json", &once, &s), once);
}

// R-583 idempotency row: `{"n":100000}` with `100000`.
#[test]
fn redact_is_idempotent_for_number_body() {
    let s = fake(&["100000"]);
    let once = redact("clock.json", r#"{"n":100000}"#, &s);
    assert_eq!(redact("clock.json", &once, &s), once);
}

// R-583 idempotency row: text body `key FAKEKEY and FAKESECRET`.
#[test]
fn redact_is_idempotent_for_text_body() {
    let s = fake(&["FAKEKEY", "FAKESECRET"]);
    let once = redact("clock.json", "key FAKEKEY and FAKESECRET", &s);
    assert_eq!(once, "key *** and ***");
    assert_eq!(redact("clock.json", &once, &s), once);
}
