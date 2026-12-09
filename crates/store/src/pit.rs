//! Point-in-time records: payloads, fetches and records.

use std::collections::BTreeMap;

use chrono::{DateTime, SecondsFormat, Utc};
use rusqlite::{params, OptionalExtension};

use crate::db::Store;
use crate::error::StoreError;

/// A received response body, stored once under its SHA-256.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewPayload<'a> {
    pub sha256: &'a str,
    pub source: &'a str,
    pub request_key: &'a str,
    pub received_at: DateTime<Utc>,
    pub body: &'a [u8],
}

/// One request to a source; `status` 0 is a transport failure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FetchLog<'a> {
    pub source: &'a str,
    pub request_key: &'a str,
    pub started_at: DateTime<Utc>,
    pub status: u16,
    pub sha256: Option<&'a str>,
    pub error: Option<&'a str>,
}

/// The kind of a stored record; its store text is the lower-case kind name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecordKind {
    Observation,
    Filing,
    Fundamental,
    Headline,
    Event,
    Document,
}

impl RecordKind {
    const ALL: [RecordKind; 6] = [
        RecordKind::Observation,
        RecordKind::Filing,
        RecordKind::Fundamental,
        RecordKind::Headline,
        RecordKind::Event,
        RecordKind::Document,
    ];

    /// The text stored in `records.kind`.
    pub fn as_str(self) -> &'static str {
        match self {
            RecordKind::Observation => "observation",
            RecordKind::Filing => "filing",
            RecordKind::Fundamental => "fundamental",
            RecordKind::Headline => "headline",
            RecordKind::Event => "event",
            RecordKind::Document => "document",
        }
    }

    /// The kind whose store text is exactly `text`; `None` for any other text.
    pub fn parse(text: &str) -> Option<RecordKind> {
        Self::ALL.into_iter().find(|k| k.as_str() == text)
    }
}

/// A record to store; `available_at`, `backfilled` and `content_sha256` are derived on put.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewRecord {
    pub source: String,
    pub kind: RecordKind,
    pub external_id: String,
    pub entity: String,
    pub published_at: Option<DateTime<Utc>>,
    pub received_at: DateTime<Utc>,
    pub payload_sha256: String,
    pub fields: BTreeMap<String, String>,
}

/// A stored row of `records`, one field per column.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordRow {
    pub id: i64,
    pub source: String,
    pub kind: RecordKind,
    pub external_id: String,
    pub entity: String,
    pub published_at: Option<DateTime<Utc>>,
    pub received_at: DateTime<Utc>,
    pub available_at: DateTime<Utc>,
    pub backfilled: bool,
    pub payload_sha256: String,
    pub content_sha256: String,
    pub fields_json: String,
}

/// The counts of one batch put: rows stored and exact repeats ignored.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PutStats {
    pub inserted: usize,
    pub duplicates: usize,
}

/// A point-in-time read of records of one kind available strictly before `cut`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordQuery<'a> {
    pub kind: RecordKind,
    pub entity: Option<&'a str>,
    pub cut: DateTime<Utc>,
    pub available_from: Option<DateTime<Utc>>,
    pub limit: u32,
}

/// An instant as RFC 3339 UTC with nine fractional digits, so text order is time order.
fn instant_text(t: DateTime<Utc>) -> String {
    t.to_rfc3339_opts(SecondsFormat::Nanos, true)
}

/// Decode text written by [`instant_text`].
fn text_instant(s: &str) -> Result<DateTime<Utc>, StoreError> {
    DateTime::parse_from_rfc3339(s)
        .map(|t| t.with_timezone(&Utc))
        .map_err(|e| StoreError::Codec(format!("invalid instant {s:?}: {e}")))
}

impl Store {
    /// Stores a payload under its hash. Returns false, and keeps the stored
    /// row, when the hash is stored already.
    pub fn put_payload(&self, p: &NewPayload) -> Result<bool, StoreError> {
        let changed = self.conn.execute(
            "INSERT INTO payloads (sha256, source, request_key, received_at, body)
             VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT (sha256) DO NOTHING",
            params![
                p.sha256,
                p.source,
                p.request_key,
                instant_text(p.received_at),
                p.body
            ],
        )?;
        Ok(changed == 1)
    }

    /// Appends one fetch row and returns its id.
    pub fn log_fetch(&self, f: &FetchLog) -> Result<i64, StoreError> {
        self.conn.execute(
            "INSERT INTO fetches (source, request_key, started_at, status, sha256, error)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                f.source,
                f.request_key,
                instant_text(f.started_at),
                i64::from(f.status),
                f.sha256,
                f.error
            ],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    /// The latest `started_at` among the status 200 fetches of the source and request key.
    pub fn last_fetch_ok(
        &self,
        source: &str,
        request_key: &str,
    ) -> Result<Option<DateTime<Utc>>, StoreError> {
        let latest: Option<String> = self.conn.query_row(
            "SELECT MAX(started_at) FROM fetches
             WHERE source = ?1 AND request_key = ?2 AND status = 200",
            params![source, request_key],
            |r| r.get(0),
        )?;
        latest.as_deref().map(text_instant).transpose()
    }

    /// The stored body of a payload, byte for byte; `None` for an unknown hash.
    pub fn payload(&self, sha256: &str) -> Result<Option<Vec<u8>>, StoreError> {
        Ok(self
            .conn
            .query_row(
                "SELECT body FROM payloads WHERE sha256 = ?1",
                params![sha256],
                |r| r.get(0),
            )
            .optional()?)
    }
}
