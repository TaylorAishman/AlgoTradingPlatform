//! The canonical JSON bundle of inputs given to the model.
//!
//! Arch 6.9 "Bundle, exact": keys in byte order, written by this file's own code, no white
//! space outside a string. Step U03 writes the sixteen keys with the five identity values; the
//! sections are written as empty values until steps U30 to U33 fill them.

use crate::proposal::Allocation;
use chrono::{DateTime, NaiveDate, SecondsFormat, Utc};
use sha2::{Digest, Sha256};

/// The bundle format version, written as the JSON number `version`.
pub const BUNDLE_VERSION: u32 = 1;

/// Everything `build` writes. `macro_rows` is the JSON key `macro`.
#[derive(Debug, Clone, PartialEq)]
pub struct BundleInputs {
    pub agent_id: String,
    pub session: NaiveDate,
    pub cut_at: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
    pub universe: Vec<UniverseRow>,
    pub strategies: Vec<StrategyRow>,
    pub previous_allocation: Option<Allocation>,
    pub prices: Vec<PriceRow>,
    pub macro_rows: Vec<MacroRow>,
    pub events: Vec<EventRow>,
    pub filings: Vec<FilingRow>,
    pub fundamentals: Vec<FundamentalRow>,
    pub headlines: Vec<HeadlineRow>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct UniverseRow {
    pub symbol: String,
    pub kind: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct StrategyRow {
    pub id: String,
    pub allocatable: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PriceRow {
    pub symbol: String,
    pub date: NaiveDate,
    pub close: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MacroRow {
    pub series: String,
    pub date: String,
    pub value: String,
    pub available_at: DateTime<Utc>,
    pub backfilled: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct EventRow {
    pub name: String,
    pub scheduled_at: DateTime<Utc>,
    pub backfilled: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FilingRow {
    pub symbol: String,
    pub form: String,
    pub period_end: String,
    pub available_at: DateTime<Utc>,
    pub sim_cosine: Option<f64>,
    pub backfilled: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FundamentalRow {
    pub symbol: String,
    pub gpa: f64,
    pub period_end: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct HeadlineRow {
    pub id: i64,
    pub symbol: String,
    pub available_at: DateTime<Utc>,
    pub text: String,
    pub stale: Option<bool>,
    pub sestm: Option<f64>,
    pub backfilled: bool,
}

/// The canonical JSON text of the bundle. No failure path. `max_bytes` is first read by the
/// drop rule of step U15.
pub fn build(inputs: &BundleInputs, _max_bytes: usize) -> String {
    let backfilled: u64 = 0;
    let truncated: u64 = 0;
    let mut text = String::from("{");
    push_key(&mut text, "agent_id");
    push_string(&mut text, &inputs.agent_id);
    text.push(',');
    push_key(&mut text, "backfilled");
    text.push_str(&backfilled.to_string());
    text.push(',');
    push_key(&mut text, "created_at");
    push_string(&mut text, &instant_text(inputs.created_at));
    text.push(',');
    push_key(&mut text, "cut_at");
    push_string(&mut text, &instant_text(inputs.cut_at));
    text.push(',');
    push_key(&mut text, "events");
    text.push_str("[]");
    text.push(',');
    push_key(&mut text, "filings");
    text.push_str("[]");
    text.push(',');
    push_key(&mut text, "fundamentals");
    text.push_str("[]");
    text.push(',');
    push_key(&mut text, "headlines");
    text.push_str("[]");
    text.push(',');
    push_key(&mut text, "macro");
    text.push_str("[]");
    text.push(',');
    push_key(&mut text, "previous_allocation");
    text.push_str("null");
    text.push(',');
    push_key(&mut text, "prices");
    text.push_str("{}");
    text.push(',');
    push_key(&mut text, "session");
    push_string(&mut text, &inputs.session.format("%Y-%m-%d").to_string());
    text.push(',');
    push_key(&mut text, "strategies");
    text.push_str("[]");
    text.push(',');
    push_key(&mut text, "truncated");
    text.push_str(&truncated.to_string());
    text.push(',');
    push_key(&mut text, "universe");
    text.push_str("[]");
    text.push(',');
    push_key(&mut text, "version");
    text.push_str(&BUNDLE_VERSION.to_string());
    text.push('}');
    text
}

/// The SHA-256 of the UTF-8 bytes of `text` as 64 lower-case hex characters.
pub fn sha256_hex(text: &str) -> String {
    let digest = Sha256::digest(text.as_bytes());
    digest.iter().map(|b| format!("{b:02x}")).collect()
}

/// RFC 3339 in UTC with `Z`; no fraction when it is zero, else the fewest of 3, 6 or 9 digits
/// that keep the value. The one writer of an instant in a bundle and in a tool result.
pub fn instant_text(at: DateTime<Utc>) -> String {
    at.to_rfc3339_opts(SecondsFormat::AutoSi, true)
}

/// `"<key>":`; every key is a plain ASCII name that needs no escape.
fn push_key(text: &mut String, key: &str) {
    text.push('"');
    text.push_str(key);
    text.push_str("\":");
}

/// A JSON string escaped as `serde_json` escapes one.
fn push_string(text: &mut String, value: &str) {
    text.push_str(&serde_json::Value::String(value.to_string()).to_string());
}
