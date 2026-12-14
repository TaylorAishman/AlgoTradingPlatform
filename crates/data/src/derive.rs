//! Derives stored documents from stored records (architecture 6.4, 6.8).

use std::collections::BTreeMap;

use chrono::{DateTime, NaiveDate, Utc};
use pt_calendar::calendar::TradingCalendar;
use pt_calendar::cut::counting_session;
use pt_config::config::Config;
use pt_store::db::Store;
use pt_store::error::StoreError;
use pt_store::pit::{DocumentScope, NewDocument, RecordKind, RecordRow, ScopedDocument};
use pt_text::markup::strip_markup;
use pt_text::normalize::{clean, Cleaned, SANITIZER_VERSION};
use pt_text::novelty::novelty;
use pt_text::tf::{term_counts, TermCounts};
use pt_text::tokens::content_words;
use sha2::{Digest, Sha256};

use crate::error::DataError;

/// The cap of a headline document is `agent.max_text_chars` times this factor.
const HEADLINE_CAP_FACTOR: usize = 10;

/// A headline whose novelty against its prior is below this is stale (Arch 6.8).
const STALE_NOVELTY: f64 = 0.75;

/// The number of sessions before a headline's counting session whose
/// headlines form its prior (S167-F13).
const PRIOR_SESSIONS: usize = 5;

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
/// `skipped`. A headline document is marked as the duplicate of an earlier
/// headline document of the same entity and text, and as stale when its
/// novelty against the prior of five sessions is below 0.75.
pub fn derive(store: &Store, cfg: &Config, now: DateTime<Utc>) -> Result<DeriveReport, DataError> {
    let headline_cap = headline_cap(cfg)?;
    let doc_cap = doc_cap(cfg)?;
    let calendar = stored_calendar(store)?;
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
                    let cleaned = clean(raw.as_bytes(), headline_cap);
                    let text_sha256 = hex_sha256(cleaned.text.as_bytes());
                    let earlier = earlier_headlines(store, &record)?;
                    let duplicate_of = duplicate_of(&earlier, &text_sha256);
                    let stale = is_stale(calendar.as_ref(), &record, &cleaned.text, &earlier);
                    let added = put_row(
                        store,
                        &record,
                        &cleaned,
                        &text_sha256,
                        duplicate_of,
                        Some(stale),
                        now,
                    )?;
                    if added {
                        report.documents += 1;
                        if duplicate_of.is_some() {
                            report.duplicates += 1;
                        }
                    }
                }
                None => report.skipped += 1,
            }
        }
        if record.kind == RecordKind::Document {
            match store.payload(&record.payload_sha256)? {
                Some(body) => {
                    let text = strip_markup(&String::from_utf8_lossy(&body));
                    let cleaned = clean(text.as_bytes(), doc_cap);
                    let text_sha256 = hex_sha256(cleaned.text.as_bytes());
                    if put_row(store, &record, &cleaned, &text_sha256, None, None, now)? {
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

/// The stored calendar; `None` when the store holds no session.
fn stored_calendar(store: &Store) -> Result<Option<TradingCalendar>, DataError> {
    match store.calendar() {
        Ok(calendar) => Ok(Some(calendar)),
        Err(StoreError::NotFound(_)) => Ok(None),
        Err(e) => Err(e.into()),
    }
}

/// The headline documents of the entity of `record` available strictly
/// before it, ordered by `available_at` then id; per record only the row of
/// the greatest sanitiser version (Arch 6.8 "Document readers, exact").
fn earlier_headlines(store: &Store, record: &RecordRow) -> Result<Vec<ScopedDocument>, DataError> {
    let scope = DocumentScope {
        kind: RecordKind::Headline,
        entity: Some(&record.entity),
        available_from: None,
        cut: record.available_at,
        known_by: None,
    };
    let rows = store.documents_of(&scope)?;
    let greatest: BTreeMap<i64, u32> = rows.iter().fold(BTreeMap::new(), |mut greatest, row| {
        let version = greatest.entry(row.document.record_id).or_insert(0);
        *version = (*version).max(row.document.sanitizer_version);
        greatest
    });
    let latest = rows
        .into_iter()
        .filter(|row| {
            greatest.get(&row.document.record_id) == Some(&row.document.sanitizer_version)
        })
        .collect();
    Ok(latest)
}

/// The id of the first earlier document with the text hash `text_sha256`.
fn duplicate_of(earlier: &[ScopedDocument], text_sha256: &str) -> Option<i64> {
    for row in earlier {
        if row.document.text_sha256 == text_sha256 {
            return Some(row.document.id);
        }
    }
    None
}

/// True when the novelty of `text` against its prior is below 0.75. The
/// prior is the earlier documents without `duplicate_of` whose counting
/// session is one of the five sessions before the counting session of
/// `record`. Without a calendar or a counting session the prior is empty.
fn is_stale(
    calendar: Option<&TradingCalendar>,
    record: &RecordRow,
    text: &str,
    earlier: &[ScopedDocument],
) -> bool {
    let session = calendar.and_then(|calendar| counting_session(calendar, record.available_at));
    let prior: Vec<TermCounts> = match (calendar, session) {
        (Some(calendar), Some(session)) => {
            let sessions = sessions_before(calendar, session);
            earlier
                .iter()
                .filter(|row| row.document.duplicate_of.is_none())
                .filter(|row| {
                    let counted = counting_session(calendar, row.document.available_at);
                    counted.is_some_and(|day| sessions.contains(&day))
                })
                .map(|row| term_counts(&content_words(&row.document.text)))
                .collect()
        }
        _ => Vec::new(),
    };
    let doc = term_counts(&content_words(text));
    novelty(&doc, &prior) < STALE_NOVELTY
}

/// The up to five stored sessions before `session`, latest first.
fn sessions_before(calendar: &TradingCalendar, session: NaiveDate) -> Vec<NaiveDate> {
    let mut sessions = Vec::new();
    let mut current = session;
    while sessions.len() < PRIOR_SESSIONS {
        match calendar.prev_session(current) {
            Some(previous) => {
                sessions.push(previous);
                current = previous;
            }
            None => break,
        }
    }
    sessions
}

/// Stores `cleaned` as the document of `record`; true when a row was added.
fn put_row(
    store: &Store,
    record: &RecordRow,
    cleaned: &Cleaned,
    text_sha256: &str,
    duplicate_of: Option<i64>,
    stale: Option<bool>,
    now: DateTime<Utc>,
) -> Result<bool, DataError> {
    let document = NewDocument {
        record_id: record.id,
        sanitizer_version: SANITIZER_VERSION,
        text: &cleaned.text,
        text_sha256,
        truncated: cleaned.truncated,
        duplicate_of,
        stale,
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
