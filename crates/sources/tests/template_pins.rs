//! Encoding and placeholder pins of `expand` (R-985, D-309).

use std::collections::BTreeMap;

use pt_sources::error::SourcesError;
use pt_sources::template::expand;

fn vars_of(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
    pairs
        .iter()
        .map(|(name, value)| (name.to_string(), value.to_string()))
        .collect()
}

fn expand_v(value: &str) -> String {
    expand("/x?v={v}", &vars_of(&[("v", value)])).unwrap()
}

// R-985 (1): unreserved characters are kept.
#[test]
fn expand_keeps_the_unreserved_characters() {
    assert_eq!(expand_v("a-b.c_d~e"), "/x?v=a-b.c_d~e");
    assert_eq!(expand_v("AZaz09"), "/x?v=AZaz09");
}

// R-985 (2): non-ASCII is encoded byte by byte, upper-case hex.
#[test]
fn expand_encodes_non_ascii_bytes_in_upper_case_hex() {
    assert_eq!(expand_v("é"), "/x?v=%C3%A9");
    assert_eq!(expand_v("\u{00FF}"), "/x?v=%C3%BF");
}

// R-985 (2): reserved characters are encoded as %XX.
#[test]
fn expand_encodes_reserved_characters() {
    assert_eq!(
        expand_v("a+b=c?d#e:f@g,h"),
        "/x?v=a%2Bb%3Dc%3Fd%23e%3Af%40g%2Ch"
    );
}

// R-985 (3): an expanded value is not scanned again.
#[test]
fn expand_does_not_rescan_an_expanded_value() {
    let vars = vars_of(&[("v", "{series}"), ("series", "A")]);
    assert_eq!(expand("/x?v={v}", &vars).unwrap(), "/x?v=%7Bseries%7D");
}

// R-985 (4): the template text is copied as written.
#[test]
fn expand_copies_the_template_text_unencoded() {
    let vars = vars_of(&[("series", "A")]);
    assert_eq!(
        expand("/x y?q=é&s={series}", &vars).unwrap(),
        "/x y?q=é&s=A"
    );
}

// R-985 (5): an empty value removes its placeholder.
#[test]
fn expand_replaces_a_placeholder_with_an_empty_value_by_nothing() {
    let vars = vars_of(&[("series", "")]);
    assert_eq!(expand("/x?s={series}&t=1", &vars).unwrap(), "/x?s=&t=1");
}

// R-985 (6): `{}` is an unknown placeholder.
#[test]
fn expand_refuses_an_empty_placeholder() {
    let err = expand("/x?{}", &vars_of(&[("series", "A")])).unwrap_err();
    assert!(matches!(err, SourcesError::Template(_)), "{err:?}");
}

// R-985 (7): a `{` inside an open placeholder is refused.
#[test]
fn expand_refuses_an_open_brace_inside_a_placeholder() {
    let err = expand("/x?{a{b}", &vars_of(&[("a", "1"), ("b", "2")])).unwrap_err();
    assert!(matches!(err, SourcesError::Template(_)), "{err:?}");
}

// R-985 (8): no placeholder, unchanged.
#[test]
fn expand_returns_a_template_without_placeholder_unchanged_with_vars_given() {
    assert_eq!(expand("/x", &vars_of(&[("series", "A")])).unwrap(), "/x");
}
