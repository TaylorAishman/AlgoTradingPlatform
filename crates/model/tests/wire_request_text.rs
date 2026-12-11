//! Tests of the exact text of `request_json`: R-884 (D-172).

use pt_model::wire::{request_json, ChatRequest, Message, Role, ToolCallWire};
use rust_decimal::Decimal;
use serde_json::json;

fn msg(role: Role, content: &str) -> Message {
    Message {
        role,
        content: Some(content.to_string()),
        tool_calls: vec![],
        tool_call_id: None,
    }
}

fn text(messages: &[Message], temperature: Decimal) -> String {
    let tools = json!([]);
    let req = ChatRequest {
        model: "m",
        messages,
        tools: &tools,
        temperature,
        seed: 7,
        max_tokens: 16,
    };
    request_json(&req)
}

// R-884: the canonical text, temperature 0.70 written 0.7.
#[test]
fn request_text_is_canonical_with_sorted_keys() {
    let messages = [msg(Role::System, "s"), msg(Role::User, "u")];
    assert_eq!(
        text(&messages, Decimal::new(70, 2)),
        r#"{"max_tokens":16,"messages":[{"content":"s","role":"system"},{"content":"u","role":"user"}],"model":"m","seed":7,"stream":false,"temperature":0.7,"tools":[]}"#
    );
}

// R-884: temperature 0 is written 0.
#[test]
fn zero_temperature_is_written_as_zero() {
    let messages = [msg(Role::User, "u")];
    assert!(text(&messages, Decimal::ZERO).contains(r#""temperature":0,"#));
}

// R-884: assistant message with no content and one tool call.
#[test]
fn assistant_tool_call_text_is_exact() {
    let messages = [Message {
        role: Role::Assistant,
        content: None,
        tool_calls: vec![ToolCallWire {
            id: "c1".to_string(),
            name: "bars".to_string(),
            arguments: "{}".to_string(),
        }],
        tool_call_id: None,
    }];
    let out = text(&messages, Decimal::ZERO);
    let expected = r#"{"content":null,"role":"assistant","tool_calls":[{"function":{"arguments":"{}","name":"bars"},"id":"c1","type":"function"}]}"#;
    assert!(out.contains(expected), "{out}");
}

// R-884: tool message with content and id.
#[test]
fn tool_message_text_is_exact() {
    let messages = [Message {
        role: Role::Tool,
        content: Some("r".to_string()),
        tool_calls: vec![],
        tool_call_id: Some("c1".to_string()),
    }];
    let out = text(&messages, Decimal::ZERO);
    let expected = r#"{"content":"r","role":"tool","tool_call_id":"c1"}"#;
    assert!(out.contains(expected), "{out}");
}

// R-884: equal requests give equal texts.
#[test]
fn equal_requests_give_equal_texts() {
    let messages = [msg(Role::System, "s"), msg(Role::User, "u")];
    assert_eq!(
        text(&messages, Decimal::new(70, 2)),
        text(&messages, Decimal::new(70, 2))
    );
}

// R-884 edge: empty message list.
#[test]
fn empty_message_list_is_written_as_empty_array() {
    assert_eq!(
        text(&[], Decimal::ZERO),
        r#"{"max_tokens":16,"messages":[],"model":"m","seed":7,"stream":false,"temperature":0,"tools":[]}"#
    );
}

// R-884 edge: escapes as serde_json writes them: a quote as \", a line feed
// as \n, and a non-ASCII character as its UTF-8 bytes, not as \u.
#[test]
fn content_escapes_are_written_as_serde_json_writes_them() {
    let messages = [msg(Role::User, "a\"b\ncé")];
    assert_eq!(
        text(&messages, Decimal::ZERO),
        r#"{"max_tokens":16,"messages":[{"content":"a\"b\ncé","role":"user"}],"model":"m","seed":7,"stream":false,"temperature":0,"tools":[]}"#
    );
}
