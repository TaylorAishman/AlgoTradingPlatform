//! Tests of `parse_reply`: R-837.
//! Wire format: Arch 6.7 (D-131, S154-X08; the ml-llm card holds no formula for it).

use pt_model::error::ModelError;
use pt_model::wire::{parse_reply, Role};

// R-837: content, no tool call, token counts.
#[test]
fn reply_with_content_and_usage_is_read() {
    let body = r#"{"choices":[{"message":{"role":"assistant","content":"hi"}}],"usage":{"prompt_tokens":5,"completion_tokens":2}}"#;
    let (m, p, c) = parse_reply(body).unwrap();
    assert_eq!(m.role, Role::Assistant);
    assert_eq!(m.content.as_deref(), Some("hi"));
    assert!(m.tool_calls.is_empty());
    assert_eq!((p, c), (5, 2));
}

// R-837: null content with one tool call; no usage gives 0 and 0.
#[test]
fn reply_with_tool_call_and_no_usage_gives_zero_tokens() {
    let body = r#"{"choices":[{"message":{"role":"assistant","content":null,"tool_calls":[{"id":"c9","type":"function","function":{"name":"bars","arguments":"{\"symbol\":\"SPY\"}"}}]}}]}"#;
    let (m, p, c) = parse_reply(body).unwrap();
    assert_eq!(m.content, None);
    assert_eq!(m.tool_calls.len(), 1);
    assert_eq!(m.tool_calls[0].id, "c9");
    assert_eq!(m.tool_calls[0].name, "bars");
    assert_eq!(m.tool_calls[0].arguments, "{\"symbol\":\"SPY\"}");
    assert_eq!((p, c), (0, 0));
}

fn assert_malformed(body: &str) {
    match parse_reply(body) {
        Err(ModelError::Malformed(_)) => {}
        other => panic!("expected Malformed for {body:?}, got {other:?}"),
    }
}

// R-837: each failure is Malformed.
#[test]
fn body_that_is_not_json_is_malformed() {
    assert_malformed("not json");
}

#[test]
fn empty_choices_is_malformed() {
    assert_malformed(r#"{"choices":[]}"#);
}

#[test]
fn missing_message_is_malformed() {
    assert_malformed(r#"{"choices":[{}]}"#);
}

#[test]
fn tool_call_without_function_name_is_malformed() {
    assert_malformed(
        r#"{"choices":[{"message":{"role":"assistant","content":null,"tool_calls":[{"id":"c1","type":"function","function":{"arguments":"{}"}}]}}]}"#,
    );
}

// R-837 edge: token counts above u32::MAX are Malformed.
#[test]
fn token_count_above_u32_max_is_malformed() {
    assert_malformed(
        r#"{"choices":[{"message":{"role":"assistant","content":"x"}}],"usage":{"prompt_tokens":4294967296,"completion_tokens":1}}"#,
    );
}

// R-883: a `usage` that is present but not an object or null is Malformed.
#[test]
fn usage_that_is_a_string_is_malformed() {
    assert_malformed(
        r#"{"choices":[{"message":{"role":"assistant","content":"hi"}}],"usage":"x"}"#,
    );
}

#[test]
fn usage_that_is_an_array_is_malformed() {
    assert_malformed(
        r#"{"choices":[{"message":{"role":"assistant","content":"hi"}}],"usage":[5,2]}"#,
    );
}

#[test]
fn usage_that_is_a_number_is_malformed() {
    assert_malformed(r#"{"choices":[{"message":{"role":"assistant","content":"hi"}}],"usage":7}"#);
}
