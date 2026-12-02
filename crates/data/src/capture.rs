//! Capture of real Alpaca paper responses: redaction of account identifiers and secrets.

use std::path::{Path, PathBuf};

use chrono::{Days, NaiveDate};
use pt_alpaca::error::AlpacaError;
use pt_alpaca::http::HttpClient;
use pt_config::config::Config;
use serde_json::{json, Value};

use crate::error::DataError;

/// The file that lists the captured entries.
const MANIFEST: &str = "MANIFEST.json";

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
/// file under `out_dir`, then writes `MANIFEST.json`, and returns one entry per
/// request, in request order.
///
/// A request that fails is recorded with its status and does not stop the
/// capture; only a directory or file that cannot be written returns an error.
/// `out_dir` and its missing parents are created before the first request, and
/// each file is written to `<file>.tmp` and renamed over `<file>`.
pub fn capture(
    http: &HttpClient,
    cfg: &Config,
    out_dir: &Path,
    scrub: &[String],
    today: NaiveDate,
) -> Result<Vec<CaptureEntry>, DataError> {
    let Some(first) = cfg.universe.first() else {
        return Err(DataError::Invalid("universe is empty".to_string()));
    };
    let Some(month_ago) = today.checked_sub_days(Days::new(30)) else {
        return Err(DataError::Invalid(format!(
            "no date 30 days before {today}"
        )));
    };
    let Some(two_weeks_ago) = today.checked_sub_days(Days::new(14)) else {
        return Err(DataError::Invalid(format!(
            "no date 14 days before {today}"
        )));
    };
    let Some(yesterday) = today.checked_sub_days(Days::new(1)) else {
        return Err(DataError::Invalid(format!("no date 1 day before {today}")));
    };
    let calendar = format!(
        "/v2/calendar?start={}&end={}",
        month_ago.format("%Y-%m-%d"),
        today.format("%Y-%m-%d")
    );
    // The symbol is sent verbatim, with no percent-encoding.
    let asset = format!("/v2/assets/{}", first.symbol);
    let trading: [(&str, &str); 7] = [
        ("account.json", "/v2/account"),
        ("clock.json", "/v2/clock"),
        ("calendar.json", &calendar),
        ("asset.json", &asset),
        ("positions.json", "/v2/positions"),
        (
            "orders.json",
            "/v2/orders?status=all&direction=desc&limit=50",
        ),
        (
            "activities.json",
            "/v2/account/activities/FILL?direction=desc&page_size=50",
        ),
    ];
    let bars: [(&str, &str, &str); 4] = [
        ("bars_sip_raw.json", "sip", "raw"),
        ("bars_sip_all.json", "sip", "all"),
        ("bars_iex_raw.json", "iex", "raw"),
        ("bars_iex_all.json", "iex", "all"),
    ];
    // A directory that cannot be created, or an `out_dir` that is a file, stops
    // the capture before any request is sent.
    std::fs::create_dir_all(out_dir)
        .map_err(|e| DataError::Invalid(format!("cannot create {}: {e}", out_dir.display())))?;
    let trading_requests = trading
        .into_iter()
        .map(|(file, request)| (Host::Trading, file, request.to_string()));
    let bars_requests = bars.into_iter().map(|(file, feed, adjustment)| {
        // The symbol is sent verbatim, with no percent-encoding.
        let request = format!(
            "/v2/stocks/bars?symbols={}&timeframe=1Day&start={}&end={}\
             &adjustment={adjustment}&feed={feed}&limit=10000&sort=asc",
            first.symbol,
            two_weeks_ago.format("%Y-%m-%d"),
            yesterday.format("%Y-%m-%d")
        );
        (Host::Data, file, request)
    });
    // Collecting into a `Result` stops at the first file that cannot be
    // written, so no request is sent after it.
    let entries = trading_requests
        .chain(bars_requests)
        .map(|(host, file, request)| capture_one(http, host, out_dir, scrub, file, &request))
        .collect::<Result<Vec<_>, _>>()?;
    write_manifest(out_dir, today, &entries, scrub)?;
    Ok(entries)
}

