//! Capture of real Alpaca paper responses: redaction of account identifiers and secrets.

use std::path::Path;

use chrono::NaiveDate;
use pt_alpaca::error::AlpacaError;
use pt_alpaca::http::HttpClient;
use pt_config::config::Config;
use serde_json::Value;

use crate::error::DataError;

/// The text that replaces a redacted identifier value.
const REDACTED: &str = "REDACTED";

/// The text that replaces each occurrence of a scrub string.
const SCRUBBED: &str = "***";

/// One stored response: its file, the request path and query, the HTTP status
/// (0 for a transport failure) and the record count (`None` unless status 200).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CaptureEntry {
    pub file: String,
    pub request: String,
    pub status: u16,
    pub records: Option<usize>,
}

/// Sends the capture requests, writes each response body after `redact` to its
/// file under `out_dir` and returns one entry per request, in request order.
///
/// A request that fails is recorded with its status and does not stop the
/// capture; only a file that cannot be written returns an error.
pub fn capture(
    http: &HttpClient,
    _cfg: &Config,
    out_dir: &Path,
    scrub: &[String],
    _today: NaiveDate,
) -> Result<Vec<CaptureEntry>, DataError> {
    let account = capture_one(http, out_dir, scrub, "account.json", "/v2/account")?;
    Ok(vec![account])
}

/// Sends one GET to the trading host and writes the redacted body to `file`.
fn capture_one(
    http: &HttpClient,
    out_dir: &Path,
    scrub: &[String],
    file: &str,
    request: &str,
) -> Result<CaptureEntry, DataError> {
    let (status, body) = match http.get_trading(request) {
        Ok(body) => (200, body),
        Err(AlpacaError::Rejected { status, message }) => (status, message),
        // `get_trading` returns no body for a 429 or a 5xx.
        Err(AlpacaError::RateLimited) => (429, String::new()),
        Err(AlpacaError::Server { status }) => (status, String::new()),
        // No HTTP reply was received: a transport failure.
        Err(_) => (0, String::new()),
    };
    let records = if status == 200 {
        count_records(&body)
    } else {
        None
    };
    let text = redact(file, &body, scrub);
    let path = out_dir.join(file);
    std::fs::write(&path, text)
        .map_err(|e| DataError::Invalid(format!("cannot write {}: {e}", path.display())))?;
    Ok(CaptureEntry {
        file: file.to_string(),
        request: request.to_string(),
        status,
        records,
    })
}

/// The record count of a 200 body: 1 for a JSON object, otherwise `None`.
fn count_records(body: &str) -> Option<usize> {
    match serde_json::from_str::<Value>(body) {
        Ok(Value::Object(_)) => Some(1),
        _ => None,
    }
}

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
