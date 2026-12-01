//! Capture of real Alpaca paper responses: redaction of account identifiers and secrets.

use serde_json::Value;

/// The text that replaces a redacted identifier value.
const REDACTED: &str = "REDACTED";

/// The text that replaces each occurrence of a scrub string.
const SCRUBBED: &str = "***";

/// Removes account identifiers and secrets from a response `body` stored as `file`.
///
/// A JSON body is parsed: in `account.json` the values of `id` and
/// `account_number`, and in every file the values of `account_id` and
/// `account_number` at any depth, become `"REDACTED"`; every occurrence of a
/// non-empty scrub string inside a key or a string value becomes `***`; the
/// result is pretty-printed JSON. A body that is not JSON (including the empty
/// body) changes only by the scrub strings.
pub fn redact(file: &str, body: &str, scrub: &[String]) -> String {
    let Ok(mut value) = serde_json::from_str::<Value>(body) else {
        return scrub_text(body, scrub);
    };
    if file == "account.json" {
        if let Value::Object(map) = &mut value {
            if let Some(id) = map.get_mut("id") {
                *id = Value::String(REDACTED.to_string());
            }
        }
    }
    redact_value(&mut value, scrub);
    // Serializing a `Value` fails only for non-string map keys, which a parsed
    // `Value` cannot hold; an empty result never leaks the original body.
    serde_json::to_string_pretty(&value).unwrap_or_default()
}

/// Replaces account fields at any depth and scrubs keys and string values.
fn redact_value(value: &mut Value, scrub: &[String]) {
    match value {
        Value::String(text) => {
            *text = scrub_text(text, scrub);
        }
        Value::Array(items) => {
            for item in items.iter_mut() {
                redact_value(item, scrub);
            }
        }
        Value::Object(map) => {
            let entries = std::mem::take(map);
            for (key, mut inner) in entries {
                if key == "account_id" || key == "account_number" {
                    inner = Value::String(REDACTED.to_string());
                } else {
                    redact_value(&mut inner, scrub);
                }
                map.insert(scrub_text(&key, scrub), inner);
            }
        }
        Value::Null | Value::Bool(_) | Value::Number(_) => {}
    }
}

/// Replaces every occurrence of each non-empty scrub string with `***`.
fn scrub_text(text: &str, scrub: &[String]) -> String {
    let mut out = text.to_string();
    for secret in scrub.iter().filter(|s| !s.is_empty()) {
        out = out.replace(secret.as_str(), SCRUBBED);
    }
    out
}
