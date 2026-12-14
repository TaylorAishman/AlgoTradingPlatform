//! The canonical JSON bundle of inputs given to the model.
//!
//! Arch 6.9 "Bundle, exact": keys in byte order, written by this file's own code, no white
//! space outside a string. Step U03 writes the sixteen keys with the five identity values; step
//! U30 writes `universe`, `strategies` and `macro`; U31 writes `previous_allocation` and
//! `prices`; U32 writes `events`, `filings` and `fundamentals`; U33 writes `headlines`; U15
//! drops the oldest headlines to fit `max_bytes` (R-743).

use crate::proposal::{to_json, Allocation};
use chrono::{DateTime, NaiveDate, SecondsFormat, Utc};
use sha2::{Digest, Sha256};
use std::cmp::Ordering;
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

/// The canonical JSON text of the bundle. No failure path.
///
/// R-743: when the text is over `max_bytes`, the fewest oldest headlines (order `available_at`,
/// then `id`) are dropped that bring it within the limit, and `truncated` counts them. When the
/// text without any headline is still over the limit, every headline is dropped and that text
/// is returned. `backfilled` counts the kept headlines only.
pub fn build(inputs: &BundleInputs, max_bytes: usize) -> String {
    let sorted = sorted_headlines(&inputs.headlines);
    let whole = write_bundle(inputs, &sorted, 0);
    if whole.len() <= max_bytes || sorted.is_empty() {
        return whole;
    }
    // Each dropped headline removes a whole row and adds at most one digit to `truncated`, so
    // the length falls strictly as the drop count grows: the least count that fits is found by
    // bisection. Dropping none is over the limit; dropping all is taken even when over it.
    let mut low = 1;
    let mut high = sorted.len();
    while low < high {
        let middle = low + (high - low) / 2;
        let candidate = write_bundle(inputs, &sorted[middle..], middle);
        if candidate.len() <= max_bytes {
            high = middle;
        } else {
            low = middle + 1;
        }
    }
    write_bundle(inputs, &sorted[high..], high)
}

