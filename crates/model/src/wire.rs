//! Request and reply types of the model wire format.
//!
//! The format is architecture section 6.7 (D-131): `request_json` writes the
//! request body.

use std::str::FromStr;

use rust_decimal::Decimal;
use serde_json::{Map, Number, Value};

/// The author of a message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    System,
    User,
    Assistant,
    Tool,
}

impl Role {
    fn as_str(self) -> &'static str {
        match self {
            Role::System => "system",
            Role::User => "user",
            Role::Assistant => "assistant",
            Role::Tool => "tool",
        }
    }
}

/// One message of a chat request or reply.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Message {
    pub role: Role,
    pub content: Option<String>,
    pub tool_calls: Vec<ToolCallWire>,
    pub tool_call_id: Option<String>,
}

/// One tool call of an assistant message; `arguments` is the JSON text as sent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolCallWire {
    pub id: String,
    pub name: String,
    pub arguments: String,
}

/// The inputs of one chat request.
#[derive(Debug, Clone, Copy)]
pub struct ChatRequest<'a> {
    pub model: &'a str,
    pub messages: &'a [Message],
    pub tools: &'a Value,
    pub temperature: Decimal,
    pub seed: i64,
    pub max_tokens: u32,
}

/// Writes the request body of section 6.7, with `stream` false.
pub fn request_json(req: &ChatRequest) -> String {
    let messages: Vec<Value> = req.messages.iter().map(message_value).collect();
    let mut body = Map::new();
    body.insert("model".to_string(), Value::from(req.model));
    body.insert("messages".to_string(), Value::Array(messages));
    body.insert("tools".to_string(), req.tools.clone());
    body.insert("temperature".to_string(), decimal_value(req.temperature));
    body.insert("seed".to_string(), Value::from(req.seed));
    body.insert("max_tokens".to_string(), Value::from(req.max_tokens));
    body.insert("stream".to_string(), Value::Bool(false));
    Value::Object(body).to_string()
}

fn message_value(message: &Message) -> Value {
    let mut out = Map::new();
    out.insert("role".to_string(), Value::from(message.role.as_str()));
    let content = match &message.content {
        Some(text) => Value::from(text.as_str()),
        None => Value::Null,
    };
    out.insert("content".to_string(), content);
    if !message.tool_calls.is_empty() {
        let calls: Vec<Value> = message.tool_calls.iter().map(tool_call_value).collect();
        out.insert("tool_calls".to_string(), Value::Array(calls));
    }
    if let Some(id) = &message.tool_call_id {
        out.insert("tool_call_id".to_string(), Value::from(id.as_str()));
    }
    Value::Object(out)
}

fn tool_call_value(call: &ToolCallWire) -> Value {
    let mut function = Map::new();
    function.insert("name".to_string(), Value::from(call.name.as_str()));
    function.insert(
        "arguments".to_string(),
        Value::from(call.arguments.as_str()),
    );
    let mut out = Map::new();
    out.insert("id".to_string(), Value::from(call.id.as_str()));
    out.insert("type".to_string(), Value::from("function"));
    out.insert("function".to_string(), Value::Object(function));
    Value::Object(out)
}

/// A decimal written as a JSON number from its exact text (`0`, `0.7`).
fn decimal_value(value: Decimal) -> Value {
    match Number::from_str(&value.normalize().to_string()) {
        Ok(number) => Value::Number(number),
        Err(_) => Value::Null,
    }
}
