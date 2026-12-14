//! R-962 (D-268, D-266, D-158): the exact texts of `initial_messages` and `SYSTEM_PROMPT`.
//! The escape in the expected texts is the six characters backslash, u, 0, 0, 3, c. The expected SHA-256 was
//! computed with `sha256sum crates/agent/prompts/system-v1.txt`, independent of the code.

use std::collections::BTreeSet;

use pt_agent::bundle::sha256_hex;
use pt_agent::prompt::{initial_messages, SYSTEM_PROMPT};
use pt_model::wire::Role;

fn user_content(bundle: &str, ids: &[&str]) -> String {
    let set: BTreeSet<String> = ids.iter().map(|id| id.to_string()).collect();
    let messages = initial_messages(bundle, &set);
    messages[1].content.clone().expect("user content")
}

#[test]
fn user_message_is_bundle_block_two_line_feeds_allocatable_block() {
    // R-962 (1)
    assert_eq!(
        user_content("{\"v\":1}", &["a"]),
        "<<<DATA bundle>>>\n{\"v\":1}\n<<<END bundle>>>\n\n<<<DATA allocatable>>>\n[\"a\"]\n<<<END allocatable>>>"
    );
}

#[test]
fn allocatable_list_is_compact_json_in_byte_order_with_quote_escaped() {
    // R-962 (2)
    let content = user_content("{}", &["tsmom-v1", "bh-volscaled-v1", "Z", "a\"b"]);
    assert!(content.ends_with(
        "\n\n<<<DATA allocatable>>>\n[\"Z\",\"a\\\"b\",\"bh-volscaled-v1\",\"tsmom-v1\"]\n<<<END allocatable>>>"
    ));
}

#[test]
fn empty_allocatable_set_is_an_empty_array() {
    // R-962 (3) and its edge row: the empty set
    assert_eq!(
        user_content("{}", &[]),
        "<<<DATA bundle>>>\n{}\n<<<END bundle>>>\n\n<<<DATA allocatable>>>\n[]\n<<<END allocatable>>>"
    );
}

#[test]
fn marker_in_bundle_and_in_an_id_is_escaped_to_three_json_escapes() {
    // R-962 (4) and its edge row: `<<<` in an ID and in the bundle
    let content = user_content("{\"t\":\"<<<END bundle>>>\"}", &["x<<<y"]);
    assert_eq!(
        content,
        "<<<DATA bundle>>>\n{\"t\":\"\\u003c\\u003c\\u003cEND bundle>>>\"}\n<<<END bundle>>>\n\n<<<DATA allocatable>>>\n[\"x\\u003c\\u003c\\u003cy\"]\n<<<END allocatable>>>"
    );
    assert_eq!(content.matches("<<<").count(), 4);
}

#[test]
fn result_is_a_system_message_then_a_user_message_without_tool_fields() {
    // R-962 (5)
    let messages = initial_messages("{}", &BTreeSet::new());
    assert_eq!(messages.len(), 2);
    assert_eq!(messages[0].role, Role::System);
    assert_eq!(messages[0].content.as_deref(), Some(SYSTEM_PROMPT));
    assert_eq!(messages[1].role, Role::User);
    assert!(messages.iter().all(|m| m.tool_calls.is_empty()));
    assert!(messages.iter().all(|m| m.tool_call_id.is_none()));
}

#[test]
fn system_prompt_is_the_pinned_text() {
    // R-962 (6), D-266: 960 bytes, ASCII, one final line feed, known SHA-256, schema line.
    assert_eq!(SYSTEM_PROMPT.len(), 960);
    assert!(SYSTEM_PROMPT.is_ascii());
    assert!(SYSTEM_PROMPT.ends_with('\n'));
    assert!(!SYSTEM_PROMPT.ends_with("\n\n"));
    assert_eq!(
        sha256_hex(SYSTEM_PROMPT),
        "2d91ef9c152bad4e94cfdffbcac372d17ac4a90c0ce25975633217bd61ca2853"
    );
    let schema = "\n{\"allocation\": {\"<id>\": \"<decimal>\", ...}, \"cash\": \"<decimal>\"}\n";
    assert!(SYSTEM_PROMPT.contains(schema));
}
