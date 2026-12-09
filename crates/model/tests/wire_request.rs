//! Tests of `request_json`: R-835.
//! Wire format: Arch 6.7 (D-131, S2-C18; the ml-llm card holds no formula for it).

use pt_model::wire::{request_json, ChatRequest, Message, Role, ToolCallWire};
use rust_decimal::Decimal;
use serde_json::{json, Value};

/// Tolerance of the temperature check. `Decimal::ZERO` is written as the
/// exact text `0`, which parses to exactly 0.0, so no rounding is allowed.
const TEMPERATURE_TOLERANCE: f64 = 0.0;

fn msg(role: Role, content: &str) -> Message {
    Message {
        role,
        content: Some(content.to_string()),
        tool_calls: vec![],
        tool_call_id: None,
    }
}

fn render(messages: &[Message]) -> Value {
    let tools = json!([]);
    let req = ChatRequest {
        model: "m",
        messages,
        tools: &tools,
        temperature: Decimal::ZERO,
        seed: 7,
        max_tokens: 16,
    };
    serde_json::from_str(&request_json(&req)).expect("request_json is JSON")
}

// R-835: exact key set and scalar values.
#[test]
fn request_has_exactly_the_wire_keys_and_values() {
    let v = render(&[msg(Role::System, "s"), msg(Role::User, "u")]);
    let obj = v.as_object().unwrap();
    let mut keys: Vec<&str> = obj.keys().map(String::as_str).collect();
    keys.sort_unstable();
    assert_eq!(
        keys,
        vec![
            "max_tokens",
            "messages",
            "model",
            "seed",
            "stream",
            "temperature",
            "tools"
        ]
    );
    assert_eq!(v["model"], json!("m"));
    assert_eq!(v["seed"], json!(7));
    assert_eq!(v["stream"], json!(false));
    let temperature = v["temperature"]
        .as_f64()
        .expect("temperature is present and a number");
    assert!(
        (temperature - 0.0).abs() <= TEMPERATURE_TOLERANCE,
        "temperature {temperature}"
    );
    assert_eq!(v["max_tokens"], json!(16));
    assert_eq!(v["tools"], json!([]));
    assert_eq!(v["messages"][0]["role"], json!("system"));
    assert_eq!(v["messages"][0]["content"], json!("s"));
    assert_eq!(v["messages"][1]["role"], json!("user"));
    assert_eq!(v["messages"][1]["content"], json!("u"));
}

// R-835: assistant tool call has null content and string arguments.
#[test]
fn assistant_tool_call_has_null_content_and_string_arguments() {
    let args = "{\"symbol\":\"SPY\",\"sessions\":5}";
    let assistant = Message {
        role: Role::Assistant,
        content: None,
        tool_calls: vec![ToolCallWire {
            id: "c1".into(),
            name: "bars".into(),
            arguments: args.into(),
        }],
        tool_call_id: None,
    };
    let v = render(&[assistant]);
    let m = &v["messages"][0];
    assert_eq!(m["role"], json!("assistant"));
    assert_eq!(m["content"], Value::Null);
    assert_eq!(m["tool_calls"][0]["id"], json!("c1"));
    assert_eq!(m["tool_calls"][0]["type"], json!("function"));
    assert_eq!(m["tool_calls"][0]["function"]["name"], json!("bars"));
    assert_eq!(m["tool_calls"][0]["function"]["arguments"], json!(args));
}

// R-835: a tool message carries tool_call_id.
#[test]
fn tool_message_carries_tool_call_id() {
    let tool = Message {
        role: Role::Tool,
        content: Some("{\"x\":1}".into()),
        tool_calls: vec![],
        tool_call_id: Some("c1".into()),
    };
    let v = render(&[tool]);
    let m = &v["messages"][0];
    assert_eq!(m["role"], json!("tool"));
    assert_eq!(m["tool_call_id"], json!("c1"));
    assert_eq!(m["content"], json!("{\"x\":1}"));
}

// R-835 edge: quotes, line feed and non-ASCII round-trip; empty list is `[]`.
#[test]
fn content_with_quote_linefeed_and_non_ascii_round_trips() {
    let text = "say \"hi\"\nnaïve 日本 \u{1F600}";
    let v = render(&[msg(Role::User, text)]);
    assert_eq!(v["messages"][0]["content"], json!(text));
}

#[test]
fn empty_message_list_is_written_as_empty_array() {
    let v = render(&[]);
    assert_eq!(v["messages"], json!([]));
}
