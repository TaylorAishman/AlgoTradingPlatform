//! Derives stored documents from stored records (architecture 6.4, 6.8).

use std::collections::BTreeMap;

use chrono::{DateTime, Utc};
use pt_config::config::Config;
use pt_store::db::Store;
use pt_store::pit::{NewDocument, RecordKind, RecordRow};
use pt_text::markup::strip_markup;
use pt_text::normalize::{clean, SANITIZER_VERSION};
use sha2::{Digest, Sha256};

use crate::error::DataError;

/// The cap of a headline document is `agent.max_text_chars` times this factor.
const HEADLINE_CAP_FACTOR: usize = 10;

/// The counts of one `derive` run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeriveReport {
    pub documents: usize,
    pub duplicates: usize,
    pub features: usize,
    pub skipped: usize,
}

/// Stores one cleaned document of the current sanitiser version for each
/// headline or document record that has none. A headline record without a
/// field `text`, and a document record whose payload is not stored, count in
/// `skipped`.
pub fn derive(store: &Store, cfg: &Config, now: DateTime<Utc>) -> Result<DeriveReport, DataError> {
    let headline_cap = headline_cap(cfg)?;
    let doc_cap = doc_cap(cfg)?;
    let mut report = DeriveReport {
        documents: 0,
        duplicates: 0,
        features: 0,
        skipped: 0,
    };
    for record in store.records_without_document(SANITIZER_VERSION)? {
        if record.kind == RecordKind::Headline {
            match headline_text(&record) {
                Some(raw) => {
                    if put_cleaned_document(store, &record, raw.as_bytes(), headline_cap, now)? {
                        report.documents += 1;
                    }
                }
                None => report.skipped += 1,
            }
        }
        if record.kind == RecordKind::Document {
            match store.payload(&record.payload_sha256)? {
                Some(body) => {
                    let text = strip_markup(&String::from_utf8_lossy(&body));
                    if put_cleaned_document(store, &record, text.as_bytes(), doc_cap, now)? {
                        report.documents += 1;
                    }
                }
                None => report.skipped += 1,
            }
        }
    }
    Ok(report)
}

/// `tools.doc_max_chars`, the length cap of a filing document.
fn doc_cap(cfg: &Config) -> Result<usize, DataError> {
    usize::try_from(cfg.tools.doc_max_chars)
        .map_err(|_| DataError::Invalid("tools.doc_max_chars does not fit usize".to_string()))
}

/// `agent.max_text_chars * 10`, the length cap of a headline document.
fn headline_cap(cfg: &Config) -> Result<usize, DataError> {
    let max_text_chars = usize::try_from(cfg.agent.max_text_chars)
        .map_err(|_| DataError::Invalid("agent.max_text_chars does not fit usize".to_string()))?;
    max_text_chars
        .checked_mul(HEADLINE_CAP_FACTOR)
        .ok_or_else(|| DataError::Invalid("agent.max_text_chars * 10 overflows".to_string()))
}

/// The field `text` of a record; `None` when the field is absent or the
/// stored fields are not a JSON object of strings.
fn headline_text(record: &RecordRow) -> Option<String> {
    let parsed: Result<BTreeMap<String, String>, _> = serde_json::from_str(&record.fields_json);
    match parsed {
        Ok(mut fields) => fields.remove("text"),
        Err(_) => None,
    }
}

/// Cleans `raw` and stores it as the document of `record`; true when a row
/// was added.
fn put_cleaned_document(
    store: &Store,
    record: &RecordRow,
    raw: &[u8],
    cap: usize,
    now: DateTime<Utc>,
) -> Result<bool, DataError> {
    let cleaned = clean(raw, cap);
    let text_sha256 = hex_sha256(cleaned.text.as_bytes());
    let document = NewDocument {
        record_id: record.id,
        sanitizer_version: SANITIZER_VERSION,
        text: &cleaned.text,
        text_sha256: &text_sha256,
        truncated: cleaned.truncated,
        duplicate_of: None,
        stale: None,
        available_at: record.available_at,
        computed_at: now,
    };
    Ok(store.put_document(&document)?)
}

/// The lowercase hex SHA-256 of `bytes`.
fn hex_sha256(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}
