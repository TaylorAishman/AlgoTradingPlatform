//! Tests of `parse_reply` token counts: R-914 (D-201, D-168).
//! Test-only: every case passes on the code of X04.

use pt_model::error::ModelError;
use pt_model::wire::{parse_reply, Role};

fn body_with_usage(usage: &str) -> String {
    format!(
        r#"{{"choices":[{{"message":{{"role":"assistant","content":"hi"}}}}],"usage":{usage}}}"#
    )
}

fn assert_malformed(usage: &str) {
    let body = body_with_usage(usage);
    match parse_reply(&body) {
        Err(ModelError::Malformed(_)) => {}
        other => panic!("expected Malformed for {usage:?}, got {other:?}"),
    }
}

// R-914: an integral prompt count with a fraction part is refused.
#[test]
fn prompt_tokens_written_2_0_is_malformed() {
    assert_malformed(r#"{"prompt_tokens":2.0,"completion_tokens":2}"#);
}

// R-914: an integral completion count with a fraction part is refused.
#[test]
fn completion_tokens_written_2_0_is_malformed() {
    assert_malformed(r#"{"prompt_tokens":5,"completion_tokens":2.0}"#);
}

// R-914 edge: zero written 0.0 is refused.
#[test]
fn prompt_tokens_written_0_0_is_malformed() {
    assert_malformed(r#"{"prompt_tokens":0.0,"completion_tokens":2}"#);
}

// R-914 edge: an exponent form is refused.
#[test]
fn prompt_tokens_written_with_exponent_is_malformed() {
    assert_malformed(r#"{"prompt_tokens":1e2,"completion_tokens":2}"#);
}

// R-914: a plain integer 2 is accepted and read as 2.
#[test]
fn prompt_tokens_written_2_is_read() {
    let body = body_with_usage(r#"{"prompt_tokens":2,"completion_tokens":2}"#);
    let (m, p, c) = parse_reply(&body).unwrap();
    assert_eq!(m.role, Role::Assistant);
    assert_eq!(m.content.as_deref(), Some("hi"));
    assert_eq!((p, c), (2, 2));
}
