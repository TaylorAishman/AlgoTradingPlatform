//! Request template expansion (R-770, D-130, D-192).

use std::collections::BTreeMap;

use pt_sources::error::SourcesError;
use pt_sources::template::expand;

fn vars_of(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
    pairs
        .iter()
        .map(|(name, value)| (name.to_string(), value.to_string()))
        .collect()
}

// R-770 acceptance: each placeholder is replaced by its percent-encoded value.
#[test]
fn expand_fills_placeholders_with_percent_encoded_values() {
    let vars = vars_of(&[("series", "A B/1"), ("from", "2024-03-01")]);
    assert_eq!(
        expand("/x?s={series}&f={from}", &vars).unwrap(),
        "/x?s=A%20B%2F1&f=2024-03-01"
    );
}

// R-770 edge row: space, slash, `&` and `%` are encoded.
#[test]
fn expand_encodes_space_slash_ampersand_and_percent() {
    let vars = vars_of(&[("v", " /&%")]);
    assert_eq!(expand("{v}", &vars).unwrap(), "%20%2F%26%25");
}

// R-770 edge row: a placeholder used twice is filled twice.
#[test]
fn expand_fills_a_placeholder_used_twice_each_time() {
    let vars = vars_of(&[("s", "A B")]);
    assert_eq!(expand("/{s}/{s}", &vars).unwrap(), "/A%20B/A%20B");
}

// R-770 acceptance: a template without placeholders is returned unchanged.
#[test]
fn expand_returns_a_template_without_placeholders_unchanged() {
    assert_eq!(expand("/x?a=b", &BTreeMap::new()).unwrap(), "/x?a=b");
}

// R-770 edge row: an unknown placeholder is a Template error.
#[test]
fn expand_refuses_an_unknown_placeholder() {
    let err = expand("/x?{foo}", &BTreeMap::new()).unwrap_err();
    assert!(matches!(err, SourcesError::Template(_)), "{err:?}");
}

// R-770 edge row: an unclosed placeholder is a Template error.
#[test]
fn expand_refuses_an_unclosed_placeholder() {
    let vars = vars_of(&[("series", "A")]);
    let err = expand("/x?{series", &vars).unwrap_err();
    assert!(matches!(err, SourcesError::Template(_)), "{err:?}");
}

// R-770 revision 3 (D-192): a `}` with no open `{` is copied as written.
#[test]
fn expand_copies_a_close_brace_without_an_open_brace() {
    assert_eq!(expand("/x?a}b", &BTreeMap::new()).unwrap(), "/x?a}b");
}

// R-770 revision 3 (D-192): a `}` after a filled placeholder is copied as written.
#[test]
fn expand_copies_a_close_brace_after_a_filled_placeholder() {
    let vars = vars_of(&[("series", "A")]);
    assert_eq!(expand("/x?s={series}}", &vars).unwrap(), "/x?s=A}");
}
