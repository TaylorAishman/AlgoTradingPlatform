//! Request and reply types of the model wire format.
//!
//! The format is architecture section 6.7 (D-131): `request_json` writes the
//! request body, `parse_reply` reads the reply body of status 200.

use std::str::FromStr;

use rust_decimal::Decimal;
use serde_json::{Map, Number, Value};

use crate::error::ModelError;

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

    fn from_wire(text: &str) -> Option<Role> {
        match text {
            "system" => Some(Role::System),
            "user" => Some(Role::User),
            "assistant" => Some(Role::Assistant),
            "tool" => Some(Role::Tool),
            _ => None,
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

/// A parsed reply with its token counts, latency and raw body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChatReply {
    pub message: Message,
    pub prompt_tokens: u32,
    pub completion_tokens: u32,
    pub latency_ms: u64,
    pub raw: String,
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

/// Reads the message and the prompt and completion token counts of a reply body.
pub fn parse_reply(body: &str) -> Result<(Message, u32, u32), ModelError> {
    let reply: Value = serde_json::from_str(body)
        .map_err(|e| ModelError::Malformed(format!("reply is not JSON: {e}")))?;
    let message = reply
        .get("choices")
        .and_then(|choices| choices.get(0))
        .and_then(|choice| choice.get("message"))
        .ok_or_else(|| ModelError::Malformed("no choices[0].message".to_string()))?;
    let message = read_message(message)?;
    let (prompt_tokens, completion_tokens) = match reply.get("usage") {
        None | Some(Value::Null) => (0, 0),
        Some(usage @ Value::Object(_)) => (
            read_count(usage, "prompt_tokens")?,
            read_count(usage, "completion_tokens")?,
        ),
        Some(_) => return Err(ModelError::Malformed("usage is not an object".to_string())),
    };
    Ok((message, prompt_tokens, completion_tokens))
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

fn read_message(value: &Value) -> Result<Message, ModelError> {
    let role_text = value
        .get("role")
        .and_then(Value::as_str)
        .ok_or_else(|| ModelError::Malformed("message has no role".to_string()))?;
    let role = Role::from_wire(role_text)
        .ok_or_else(|| ModelError::Malformed(format!("unknown role {role_text:?}")))?;
    if role != Role::Assistant {
        return Err(ModelError::Malformed(format!(
            "reply role {role_text:?} is not \"assistant\""
        )));
    }
    let content = match value.get("content") {
        None | Some(Value::Null) => None,
        Some(Value::String(text)) => Some(text.clone()),
        Some(_) => {
            return Err(ModelError::Malformed(
                "message content is not a string".to_string(),
            ))
        }
    };
    let tool_calls = match value.get("tool_calls") {
        None | Some(Value::Null) => Vec::new(),
        Some(Value::Array(calls)) => calls
            .iter()
            .map(read_tool_call)
            .collect::<Result<Vec<_>, _>>()?,
        Some(_) => {
            return Err(ModelError::Malformed(
                "tool_calls is not an array".to_string(),
            ))
        }
    };
    Ok(Message {
        role,
        content,
        tool_calls,
        tool_call_id: None,
    })
}

fn read_tool_call(value: &Value) -> Result<ToolCallWire, ModelError> {
    let id = read_string(value.get("id"), "tool call id")?;
    let function = value.get("function");
    let name = read_string(
        function.and_then(|f| f.get("name")),
        "tool call function.name",
    )?;
    let arguments = read_string(
        function.and_then(|f| f.get("arguments")),
        "tool call function.arguments",
    )?;
    Ok(ToolCallWire {
        id,
        name,
        arguments,
    })
}

fn read_string(value: Option<&Value>, what: &str) -> Result<String, ModelError> {
    match value.and_then(Value::as_str) {
        Some(text) => Ok(text.to_string()),
        None => Err(ModelError::Malformed(format!("{what} is not a string"))),
    }
}

/// A token count: absent is 0; a value that is not an integer in `u32` is `Malformed`.
fn read_count(usage: &Value, key: &str) -> Result<u32, ModelError> {
    let value = match usage.get(key) {
        None | Some(Value::Null) => return Ok(0),
        Some(value) => value,
    };
    let count = value
        .as_u64()
        .ok_or_else(|| ModelError::Malformed(format!("{key} is not a count")))?;
    u32::try_from(count).map_err(|_| ModelError::Malformed(format!("{key} {count} exceeds u32")))
}
