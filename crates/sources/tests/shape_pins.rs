//! R-981 (D-296, D-130): the whole text `shape` returns, for roots, nesting,
//! key order and RFC 6901 escapes. Each expected text is compared whole.

use pt_sources::error::SourcesError;
use pt_sources::extract::shape;

fn text_of(body: &str) -> String {
    shape(body.as_bytes()).expect("body is JSON")
}

fn assert_text(body: &str, expected: &str) {
    assert_eq!(text_of(body), expected, "body: {body}");
}

#[test]
fn scalar_root_has_the_empty_pointer() {
    // R-981 (1)
    assert_text("5", ": number");
    assert_text(r#""x""#, ": string");
    assert_text("true", ": bool");
    assert_text("null", ": null");
}

#[test]
fn array_root_gives_its_length_and_first_element() {
    // R-981 (2)
    assert_text("[]", ": array[0]");
    assert_text("[1,2]", ": array[2]\n/0: number");
}

#[test]
fn object_gives_no_line_of_its_own() {
    // R-981 (3)
    assert_text(r#"{"a":{"b":1}}"#, "/a/b: number");
    assert_text(r#"{"a":{}}"#, "");
    assert_text(r#"{"a":[]}"#, "/a: array[0]");
}

#[test]
fn only_the_first_element_is_described_at_each_depth() {
    // R-981 (4)
    assert_text(
        r#"{"a":[[1]]}"#,
        "/a: array[1]\n/a/0: array[1]\n/a/0/0: number",
    );
    assert_text(r#"{"a":["x"]}"#, "/a: array[1]\n/a/0: string");
}

#[test]
fn keys_are_in_byte_order_not_body_order() {
    // R-981 (5)
    assert_text(
        r#"{"b":1,"a":{"d":true,"c":"x"},"B":null}"#,
        "/B: null\n/a/c: string\n/a/d: bool\n/b: number",
    );
}

#[test]
fn keys_are_escaped_as_rfc_6901() {
    // R-981 (6)
    assert_text(r#"{"a/b":1,"m~n":2}"#, "/a~1b: number\n/m~0n: number");
    assert_text(r#"{"":1}"#, "/: number");
}

#[test]
fn a_repeated_key_keeps_its_last_value() {
    // R-981 (6)
    assert_text(r#"{"a":1,"a":"x"}"#, "/a: string");
}

#[test]
fn r776_body_gives_five_lines_joined_by_one_line_feed() {
    // R-981 (7)
    assert_text(
        r#"{"a":[{"b":"secret","c":1.5,"d":null}],"e":true}"#,
        "/a: array[1]\n/a/0/b: string\n/a/0/c: number\n/a/0/d: null\n/e: bool",
    );
}

#[test]
fn bodies_serde_json_refuses_are_a_shape_error() {
    // R-981 (8)
    let bodies: [&[u8]; 3] = [&[0xFF], b"", b"{} x"];
    for body in bodies {
        let result = shape(body);
        assert!(
            matches!(result, Err(SourcesError::Shape(_))),
            "body {body:?} gave {result:?}"
        );
    }
}
