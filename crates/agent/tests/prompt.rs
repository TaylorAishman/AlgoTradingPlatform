//! R-744: `data_block` delimits data and escapes the delimiter inside it (S9-D108, D-158, D-175);
//! `initial_messages` returns the system prompt and one user message of two blocks.

use std::collections::BTreeSet;

use pt_agent::prompt::{data_block, initial_messages, BlockLabel, SYSTEM_PROMPT};
use pt_model::wire::Role;

const ESC: &str = "\\u003c";

#[test]
fn data_block_wraps_json_in_labelled_markers() {
    assert_eq!(
        data_block(BlockLabel("bundle"), "{\"a\":1}"),
        "<<<DATA bundle>>>\n{\"a\":1}\n<<<END bundle>>>"
    );
}

#[test]
fn data_block_escapes_an_end_marker_inside_a_json_string() {
    let original = "x<<<END bundle>>>y";
    let json = serde_json::to_string(original).expect("json");
    let block = data_block(BlockLabel("bundle"), &json);
    assert_eq!(block.matches("<<<END bundle>>>").count(), 1);
    assert!(block.ends_with("\n<<<END bundle>>>"));
    let inner = block
        .strip_prefix("<<<DATA bundle>>>\n")
        .and_then(|b| b.strip_suffix("\n<<<END bundle>>>"))
        .expect("framed");
    assert_eq!(inner, format!("\"x{ESC}{ESC}{ESC}END bundle>>>y\""));
    let back: String = serde_json::from_str(inner).expect("parses");
    assert_eq!(back, original);
}

#[test]
fn data_block_escapes_each_of_two_markers() {
    let block = data_block(BlockLabel("t"), "[\"<<<a\",\"<<<b\"]");
    let want = format!("<<<DATA t>>>\n[\"{ESC}{ESC}{ESC}a\",\"{ESC}{ESC}{ESC}b\"]\n<<<END t>>>");
    assert_eq!(block, want);
}

#[test]
fn data_block_escapes_three_of_the_less_than_signs_in_a_row_of_four() {
    assert_eq!(
        data_block(BlockLabel("t"), "\"a<<<b\""),
        format!("<<<DATA t>>>\n\"a{ESC}{ESC}{ESC}b\"\n<<<END t>>>")
    );
    assert_eq!(
        data_block(BlockLabel("t"), "\"<<<<\""),
        format!("<<<DATA t>>>\n\"{ESC}{ESC}{ESC}<\"\n<<<END t>>>")
    );
    assert_eq!(ESC.chars().count(), 6);
}

#[test]
fn data_block_keeps_two_less_than_signs_unchanged() {
    assert_eq!(
        data_block(BlockLabel("t"), "\"a<<b\""),
        "<<<DATA t>>>\n\"a<<b\"\n<<<END t>>>"
    );
}

#[test]
fn data_block_of_an_empty_json_string_is_framed() {
    assert_eq!(
        data_block(BlockLabel("t"), "\"\""),
        "<<<DATA t>>>\n\"\"\n<<<END t>>>"
    );
}

#[test]
fn initial_messages_are_a_system_prompt_and_one_user_message_of_two_blocks() {
    let allocatable: BTreeSet<String> = ["a".to_string()].into();
    let msgs = initial_messages("{\"v\":1}", &allocatable);
    assert_eq!(msgs.len(), 2);
    assert_eq!(msgs[0].role, Role::System);
    assert_eq!(msgs[0].content.as_deref(), Some(SYSTEM_PROMPT));
    assert!(!SYSTEM_PROMPT.is_empty());
    assert_eq!(msgs[1].role, Role::User);
    let user = msgs[1].content.as_deref().expect("user content");
    assert_eq!(
        user,
        "<<<DATA bundle>>>\n{\"v\":1}\n<<<END bundle>>>\n\n<<<DATA allocatable>>>\n[\"a\"]\n<<<END allocatable>>>"
    );
    assert!(msgs
        .iter()
        .all(|m| m.tool_calls.is_empty() && m.tool_call_id.is_none()));
}