/// Writes `MANIFEST.json`: the capture date and the entries in order, each
/// with `file`, `request`, `status` and `records` (`null` when `None`). The
/// pretty-printed text passes through the scrub; `entries` are not changed.
fn write_manifest(
    out_dir: &Path,
    today: NaiveDate,
    entries: &[CaptureEntry],
    scrub: &[String],
) -> Result<(), DataError> {
    let listed: Vec<serde_json::Value> = entries
        .iter()
        .map(|entry| {
            json!({
                "file": entry.file,
                "request": entry.request,
                "status": entry.status,
                "records": entry.records,
            })
        })
        .collect();
    let manifest = json!({
        "captured_on": today.format("%Y-%m-%d").to_string(),
        "entries": listed,
    });
    let text = serde_json::to_string_pretty(&manifest)
        .map_err(|e| DataError::Invalid(format!("cannot serialize {MANIFEST}: {e}")))?;
    let text = scrub_text(&text, scrub);
    replace_file(&out_dir.join(MANIFEST), &text)
}

/// Writes `text` to `<path>.tmp`, then renames it over `path`. A failed rename
/// removes the temporary file. The error text names `path`.
fn replace_file(path: &Path, text: &str) -> Result<(), DataError> {
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(".tmp");
    let tmp = PathBuf::from(tmp);
    std::fs::write(&tmp, text)
        .map_err(|e| DataError::Invalid(format!("cannot write {}: {e}", path.display())))?;
    std::fs::rename(&tmp, path).map_err(|e| {
        // The rename error is the one reported; a temporary file that cannot be
        // removed either adds nothing the caller can act on.
        let _ = std::fs::remove_file(&tmp);
        DataError::Invalid(format!("cannot write {}: {e}", path.display()))
    })
}

/// The Alpaca host a capture request is sent to.
#[derive(Debug, Clone, Copy)]
enum Host {
    Trading,
    Data,
}

/// Sends one GET to `host` and writes the redacted body to `file`.
fn capture_one(
    http: &HttpClient,
    host: Host,
    out_dir: &Path,
    scrub: &[String],
    file: &str,
    request: &str,
) -> Result<CaptureEntry, DataError> {
    let result = match host {
        Host::Trading => http.get_trading(request),
        Host::Data => http.get_data(request),
    };
    let (status, body) = match result {
        Ok(body) => (200, body),
        Err(AlpacaError::Rejected { status, message }) => (status, message),
        // `get_trading` and `get_data` return no body for a 429 or a 5xx.
        Err(AlpacaError::RateLimited) => (429, String::new()),
        Err(AlpacaError::Server { status }) => (status, String::new()),
        // No HTTP reply was received: a transport failure.
        Err(_) => (0, String::new()),
    };
    let records = if status == 200 {
        count_records(file, &body)
    } else {
        None
    };
    let text = redact(file, &body, scrub);
    replace_file(&out_dir.join(file), &text)?;
    Ok(CaptureEntry {
        file: file.to_string(),
        request: request.to_string(),
        status,
        records,
    })
}

/// The record count of a 200 body: the length of a JSON array; for a JSON
/// object in a `bars_` file the number of bars under `bars`, 1 for a JSON
/// object in any other file; otherwise `None`. A `next_page_token` is not
/// followed: only the bars of this one reply are counted.
fn count_records(file: &str, body: &str) -> Option<usize> {
    match serde_json::from_str::<Value>(body) {
        Ok(Value::Array(items)) => Some(items.len()),
        Ok(Value::Object(map)) if file.starts_with("bars_") => count_bars(&map),
        Ok(Value::Object(_)) => Some(1),
        _ => None,
    }
}

/// The sum of the lengths of the arrays under the `bars` object of a bars
/// reply; a value there that is not an array adds 0. `None` when `bars` is
/// missing or not an object.
fn count_bars(reply: &serde_json::Map<String, Value>) -> Option<usize> {
    let Some(Value::Object(by_symbol)) = reply.get("bars") else {
        return None;
    };
    let total = by_symbol
        .values()
        .filter_map(Value::as_array)
        .map(Vec::len)
        .sum();
    Some(total)
}

/// Removes account identifiers and secrets from a response `body` stored as `file`.
///
/// A JSON body is parsed: in `account.json` the values of `id` and
/// `account_number`, and in every file the values of `account_id` and
/// `account_number` at any depth, become `"REDACTED"`; every occurrence of a
/// non-empty scrub string inside a key or a string value becomes `***`; the
/// result is pretty-printed JSON, and every scrub string still found in that
/// text (inside a number, or across the JSON layout) becomes `***` too, so the
/// output may then not be valid JSON. A body that is not JSON (including the
/// empty body) changes only by the scrub strings.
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
    let pretty = serde_json::to_string_pretty(&value).unwrap_or_default();
    scrub_text(&pretty, scrub)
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