/// The bundle text with the given kept headlines, already in their order, and the count of
/// dropped ones.
fn write_bundle(inputs: &BundleInputs, kept: &[&HeadlineRow], truncated: usize) -> String {
    let backfilled = backfilled_count(inputs, kept);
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
    push_events(&mut text, &inputs.events);
    text.push(',');
    push_key(&mut text, "filings");
    push_filings(&mut text, &inputs.filings);
    text.push(',');
    push_key(&mut text, "fundamentals");
    push_fundamentals(&mut text, &inputs.fundamentals);
    text.push(',');
    push_key(&mut text, "headlines");
    push_headlines(&mut text, kept);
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

/// How many rows written under `macro`, `events`, `filings` and `headlines` have their
/// `backfilled` flag set; of the headlines, the kept ones only.
fn backfilled_count(inputs: &BundleInputs, kept: &[&HeadlineRow]) -> usize {
    let macro_count = inputs
        .macro_rows
        .iter()
        .filter(|row| row.backfilled)
        .count();
    let event_count = inputs.events.iter().filter(|row| row.backfilled).count();
    let filing_count = inputs.filings.iter().filter(|row| row.backfilled).count();
    let headline_count = kept.iter().filter(|row| row.backfilled).count();
    macro_count + event_count + filing_count + headline_count
}

/// The `events` array, ordered by `scheduled_at`, `name`, then `backfilled`, `false` first.
/// The `backfilled` flag orders rows and is not written.
fn push_events(text: &mut String, rows: &[EventRow]) {
    let mut sorted: Vec<&EventRow> = rows.iter().collect();
    sorted.sort_by(|a, b| {
        a.scheduled_at
            .cmp(&b.scheduled_at)
            .then_with(|| a.name.cmp(&b.name))
            .then_with(|| a.backfilled.cmp(&b.backfilled))
    });
    text.push('[');
    for (index, row) in sorted.iter().enumerate() {
        if index > 0 {
            text.push(',');
        }
        text.push('{');
        push_key(text, "name");
        push_string(text, &row.name);
        text.push(',');
        push_key(text, "scheduled_at");
        push_string(text, &instant_text(row.scheduled_at));
        text.push('}');
    }
    text.push(']');
}

/// The `filings` array, ordered by `available_at`, `symbol`, then the remaining fields in
/// declaration order: `None` before `Some`, a float by `f64::total_cmp`. The `backfilled` flag
/// orders rows and is not written.
fn push_filings(text: &mut String, rows: &[FilingRow]) {
    let mut sorted: Vec<&FilingRow> = rows.iter().collect();
    sorted.sort_by(|a, b| {
        a.available_at
            .cmp(&b.available_at)
            .then_with(|| a.symbol.cmp(&b.symbol))
            .then_with(|| a.form.cmp(&b.form))
            .then_with(|| a.period_end.cmp(&b.period_end))
            .then_with(|| compare_optional_floats(a.sim_cosine, b.sim_cosine))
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
        push_key(text, "form");
        push_string(text, &row.form);
        text.push(',');
        push_key(text, "period_end");
        push_string(text, &row.period_end);
        text.push(',');
        push_key(text, "sim_cosine");
        match row.sim_cosine {
            Some(value) => push_float(text, value),
            None => text.push_str("null"),
        }
        text.push(',');
        push_key(text, "symbol");
        push_string(text, &row.symbol);
        text.push('}');
    }
    text.push(']');
}

/// The headlines ordered by `available_at`, `id`, then the remaining fields in declaration
/// order: `None` before `Some`, `false` before `true`, a float by `f64::total_cmp`.
fn sorted_headlines(rows: &[HeadlineRow]) -> Vec<&HeadlineRow> {
    let mut sorted: Vec<&HeadlineRow> = rows.iter().collect();
    sorted.sort_by(|a, b| {
        a.available_at
            .cmp(&b.available_at)
            .then_with(|| a.id.cmp(&b.id))
            .then_with(|| a.symbol.cmp(&b.symbol))
            .then_with(|| a.text.cmp(&b.text))
            .then_with(|| a.stale.cmp(&b.stale))
            .then_with(|| compare_optional_floats(a.sestm, b.sestm))
            .then_with(|| a.backfilled.cmp(&b.backfilled))
    });
    sorted
}

/// The `headlines` array of rows already in the order of `sorted_headlines`. The `id` and the
/// `backfilled` flag order rows and are not written.
fn push_headlines(text: &mut String, rows: &[&HeadlineRow]) {
    text.push('[');
    for (index, row) in rows.iter().enumerate() {
        if index > 0 {
            text.push(',');
        }
        text.push('{');
        push_key(text, "available_at");
        push_string(text, &instant_text(row.available_at));
        text.push(',');
        push_key(text, "sestm");
        match row.sestm {
            Some(value) => push_float(text, value),
            None => text.push_str("null"),
        }
        text.push(',');
        push_key(text, "stale");
        match row.stale {
            Some(true) => text.push_str("true"),
            Some(false) => text.push_str("false"),
            None => text.push_str("null"),
        }
        text.push(',');
        push_key(text, "symbol");
        push_string(text, &row.symbol);
        text.push(',');
        push_key(text, "text");
        push_string(text, &row.text);
        text.push('}');
    }
    text.push(']');
}

/// `None` before `Some`; two values by `f64::total_cmp`.
fn compare_optional_floats(left: Option<f64>, right: Option<f64>) -> Ordering {
    match (left, right) {
        (None, None) => Ordering::Equal,
        (None, Some(_)) => Ordering::Less,
        (Some(_), None) => Ordering::Greater,
        (Some(x), Some(y)) => x.total_cmp(&y),
    }
}

/// The `fundamentals` array, ordered by `symbol`, then `gpa` by `f64::total_cmp`, then
/// `period_end`.
fn push_fundamentals(text: &mut String, rows: &[FundamentalRow]) {
    let mut sorted: Vec<&FundamentalRow> = rows.iter().collect();
    sorted.sort_by(|a, b| {
        a.symbol
            .cmp(&b.symbol)
            .then_with(|| a.gpa.total_cmp(&b.gpa))
            .then_with(|| a.period_end.cmp(&b.period_end))
    });
    text.push('[');
    for (index, row) in sorted.iter().enumerate() {
        if index > 0 {
            text.push(',');
        }
        text.push('{');
        push_key(text, "gpa");
        push_float(text, row.gpa);
        text.push(',');
        push_key(text, "period_end");
        push_string(text, &row.period_end);
        text.push(',');
        push_key(text, "symbol");
        push_string(text, &row.symbol);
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
