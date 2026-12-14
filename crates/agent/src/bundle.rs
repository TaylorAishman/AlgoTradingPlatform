//! The canonical JSON bundle of inputs given to the model.
//!
//! Arch 6.9 "Bundle, exact": keys in byte order, written by this file's own code, no white
//! space outside a string. Step U03 writes the sixteen keys with the five identity values; step
//! U30 writes `universe`, `strategies` and `macro`; U31 writes `previous_allocation` and
//! `prices`; the other sections are written as empty values until steps U32 and U33 fill them.

use crate::proposal::{to_json, Allocation};
use chrono::{DateTime, NaiveDate, SecondsFormat, Utc};
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;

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
    let backfilled = inputs
        .macro_rows
        .iter()
        .filter(|row| row.backfilled)
        .count();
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
    push_macro(&mut text, &inputs.macro_rows);
    text.push(',');
    push_key(&mut text, "previous_allocation");
    push_previous_allocation(&mut text, inputs.previous_allocation.as_ref());
    text.push(',');
    push_key(&mut text, "prices");
    push_prices(&mut text, &inputs.universe, &inputs.prices);
    text.push(',');
    push_key(&mut text, "session");
    push_string(&mut text, &inputs.session.format("%Y-%m-%d").to_string());
    text.push(',');
    push_key(&mut text, "strategies");
    push_strategies(&mut text, &inputs.strategies);
    text.push(',');
    push_key(&mut text, "truncated");
    text.push_str(&truncated.to_string());
    text.push(',');
    push_key(&mut text, "universe");
    push_universe(&mut text, &inputs.universe);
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

/// The `universe` array, ordered by `symbol` then `kind`.
fn push_universe(text: &mut String, rows: &[UniverseRow]) {
    let mut sorted: Vec<&UniverseRow> = rows.iter().collect();
    sorted.sort_by(|a, b| a.symbol.cmp(&b.symbol).then_with(|| a.kind.cmp(&b.kind)));
    text.push('[');
    for (index, row) in sorted.iter().enumerate() {
        if index > 0 {
            text.push(',');
        }
        text.push('{');
        push_key(text, "kind");
        push_string(text, &row.kind);
        text.push(',');
        push_key(text, "symbol");
        push_string(text, &row.symbol);
        text.push('}');
    }
    text.push(']');
}

/// The `strategies` array, ordered by `id` then `allocatable`, `false` first.
fn push_strategies(text: &mut String, rows: &[StrategyRow]) {
    let mut sorted: Vec<&StrategyRow> = rows.iter().collect();
    sorted.sort_by(|a, b| {
        a.id.cmp(&b.id)
            .then_with(|| a.allocatable.cmp(&b.allocatable))
    });
    text.push('[');
    for (index, row) in sorted.iter().enumerate() {
        if index > 0 {
            text.push(',');
        }
        text.push('{');
        push_key(text, "allocatable");
        text.push_str(if row.allocatable { "true" } else { "false" });
        text.push(',');
        push_key(text, "id");
        push_string(text, &row.id);
        text.push('}');
    }
    text.push(']');
}

/// The `macro` array, ordered by `series`, `date`, then the remaining fields in declaration
/// order. The `backfilled` flag orders rows and is not written.
fn push_macro(text: &mut String, rows: &[MacroRow]) {
    let mut sorted: Vec<&MacroRow> = rows.iter().collect();
    sorted.sort_by(|a, b| {
        a.series
            .cmp(&b.series)
            .then_with(|| a.date.cmp(&b.date))
            .then_with(|| a.value.cmp(&b.value))
            .then_with(|| a.available_at.cmp(&b.available_at))
            .then_with(|| a.backfilled.cmp(&b.backfilled))
    });
    text.push('[');
    for (index, row) in sorted.iter().enumerate() {
        if index > 0 {
            text.push(',');
        }
        text.push('{');
        push_key(text, "available_at");
        push_string(text, &instant_text(row.available_at));
        text.push(',');
        push_key(text, "date");
        push_string(text, &row.date);
        text.push(',');
        push_key(text, "series");
        push_string(text, &row.series);
        text.push(',');
        push_key(text, "value");
        push_string(text, &row.value);
        text.push('}');
    }
    text.push(']');
}

/// `null` for `None`, else the object that `proposal::to_json` writes, byte for byte.
fn push_previous_allocation(text: &mut String, allocation: Option<&Allocation>) {
    match allocation {
        Some(a) => text.push_str(&to_json(a)),
        None => text.push_str("null"),
    }
}

/// The `prices` object: one key per symbol of a universe row or a price row, in byte order;
/// each value the `{"close","date"}` rows of that symbol ordered by `date`, then `close` by
/// `f64::total_cmp`. A universe symbol without a price row gets `[]`.
fn push_prices(text: &mut String, universe: &[UniverseRow], rows: &[PriceRow]) {
    let symbols: BTreeSet<&str> = universe
        .iter()
        .map(|row| row.symbol.as_str())
        .chain(rows.iter().map(|row| row.symbol.as_str()))
        .collect();
    let mut sorted: Vec<&PriceRow> = rows.iter().collect();
    sorted.sort_by(|a, b| {
        a.symbol
            .cmp(&b.symbol)
            .then_with(|| a.date.cmp(&b.date))
            .then_with(|| a.close.total_cmp(&b.close))
    });
    text.push('{');
    for (index, symbol) in symbols.iter().enumerate() {
        if index > 0 {
            text.push(',');
        }
        push_string(text, symbol);
        text.push(':');
        let of_symbol: Vec<&PriceRow> = sorted
            .iter()
            .copied()
            .filter(|row| row.symbol == *symbol)
            .collect();
        push_price_rows(text, &of_symbol);
    }
    text.push('}');
}

/// One array of `{"close","date"}`, in the order given.
fn push_price_rows(text: &mut String, rows: &[&PriceRow]) {
    text.push('[');
    for (index, row) in rows.iter().enumerate() {
        if index > 0 {
            text.push(',');
        }
        text.push('{');
        push_key(text, "close");
        push_float(text, row.close);
        text.push(',');
        push_key(text, "date");
        push_string(text, &row.date.format("%Y-%m-%d").to_string());
        text.push('}');
    }
    text.push(']');
}

/// An `f64` as `serde_json` prints one; NaN and an infinity are `null`.
fn push_float(text: &mut String, value: f64) {
    text.push_str(&serde_json::Value::from(value).to_string());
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
