//! Policy test: the four new error enums keep the variants and message texts of Arch 6.13 (R-682).

use std::fs;
use std::path::PathBuf;

type Row = (&'static str, &'static str);

const SOURCES: &[Row] = &[
    ("Template(String)", "invalid request template: {0}"),
    ("Shape(String)", "body does not match the mapping: {0}"),
    ("TooLarge", "body exceeds the size limit"),
    ("Secret(String)", "missing source secret: {0}"),
    ("Host(String)", "host not allowed: {0}"),
    ("Path(String)", "invalid path: {0}"),
    ("UnknownSource(String)", "unknown source: {0}"),
    ("Status(u16)", "unexpected HTTP status {0}"),
    ("Transport(String)", "transport error: {0}"),
    ("Store(String)", "store error: {0}"),
];

const TEXT: &[Row] = &[
    ("TooFewArticles", "too few articles"),
    ("Singular", "singular system"),
    ("NonFinite", "non-finite value"),
];

const AGENT: &[Row] = &[
    ("Tool(String)", "tool call refused: {0}"),
    ("Proposal(String)", "proposal refused: {0}"),
    ("Model(String)", "model error: {0}"),
    ("Store(String)", "store error: {0}"),
    ("Strategy(String)", "strategy error: {0}"),
    ("Invalid(String)", "invalid input: {0}"),
];

const MODEL: &[Row] = &[
    (
        "EndpointNotAllowed(String)",
        "model endpoint not allowed: {0}",
    ),
    ("Timeout", "model request timed out"),
    (
        "Http { status: u16 }",
        "model returned HTTP status {status}",
    ),
    ("Malformed(String)", "malformed model reply: {0}"),
    ("Transport(String)", "transport error: {0}"),
];

/// Reads `(variant, text)` pairs in source order: every variant of the enum body, minus the
/// trailing comma, with the text of its `#[error("...")]` attribute. A variant whose `#[error]`
/// attribute is not a one-line plain string literal (`#[error(transparent)]`, a multi-line
/// attribute, format arguments) or that has no `#[error]` attribute gets a text in angle brackets,
/// which never matches an Arch 6.13 row.
fn variants(source: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut in_body = false;
    let mut attr = String::new();
    let mut in_attr = false;
    let mut pending: Option<String> = None;
    let mut variant = String::new();
    for line in source.lines().map(str::trim) {
        if !in_body {
            if line.contains("enum ") && line.ends_with('{') {
                in_body = true;
            }
            continue;
        }
        if in_attr {
            attr.push(' ');
            attr.push_str(line);
            if line.ends_with(']') {
                in_attr = false;
                if attr.starts_with("#[error") {
                    pending = Some(error_text(&attr));
                }
            }
            continue;
        }
        if !variant.is_empty() {
            variant.push(' ');
            variant.push_str(line);
            if line.starts_with('}') {
                let text = pending
                    .take()
                    .unwrap_or_else(|| "<no #[error]>".to_string());
                out.push((variant.trim_end_matches(',').to_string(), text));
                variant.clear();
            }
            continue;
        }
        if line == "}" {
            in_body = false;
            continue;
        }
        if line.is_empty() || line.starts_with("//") {
            continue;
        }
        if line.starts_with("#[") {
            attr = line.to_string();
            if line.ends_with(']') {
                if attr.starts_with("#[error") {
                    pending = Some(error_text(&attr));
                }
            } else {
                in_attr = true;
            }
            continue;
        }
        if line.ends_with('{') {
            variant = line.to_string();
            continue;
        }
        let text = pending
            .take()
            .unwrap_or_else(|| "<no #[error]>".to_string());
        out.push((line.trim_end_matches(',').to_string(), text));
    }
    out
}

/// The literal of a one-line `#[error("...")]` attribute, or the attribute in angle brackets.
fn error_text(attr: &str) -> String {
    if let Some(rest) = attr.strip_prefix("#[error(\"") {
        if let Some(text) = rest.strip_suffix("\")]") {
            if !text.contains('"') {
                return text.to_string();
            }
        }
    }
    format!("<{attr}>")
}

