//! Pure expansion of request templates with percent-encoded values.

use std::collections::BTreeMap;

use crate::error::SourcesError;

/// Replaces each `{name}` in `template` with the percent-encoded value of
/// `name` in `vars`.
///
/// A placeholder with no variable and a `{` that is not closed are
/// `SourcesError::Template`. A `}` with no open `{` before it is copied as
/// written, as config validation accepts it (D-192).
pub fn expand(template: &str, vars: &BTreeMap<String, String>) -> Result<String, SourcesError> {
    let mut out = String::with_capacity(template.len());
    let mut rest = template;
    while let Some((before, after)) = rest.split_once('{') {
        out.push_str(before);
        let Some((name, tail)) = after.split_once('}') else {
            return Err(SourcesError::Template(format!(
                "a {{ is not closed in {template}"
            )));
        };
        let Some(value) = vars.get(name) else {
            return Err(SourcesError::Template(format!(
                "unknown placeholder {{{name}}} in {template}"
            )));
        };
        push_encoded(&mut out, value);
        rest = tail;
    }
    out.push_str(rest);
    Ok(out)
}

/// Appends `value` to `out`, keeping the unreserved characters of RFC 3986
/// (`A-Z a-z 0-9 - . _ ~`) and writing every other byte as `%XX`.
fn push_encoded(out: &mut String, value: &str) {
    for byte in value.bytes() {
        let unreserved = byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~');
        if unreserved {
            out.push(char::from(byte));
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
}
