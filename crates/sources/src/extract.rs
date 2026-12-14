//! Pure extraction of records from fetched bodies, instant parsing and body shapes.

use std::collections::BTreeMap;

use chrono::{DateTime, Duration, NaiveDate, NaiveDateTime, NaiveTime, TimeZone, Utc};
use chrono_tz::America::New_York;
use pt_config::sources::{Format, RecordKind as SourceKind, SourceCfg};
use pt_store::pit::{NewRecord, RecordKind};
use serde_json::Value;

use crate::error::SourcesError;

/// The records read from one body, and the rows that could not be used.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Extracted {
    pub rows: Vec<NewRecord>,
    pub rejected: Vec<Rejected>,
}

/// A row that could not be used: its zero-based position and the mapped field
/// name that failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rejected {
    pub index: usize,
    pub reason: String,
}

const EXTERNAL_ID: &str = "external_id";
const PUBLISHED_AT: &str = "published_at";

/// Reads the records of one fetched body through the pointers of `spec` (D-130).
///
/// Only `json_rows` is read; any other format is `SourcesError::Shape`. A body
/// that is not JSON, or a `rows` pointer that finds no array, is
/// `SourcesError::Shape`. A row that cannot be used is listed in `rejected`
/// and the others are kept, in the order of the body.
pub fn extract(
    spec: &SourceCfg,
    entity: &str,
    body: &[u8],
    payload_sha256: &str,
    received_at: DateTime<Utc>,
) -> Result<Extracted, SourcesError> {
    let rows = match spec.format {
        Format::JsonRows => json_rows(&spec.rows, body)?,
        Format::JsonColumns | Format::Csv | Format::Document => {
            return Err(SourcesError::Shape(format!(
                "format {:?} is not read by extract",
                spec.format
            )))
        }
    };
    let mut out = Extracted {
        rows: Vec::new(),
        rejected: Vec::new(),
    };
    for (index, row) in rows.iter().enumerate() {
        match read_row(spec, entity, payload_sha256, received_at, row) {
            Ok(record) => out.rows.push(record),
            Err(reason) => out.rejected.push(Rejected { index, reason }),
        }
    }
    Ok(out)
}

/// The array that the `rows` pointer finds in the body.
fn json_rows(rows: &str, body: &[u8]) -> Result<Vec<Value>, SourcesError> {
    let mut value: Value = serde_json::from_slice(body)
        .map_err(|_| SourcesError::Shape("body is not JSON".to_string()))?;
    match value.pointer_mut(rows) {
        Some(Value::Array(items)) => Ok(std::mem::take(items)),
        Some(other) => Err(SourcesError::Shape(format!(
            "rows pointer {rows:?} finds {}, not an array",
            json_type(other)
        ))),
        None => Err(SourcesError::Shape(format!(
            "rows pointer {rows:?} finds nothing"
        ))),
    }
}

/// The record of one row, or the name of the first mapped field that cannot
/// be used.
fn read_row(
    spec: &SourceCfg,
    entity: &str,
    payload_sha256: &str,
    received_at: DateTime<Utc>,
    row: &Value,
) -> Result<NewRecord, String> {
    let pointers = &spec.fields;
    if !row.is_object() {
        return Err(EXTERNAL_ID.to_string());
    }
    let external_id = match mapped_text(pointers, EXTERNAL_ID, row) {
        Some(text) if !text.is_empty() => text,
        _ => return Err(EXTERNAL_ID.to_string()),
    };
    let published_at = match mapped_text(pointers, PUBLISHED_AT, row) {
        Some(text) => parse_instant(&text).ok_or_else(|| PUBLISHED_AT.to_string())?,
        None => return Err(PUBLISHED_AT.to_string()),
    };
    let mut fields = BTreeMap::new();
    let others = pointers
        .iter()
        .filter(|(name, _)| name.as_str() != EXTERNAL_ID && name.as_str() != PUBLISHED_AT);
    for (name, pointer) in others {
        let value = match row.pointer(pointer) {
            None | Some(Value::Null) => continue,
            Some(value) => value,
        };
        match field_text(value) {
            Some(text) => fields.insert(name.clone(), text),
            None => return Err(name.clone()),
        };
    }
    Ok(NewRecord {
        source: spec.name.clone(),
        kind: store_kind(spec.record_kind),
        external_id,
        entity: entity.to_string(),
        published_at: Some(published_at),
        received_at,
        payload_sha256: payload_sha256.to_string(),
        fields,
    })
}

