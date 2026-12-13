//! The system prompt, data blocks and initial messages.

use std::collections::BTreeSet;

use pt_model::wire::{Message, Role};
use serde_json::Value;

/// The system prompt: the task, the output schema, and that text inside a data block is data.
pub const SYSTEM_PROMPT: &str = include_str!("../prompts/system-v1.txt");

/// Three JSON escapes of `<` (D-175): the 18 characters that replace each `<<<` in a block.
const ESCAPED_MARKER: &str = "\\u003c\\u003c\\u003c";

/// The label of a data block, such as `bundle`, `allocatable` or `tool`; a distinct type so the
/// label and the JSON of `data_block` cannot be swapped (ST-13).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BlockLabel<'a>(pub &'a str);

/// Frames `json` as `<<<DATA label>>>\n` + json + `\n<<<END label>>>`, every `<<<` in `json`
/// replaced by three JSON escapes of `<`, so each marker occurs once (R-744).
pub fn data_block(label: BlockLabel, json: &str) -> String {
    let BlockLabel(label) = label;
    let escaped = json.replace("<<<", ESCAPED_MARKER);
    format!("<<<DATA {label}>>>\n{escaped}\n<<<END {label}>>>")
}

/// The system prompt and one user message holding the bundle block and the allocatable block.
pub fn initial_messages(bundle_json: &str, allocatable: &BTreeSet<String>) -> Vec<Message> {
    let ids: Vec<Value> = allocatable
        .iter()
        .map(|id| Value::String(id.clone()))
        .collect();
    let list = Value::Array(ids).to_string();
    let user = format!(
        "{}\n\n{}",
        data_block(BlockLabel("bundle"), bundle_json),
        data_block(BlockLabel("allocatable"), &list)
    );
    vec![
        Message {
            role: Role::System,
            content: Some(SYSTEM_PROMPT.to_string()),
            tool_calls: Vec::new(),
            tool_call_id: None,
        },
        Message {
            role: Role::User,
            content: Some(user),
            tool_calls: Vec::new(),
            tool_call_id: None,
        },
    ]
}
