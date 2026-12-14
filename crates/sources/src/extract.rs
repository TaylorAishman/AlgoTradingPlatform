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
const COLUMNS: &str = "columns";

/// The value of each mapped field of one row by field name, or the reason
/// the row is rejected before its fields are checked.
type Row = Result<BTreeMap<String, Value>, String>;

/// Reads the records of one fetched body through the pointers of `spec` (D-130).
///
/// `json_rows`, `json_columns` and `csv` are read; any other format is
/// `SourcesError::Shape`. A body that is not JSON, a `json_rows` pointer that
/// finds no array, a `json_columns` pointer that finds no object, a mapped
/// column that is no array and mapped columns of unequal length are
/// `SourcesError::Shape`; so are a `csv` body that is not UTF-8, has no
/// header or lacks a mapped column. A row that cannot be used is listed in
/// `rejected` and the others are kept, in the order of the body.
///
/// A `fields` value that starts with `=` is a literal (D-307): the text after
/// the first `=` is stored as that field of every kept row, and no pointer and
/// no column is read for it. A literal `external_id` or `published_at` is
/// `SourcesError::Shape`.
pub fn extract(
    spec: &SourceCfg,
    entity: &str,
    body: &[u8],
    payload_sha256: &str,
    received_at: DateTime<Utc>,
) -> Result<Extracted, SourcesError> {
    let literals: BTreeMap<String, String> = spec
        .fields
        .iter()
        .filter_map(|(name, mapped)| {
            mapped
                .strip_prefix('=')
                .map(|text| (name.clone(), text.to_string()))
        })
        .collect();
    let pointers: BTreeMap<String, String> = spec
        .fields
        .iter()
        .filter(|(_, mapped)| !mapped.starts_with('='))
        .map(|(name, mapped)| (name.clone(), mapped.clone()))
        .collect();
    let reserved_literal = [EXTERNAL_ID, PUBLISHED_AT]
        .into_iter()
        .find(|name| literals.contains_key(*name));
    if let Some(name) = reserved_literal {
        return Err(SourcesError::Shape(format!(
            "field {name} cannot be a literal"
        )));
    }
    let rows = match spec.format {
        Format::JsonRows => json_rows(&spec.rows, body)?
            .iter()
            .map(|row| row_values(&pointers, row))
            .collect(),
        Format::JsonColumns => json_columns(&spec.rows, &pointers, body)?,
        Format::Csv => csv_rows(&pointers, body)?,
        Format::Document => {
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
        let checked = match row {
            Ok(values) => read_row(spec, entity, payload_sha256, received_at, values, &literals),
            Err(reason) => Err(reason.clone()),
        };
        match checked {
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

/// The value of each mapped field in a `json_rows` row, by field name, a
/// pointer that finds nothing as `null`; a row that is not an object is
/// rejected with the reason `external_id`.
fn row_values(
    pointers: &BTreeMap<String, String>,
    row: &Value,
) -> Result<BTreeMap<String, Value>, String> {
    if !row.is_object() {
        return Err(EXTERNAL_ID.to_string());
    }
    let values = pointers
        .iter()
        .map(|(name, pointer)| {
            let value = row.pointer(pointer).cloned().unwrap_or(Value::Null);
            (name.clone(), value)
        })
        .collect();
    Ok(values)
}

/// The rows of a `json_columns` body: row `i` holds the `i`-th element of
/// each mapped array, by field name. The `rows` pointer must find an object,
/// every mapped pointer, read in that object, an array, and the mapped arrays
/// must be of one length.
fn json_columns(
    rows: &str,
    pointers: &BTreeMap<String, String>,
    body: &[u8],
) -> Result<Vec<Row>, SourcesError> {
    let value: Value = serde_json::from_slice(body)
        .map_err(|_| SourcesError::Shape("body is not JSON".to_string()))?;
    let object = match value.pointer(rows) {
        Some(found @ Value::Object(_)) => found,
        Some(other) => {
            return Err(SourcesError::Shape(format!(
                "rows pointer {rows:?} finds {}, not an object",
                json_type(other)
            )))
        }
        None => {
            return Err(SourcesError::Shape(format!(
                "rows pointer {rows:?} finds nothing"
            )))
        }
    };
    let columns = pointers
        .iter()
        .map(|(name, pointer)| match object.pointer(pointer) {
            Some(Value::Array(items)) => Ok((name, items)),
            Some(other) => Err(SourcesError::Shape(format!(
                "field pointer {pointer:?} finds {}, not an array",
                json_type(other)
            ))),
            None => Err(SourcesError::Shape(format!(
                "field pointer {pointer:?} finds nothing"
            ))),
        })
        .collect::<Result<Vec<_>, _>>()?;
    let length = columns.first().map_or(0, |(_, items)| items.len());
    if columns.iter().any(|(_, items)| items.len() != length) {
        return Err(SourcesError::Shape(
            "mapped arrays are of unequal length".to_string(),
        ));
    }
    let row_at = |index: usize| {
        let values = columns
            .iter()
            .map(|(name, items)| {
                let value = items.get(index).cloned().unwrap_or(Value::Null);
                (name.to_string(), value)
            })
            .collect();
        Ok(values)
    };
    Ok((0..length).map(row_at).collect())
}

/// The rows of a `csv` body: each data record holds, by field name, the text
/// of the cell in the mapped column (D-242). Lines that start with `#` before
/// the header are skipped; after the header such a line is a record. A record
/// whose cell count differs from the header's is rejected with the reason
/// `columns`.
fn csv_rows(columns: &BTreeMap<String, String>, body: &[u8]) -> Result<Vec<Row>, SourcesError> {
    let text = std::str::from_utf8(body)
        .map_err(|_| SourcesError::Shape("body is not UTF-8".to_string()))?;
    let mut rest = text;
    while rest.starts_with('#') {
        rest = match rest.find('\n') {
            Some(end) => &rest[end + 1..],
            None => "",
        };
    }
    let mut reader = csv::ReaderBuilder::new()
        .has_headers(false)
        .flexible(true)
        .from_reader(rest.as_bytes());
    let mut records = reader.records();
    let header = match records.next() {
        Some(Ok(header)) => header,
        Some(Err(_)) => return Err(SourcesError::Shape("header is not CSV".to_string())),
        None => return Err(SourcesError::Shape("body has no header".to_string())),
    };
    let positions = columns
        .iter()
        .map(
            |(name, column)| match header.iter().position(|cell| cell == column) {
                Some(position) => Ok((name, position)),
                None => Err(SourcesError::Shape(format!(
                    "header has no column {column:?}"
                ))),
            },
        )
        .collect::<Result<Vec<_>, _>>()?;
    let read_record = |record: csv::StringRecord| {
        if record.len() != header.len() {
            return Err(COLUMNS.to_string());
        }
        let values = positions
            .iter()
            .map(|(name, position)| {
                let cell = record.get(*position).unwrap_or_default();
                (name.to_string(), Value::String(cell.to_string()))
            })
            .collect();
        Ok(values)
    };
    records
        .map(|record| match record {
            Ok(record) => Ok(read_record(record)),
            Err(_) => Err(SourcesError::Shape("record is not CSV".to_string())),
        })
        .collect()
}

/// The record of one row, given the value of each mapped field by name and
/// the literal fields, or the name of the first mapped field that cannot be
/// used.
fn read_row(
    spec: &SourceCfg,
    entity: &str,
    payload_sha256: &str,
    received_at: DateTime<Utc>,
    values: &BTreeMap<String, Value>,
    literals: &BTreeMap<String, String>,
) -> Result<NewRecord, String> {
    let external_id = match values.get(EXTERNAL_ID).and_then(scalar_text) {
        Some(text) if !text.is_empty() => text,
        _ => return Err(EXTERNAL_ID.to_string()),
    };
    let published_at = match values.get(PUBLISHED_AT).and_then(scalar_text) {
        Some(text) => parse_instant(&text).ok_or_else(|| PUBLISHED_AT.to_string())?,
        None => return Err(PUBLISHED_AT.to_string()),
    };
    let mut fields = BTreeMap::new();
    let others = values
        .iter()
        .filter(|(name, _)| name.as_str() != EXTERNAL_ID && name.as_str() != PUBLISHED_AT);
    for (name, value) in others {
        if value.is_null() {
            continue;
        }
        match field_text(value) {
            Some(text) => fields.insert(name.clone(), text),
            None => return Err(name.clone()),
        };
    }
    fields.extend(
        literals
            .iter()
            .map(|(name, text)| (name.clone(), text.clone())),
    );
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

/// Describes a JSON body by keys and types only, one line per leaf, joined
/// with `\n`. A line is a JSON pointer, `: ` and the type: `string`, `number`,
/// `bool`, `null`, or `array[n]` with `n` its length. Only the first element
/// of an array is described; an object gives no line of its own. No value of
/// the body is written. A body that is not JSON is `SourcesError::Shape`.
pub fn shape(body: &[u8]) -> Result<String, SourcesError> {
    let value: Value = serde_json::from_slice(body)
        .map_err(|_| SourcesError::Shape("body is not JSON".to_string()))?;
    let mut lines = Vec::new();
    describe("", &value, &mut lines);
    Ok(lines.join("\n"))
}

/// Appends the lines of `value`, found at `pointer`, to `lines`.
fn describe(pointer: &str, value: &Value, lines: &mut Vec<String>) {
    match value {
        Value::Object(map) => {
            for (key, child) in map {
                let escaped = key.replace('~', "~0").replace('/', "~1");
                describe(&format!("{pointer}/{escaped}"), child, lines);
            }
        }
        Value::Array(items) => {
            lines.push(format!("{pointer}: array[{}]", items.len()));
            if let Some(first) = items.first() {
                describe(&format!("{pointer}/0"), first, lines);
            }
        }
        Value::String(_) => lines.push(format!("{pointer}: string")),
        Value::Number(_) => lines.push(format!("{pointer}: number")),
        Value::Bool(_) => lines.push(format!("{pointer}: bool")),
        Value::Null => lines.push(format!("{pointer}: null")),
    }
}