/// The text of the scalar that the pointer mapped to `name` finds in `row`.
fn mapped_text(pointers: &BTreeMap<String, String>, name: &str, row: &Value) -> Option<String> {
    let pointer = pointers.get(name)?;
    row.pointer(pointer).and_then(scalar_text)
}

/// The stored text of a field other than the two reserved: a scalar as its
/// text, an array of scalars as their texts joined with `,` (Q-R14); `None`
/// for an object, or an array that holds an object, an array or a `null`.
fn field_text(value: &Value) -> Option<String> {
    match value {
        Value::Array(items) => {
            let texts: Option<Vec<String>> = items.iter().map(scalar_text).collect();
            texts.map(|texts| texts.join(","))
        }
        other => scalar_text(other),
    }
}

/// A string verbatim, a number as the text of the parsed number, a boolean as
/// `true` or `false`; `None` for `null`, an array or an object.
fn scalar_text(value: &Value) -> Option<String> {
    match value {
        Value::String(text) => Some(text.clone()),
        Value::Number(number) => Some(number.to_string()),
        Value::Bool(flag) => Some(flag.to_string()),
        Value::Null | Value::Array(_) | Value::Object(_) => None,
    }
}

/// The JSON type name of a value, for an error text that holds no value.
fn json_type(value: &Value) -> &'static str {
    match value {
        Value::Null => "null",
        Value::Bool(_) => "a boolean",
        Value::Number(_) => "a number",
        Value::String(_) => "a string",
        Value::Array(_) => "an array",
        Value::Object(_) => "an object",
    }
}

/// The store kind of a configured record kind, variant by variant.
fn store_kind(kind: SourceKind) -> RecordKind {
    match kind {
        SourceKind::Observation => RecordKind::Observation,
        SourceKind::Filing => RecordKind::Filing,
        SourceKind::Fundamental => RecordKind::Fundamental,
        SourceKind::Headline => RecordKind::Headline,
        SourceKind::Event => RecordKind::Event,
        SourceKind::Document => RecordKind::Document,
    }
}

/// Reads a timestamp as UTC, late rather than early (D-132).
///
/// An RFC 3339 value with an offset is converted to UTC. A date-time without a
/// zone, with `T` or a space between date and time, is New York local time. A
/// date alone is 23:59:59 New York time on that day. Anything else is `None`.
/// A local time repeated by the autumn clock change reads as the later of its
/// two instants; a local time skipped by the spring change reads as one hour
/// later, after the gap.
pub fn parse_instant(text: &str) -> Option<DateTime<Utc>> {
    if let Ok(instant) = DateTime::parse_from_rfc3339(text) {
        return Some(instant.with_timezone(&Utc));
    }
    if let Ok(local) = NaiveDateTime::parse_from_str(text, "%Y-%m-%dT%H:%M:%S%.f") {
        return new_york_late(local);
    }
    if let Ok(local) = NaiveDateTime::parse_from_str(text, "%Y-%m-%d %H:%M:%S%.f") {
        return new_york_late(local);
    }
    if let Ok(date) = NaiveDate::parse_from_str(text, "%Y-%m-%d") {
        let end_of_day = NaiveTime::from_hms_opt(23, 59, 59)?;
        return new_york_late(date.and_time(end_of_day));
    }
    None
}

/// The latest UTC instant of a New York local time; a skipped local time is
/// moved one hour forward, past the gap.
fn new_york_late(local: NaiveDateTime) -> Option<DateTime<Utc>> {
    let instant = match New_York.from_local_datetime(&local).latest() {
        Some(instant) => instant,
        None => New_York
            .from_local_datetime(&local.checked_add_signed(Duration::hours(1))?)
            .latest()?,
    };
    Some(instant.with_timezone(&Utc))
}