fn check(source: &str, want: &[Row]) -> Result<(), String> {
    let got = variants(source);
    let want: Vec<(String, String)> = want
        .iter()
        .map(|(v, t)| (v.to_string(), t.to_string()))
        .collect();
    if got == want {
        Ok(())
    } else {
        Err(format!("variants differ: got {got:?}, want {want:?}"))
    }
}

fn read(rel: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join(rel);
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

// R-682, Arch 6.13: SourcesError has its 10 variants with their texts.
#[test]
fn sources_error_variants_and_texts_match_the_table() {
    assert_eq!(check(&read("crates/sources/src/error.rs"), SOURCES), Ok(()));
}

// R-682, Arch 6.13: TextError has its 3 variants with their texts.
#[test]
fn text_error_variants_and_texts_match_the_table() {
    assert_eq!(check(&read("crates/text/src/error.rs"), TEXT), Ok(()));
}

// R-682, Arch 6.13: AgentError has its 6 variants with their texts.
#[test]
fn agent_error_variants_and_texts_match_the_table() {
    assert_eq!(check(&read("crates/agent/src/error.rs"), AGENT), Ok(()));
}

// R-682, Arch 6.13: ModelError has its 5 variants with their texts.
#[test]
fn model_error_variants_and_texts_match_the_table() {
    assert_eq!(check(&read("crates/model/src/error.rs"), MODEL), Ok(()));
}

// R-682: the agent crate keeps both aliases as whole lines.
#[test]
fn agent_error_file_holds_the_two_alias_lines() {
    let text = read("crates/agent/src/error.rs");
    let lines: Vec<&str> = text.lines().collect();
    assert!(lines.contains(&"pub type ToolError = AgentError;"));
    assert!(lines.contains(&"pub type ProposalError = AgentError;"));
}

const SAMPLE: &str =
    "pub enum E {\n    #[error(\"a: {0}\")]\n    A(String),\n    #[error(\"b\")]\n    B,\n}\n";
const SAMPLE_ROWS: &[Row] = &[("A(String)", "a: {0}"), ("B", "b")];

// R-682 self-test: the unchanged sample is accepted.
#[test]
fn self_test_accepts_the_sample() {
    assert_eq!(check(SAMPLE, SAMPLE_ROWS), Ok(()));
}

// R-682 self-test: one changed text is rejected.
#[test]
fn self_test_rejects_a_changed_text() {
    let sample = SAMPLE.replace("\"b\"", "\"c\"");
    assert!(check(&sample, SAMPLE_ROWS).is_err());
}

// R-682 self-test: one added variant is rejected.
#[test]
fn self_test_rejects_an_added_variant() {
    let sample = SAMPLE.replace("    B,\n", "    B,\n    #[error(\"d\")]\n    D,\n");
    assert!(check(&sample, SAMPLE_ROWS).is_err());
}

// R-682 self-test: one missing variant is rejected.
#[test]
fn self_test_rejects_a_missing_variant() {
    let sample = SAMPLE.replace("    #[error(\"b\")]\n    B,\n", "");
    assert!(check(&sample, SAMPLE_ROWS).is_err());
}

const TRANSPARENT: &str = "    #[error(transparent)]\n    Io(#[from] std::io::Error),\n";

// R-682 self-test: an added `#[error(transparent)]` variant is rejected.
#[test]
fn self_test_rejects_an_added_transparent_variant() {
    let sample = SAMPLE.replace("    B,\n", &format!("    B,\n{TRANSPARENT}"));
    assert!(check(&sample, SAMPLE_ROWS).is_err());
}

// R-682 self-test: a multi-line `#[error(` attribute is rejected.
#[test]
fn self_test_rejects_a_multi_line_error_attribute() {
    let sample = SAMPLE.replace(
        "    #[error(\"b\")]\n",
        "    #[error(\n        \"b\"\n    )]\n",
    );
    assert!(check(&sample, SAMPLE_ROWS).is_err());
}
