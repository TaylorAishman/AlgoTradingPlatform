//! Tests of the fail-closed rules of `parse_reply`: R-883 (D-168, S154-X08, D-201).

use pt_model::error::ModelError;
use pt_model::wire::parse_reply;

fn with_usage(usage: &str) -> String {
    format!(
        r#"{{"choices":[{{"message":{{"role":"assistant","content":"hi"}}}}],"usage":{usage}}}"#
    )
}

fn with_message(message_fields: &str) -> String {
    format!(
        r#"{{"choices":[{{"message":{{"role":"assistant",{message_fields}}}}}],"usage":{{"prompt_tokens":5,"completion_tokens":2}}}}"#
    )
}

fn with_call(call: &str) -> String {
    with_message(&format!(r#""content":"hi","tool_calls":[{call}]"#))
}

fn assert_malformed(body: &str) {
    match parse_reply(body) {
        Err(ModelError::Malformed(_)) => {}
        other => panic!("expected Malformed for {body:?}, got {other:?}"),
    }
}

fn counts(body: &str) -> (u32, u32) {
    let (_, p, c) = parse_reply(body).unwrap();
    (p, c)
}

const GOOD_CALL: &str =
    r#"{"id":"c1","type":"function","function":{"name":"bars","arguments":"{}"}}"#;

// R-883: "usage":null gives 0 and 0.
#[test]
fn null_usage_gives_zero_counts() {
    assert_eq!(counts(&with_usage("null")), (0, 0));
}

// R-883: "usage":{} gives 0 and 0.
#[test]
fn empty_usage_gives_zero_counts() {
    assert_eq!(counts(&with_usage("{}")), (0, 0));
}

// R-883: a null prompt count defaults to 0.
#[test]
fn null_prompt_tokens_defaults_to_zero() {
    assert_eq!(
        counts(&with_usage(
            r#"{"prompt_tokens":null,"completion_tokens":3}"#
        )),
        (0, 3)
    );
}

// R-883 edge: 4294967295 is accepted.
#[test]
fn prompt_tokens_u32_max_is_kept() {
    assert_eq!(
        counts(&with_usage(
            r#"{"prompt_tokens":4294967295,"completion_tokens":2}"#
        )),
        (4_294_967_295, 2)
    );
}

// R-883 edge: 4294967296 is refused (R-837).
#[test]
fn prompt_tokens_above_u32_max_is_malformed() {
    assert_malformed(&with_usage(
        r#"{"prompt_tokens":4294967296,"completion_tokens":2}"#,
    ));
}

// R-883: wrong-typed counts are refused.
#[test]
fn string_count_is_malformed() {
    assert_malformed(&with_usage(
        r#"{"prompt_tokens":"5","completion_tokens":2}"#,
    ));
}

#[test]
fn fractional_count_is_malformed() {
    assert_malformed(&with_usage(
        r#"{"prompt_tokens":1.5,"completion_tokens":2}"#,
    ));
}

// R-883 edge: -1 is refused.
#[test]
fn negative_count_is_malformed() {
    assert_malformed(&with_usage(r#"{"prompt_tokens":-1,"completion_tokens":2}"#));
}

// R-883 (wrong type of the whole item): a usage that is not an object is refused.
#[test]
fn string_usage_is_malformed() {
    assert_malformed(&with_usage(r#""x""#));
}

// R-883: "content":null without tool calls gives content None.
#[test]
fn null_content_without_tool_calls_is_none() {
    let (m, _, _) = parse_reply(&with_message(r#""content":null"#)).unwrap();
    assert_eq!(m.content, None);
    assert!(m.tool_calls.is_empty());
}

// R-883: a numeric content is refused.
#[test]
fn numeric_content_is_malformed() {
    assert_malformed(&with_message(r#""content":7"#));
}

// R-883: "tool_calls":null and [] give no tool call.
#[test]
fn null_tool_calls_gives_no_call() {
    let (m, _, _) = parse_reply(&with_message(r#""content":"hi","tool_calls":null"#)).unwrap();
    assert!(m.tool_calls.is_empty());
}

#[test]
fn empty_tool_calls_gives_no_call() {
    let (m, _, _) = parse_reply(&with_message(r#""content":"hi","tool_calls":[]"#)).unwrap();
    assert!(m.tool_calls.is_empty());
}

// R-883: tool_calls that is an object or a string is refused.
#[test]
fn object_tool_calls_is_malformed() {
    assert_malformed(&with_message(r#""content":"hi","tool_calls":{}"#));
}

#[test]
fn string_tool_calls_is_malformed() {
    assert_malformed(&with_message(r#""content":"hi","tool_calls":"x""#));
}

// R-883: a tool call without type is read.
#[test]
fn tool_call_without_type_is_read() {
    let body = with_call(r#"{"id":"c1","function":{"name":"bars","arguments":"{}"}}"#);
    let (m, _, _) = parse_reply(&body).unwrap();
    assert_eq!(m.tool_calls.len(), 1);
    assert_eq!(m.tool_calls[0].id, "c1");
    assert_eq!(m.tool_calls[0].name, "bars");
    assert_eq!(m.tool_calls[0].arguments, "{}");
}

// R-883: a tool call without id is refused.
#[test]
fn tool_call_without_id_is_malformed() {
    assert_malformed(&with_call(
        r#"{"type":"function","function":{"name":"bars","arguments":"{}"}}"#,
    ));
}

// R-883: a tool call with a numeric id is refused.
#[test]
fn tool_call_with_numeric_id_is_malformed() {
    assert_malformed(&with_call(
        r#"{"id":1,"type":"function","function":{"name":"bars","arguments":"{}"}}"#,
    ));
}

// R-883: a tool call without function is refused.
#[test]
fn tool_call_without_function_is_malformed() {
    assert_malformed(&with_call(r#"{"id":"c1","type":"function"}"#));
}

// R-883: a tool call without function.arguments is refused.
#[test]
fn tool_call_without_arguments_is_malformed() {
    assert_malformed(&with_call(
        r#"{"id":"c1","type":"function","function":{"name":"bars"}}"#,
    ));
}

// R-883: arguments that is an object is refused.
#[test]
fn tool_call_with_object_arguments_is_malformed() {
    assert_malformed(&with_call(
        r#"{"id":"c1","type":"function","function":{"name":"bars","arguments":{}}}"#,
    ));
}

// R-883 edge: arguments are kept verbatim as text.
#[test]
fn tool_call_arguments_are_kept_verbatim() {
    let body = with_call(
        r#"{"id":"c1","type":"function","function":{"name":"bars","arguments":"{ \"a\" : 1 }"}}"#,
    );
    let (m, _, _) = parse_reply(&body).unwrap();
    assert_eq!(m.tool_calls[0].arguments, r#"{ "a" : 1 }"#);
}

// R-883 edge: two tool calls are returned in reply order.
#[test]
fn two_tool_calls_keep_reply_order() {
    let second = r#"{"id":"c2","type":"function","function":{"name":"universe","arguments":"{}"}}"#;
    let (m, _, _) = parse_reply(&with_call(&format!("{GOOD_CALL},{second}"))).unwrap();
    let ids: Vec<&str> = m.tool_calls.iter().map(|c| c.id.as_str()).collect();
    assert_eq!(ids, ["c1", "c2"]);
    assert_eq!(m.tool_calls[1].name, "universe");
}

// R-883 edge: one bad tool call refuses the whole reply.
#[test]
fn one_bad_tool_call_refuses_the_reply() {
    let bad = r#"{"type":"function","function":{"name":"bars","arguments":"{}"}}"#;
    assert_malformed(&with_call(&format!("{GOOD_CALL},{bad}")));
}
