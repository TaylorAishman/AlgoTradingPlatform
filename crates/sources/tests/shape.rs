//! R-776 (D-130): `shape` describes a JSON body by keys and types only.

use pt_sources::error::SourcesError;
use pt_sources::extract::shape;

fn lines_of(body: &str) -> Vec<String> {
    shape(body.as_bytes())
        .expect("body is JSON")
        .lines()
        .map(str::to_string)
        .collect()
}

#[test]
fn describes_keys_and_types_in_document_order() {
    let body = r#"{"a":[{"b":"secret","c":1.5,"d":null}],"e":true}"#;
    assert_eq!(
        lines_of(body),
        [
            "/a: array[1]",
            "/a/0/b: string",
            "/a/0/c: number",
            "/a/0/d: null",
            "/e: bool",
        ]
    );
}

#[test]
fn never_prints_a_value_of_the_body() {
    let body = r#"{"a":[{"b":"secret","c":1.5,"d":null}],"e":true}"#;
    let text = shape(body.as_bytes()).expect("body is JSON");
    assert!(!text.contains("secret"), "value leaked: {text}");
    assert!(!text.contains("1.5"), "value leaked: {text}");
}

#[test]
fn describes_only_the_first_element_of_an_array() {
    let body = r#"{"rows":[{"x":1},{"y":"other"},{"z":false}]}"#;
    assert_eq!(lines_of(body), ["/rows: array[3]", "/rows/0/x: number"]);
}

#[test]
fn empty_object_gives_no_line() {
    assert_eq!(lines_of("{}"), Vec::<String>::new());
}

#[test]
fn body_that_is_not_json_is_a_shape_error() {
    let result = shape(b"not json at all");
    assert!(
        matches!(result, Err(SourcesError::Shape(_))),
        "got {result:?}"
    );
}
