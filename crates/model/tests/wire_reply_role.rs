//! Tests of the role rule of `parse_reply`: R-882 (D-168, S9-D108).

use pt_model::error::ModelError;
use pt_model::wire::{parse_reply, Role};

fn body_with_role(role_json: Option<&str>) -> String {
    let role_part = match role_json {
        Some(r) => format!(r#""role":{r},"#),
        None => String::new(),
    };
    format!(
        r#"{{"choices":[{{"message":{{{role_part}"content":"hi"}}}}],"usage":{{"prompt_tokens":5,"completion_tokens":2}}}}"#
    )
}

fn assert_malformed(body: &str) {
    match parse_reply(body) {
        Err(ModelError::Malformed(_)) => {}
        other => panic!("expected Malformed for {body:?}, got {other:?}"),
    }
}

// R-882: role "user" is refused.
#[test]
fn reply_with_role_user_is_malformed() {
    assert_malformed(&body_with_role(Some(r#""user""#)));
}

// R-882: role "system" is refused.
#[test]
fn reply_with_role_system_is_malformed() {
    assert_malformed(&body_with_role(Some(r#""system""#)));
}

// R-882: role "tool" is refused.
#[test]
fn reply_with_role_tool_is_malformed() {
    assert_malformed(&body_with_role(Some(r#""tool""#)));
}

// R-882: an unknown role is refused.
#[test]
fn reply_with_unknown_role_is_malformed() {
    assert_malformed(&body_with_role(Some(r#""robot""#)));
}

// R-882: a role that is not a string is refused.
#[test]
fn reply_with_numeric_role_is_malformed() {
    assert_malformed(&body_with_role(Some("7")));
}

// R-882: an absent role is refused.
#[test]
fn reply_without_role_is_malformed() {
    assert_malformed(&body_with_role(None));
}

// R-882: with "assistant" the role is Assistant and tool_call_id is None.
#[test]
fn reply_with_role_assistant_is_read() {
    let (m, p, c) = parse_reply(&body_with_role(Some(r#""assistant""#))).unwrap();
    assert_eq!(m.role, Role::Assistant);
    assert_eq!(m.tool_call_id, None);
    assert_eq!((p, c), (5, 2));
}

// R-882 edge: the rule holds with tool calls too (R-837).
#[test]
fn reply_with_tool_call_and_role_user_is_malformed() {
    assert_malformed(
        r#"{"choices":[{"message":{"role":"user","content":null,"tool_calls":[{"id":"c9","type":"function","function":{"name":"bars","arguments":"{}"}}]}}]}"#,
    );
}

#[test]
fn reply_with_tool_call_and_role_assistant_is_read() {
    let body = r#"{"choices":[{"message":{"role":"assistant","content":null,"tool_calls":[{"id":"c9","type":"function","function":{"name":"bars","arguments":"{}"}}]}}]}"#;
    let (m, _, _) = parse_reply(body).unwrap();
    assert_eq!(m.role, Role::Assistant);
    assert_eq!(m.tool_call_id, None);
    assert_eq!(m.tool_calls.len(), 1);
}
