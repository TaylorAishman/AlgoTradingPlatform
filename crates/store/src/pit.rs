//! Point-in-time records: payloads, fetches and records.

use std::collections::BTreeMap;

use chrono::{DateTime, SecondsFormat, Utc};
use rusqlite::{params, OptionalExtension, Row, Statement};
use sha2::{Digest, Sha256};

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

/// The compact JSON of `fields`, keys in byte order, with its lowercase hex SHA-256.
fn fields_json_and_hash(fields: &BTreeMap<String, String>) -> Result<(String, String), StoreError> {
    let json = serde_json::to_string(fields)
        .map_err(|e| StoreError::Codec(format!("fields to json: {e}")))?;
    let hash = Sha256::digest(json.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    Ok((json, hash))
}

/// Inserts one record with its derived columns; returns the number of rows stored.
fn insert_record(
    first_fetch: &mut Statement,
    insert: &mut Statement,
    r: &NewRecord,
) -> Result<usize, StoreError> {
    let first: Option<String> = first_fetch.query_row(params![r.source, 200], |row| row.get(0))?;
    let first = first.as_deref().map(text_instant).transpose()?;
    let available_at = r
        .published_at
        .map_or(r.received_at, |p| p.max(r.received_at));
    let backfilled = matches!((r.published_at, first), (Some(p), Some(f)) if p < f);
    let (fields_json, content_sha256) = fields_json_and_hash(&r.fields)?;
    Ok(insert.execute(params![
        r.source,
        r.kind.as_str(),
        r.external_id,
        r.entity,
        r.published_at.map(instant_text),
        instant_text(r.received_at),
        instant_text(available_at),
        i64::from(backfilled),
        r.payload_sha256,
        content_sha256,
        fields_json
    ])?)
}

/// Decodes one `records` row selected with the columns of [`RecordRow`] in field order.
fn record_row(row: &Row) -> Result<RecordRow, StoreError> {
    let kind: String = row.get(2)?;
    let kind = RecordKind::parse(&kind)
        .ok_or_else(|| StoreError::Codec(format!("unknown record kind {kind:?}")))?;
    let published_at: Option<String> = row.get(5)?;
    let received_at: String = row.get(6)?;
    let available_at: String = row.get(7)?;
    let backfilled: i64 = row.get(8)?;
    Ok(RecordRow {
        id: row.get(0)?,
        source: row.get(1)?,
        kind,
        external_id: row.get(3)?,
        entity: row.get(4)?,
        published_at: published_at.as_deref().map(text_instant).transpose()?,
        received_at: text_instant(&received_at)?,
        available_at: text_instant(&available_at)?,
        backfilled: backfilled != 0,
        payload_sha256: row.get(9)?,
        content_sha256: row.get(10)?,
        fields_json: row.get(11)?,
    })
}

impl Store {
    /// Stores a batch of records in one transaction, all or none. `available_at` is the
    /// later of `published_at` and `received_at`; `backfilled` is set when `published_at`
    /// is strictly before the earliest `started_at` of the source's status-200 fetches, and
    /// is 0 when the source has no such fetch. A record equal to a stored one in source,
    /// kind, `external_id` and `content_sha256` is not stored and is counted in `duplicates`.
    /// A batch with an empty `external_id` is refused whole with `StoreError::Invalid`.
    pub fn put_records(&self, rows: &[NewRecord]) -> Result<PutStats, StoreError> {
        if let Some(i) = rows.iter().position(|r| r.external_id.is_empty()) {
            return Err(StoreError::Invalid(format!(
                "record {i} of the batch has an empty external_id"
            )));
        }
        let tx = self.conn.unchecked_transaction()?;
        let inserted = {
            let mut first_fetch = tx
                .prepare("SELECT MIN(started_at) FROM fetches WHERE source = ?1 AND status = ?2")?;
            let mut insert = tx.prepare(
                "INSERT INTO records
                 (source, kind, external_id, entity, published_at, received_at, available_at,
                  backfilled, payload_sha256, content_sha256, fields_json)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)
                 ON CONFLICT (source, kind, external_id, content_sha256) DO NOTHING",
            )?;
            rows.iter()
                .map(|r| insert_record(&mut first_fetch, &mut insert, r))
                .sum::<Result<usize, StoreError>>()?
        };
        tx.commit()?;
        Ok(PutStats {
            inserted,
            duplicates: rows.len() - inserted,
        })
    }

    /// The records of `q.kind` with `available_at` strictly before `q.cut` and at or after
    /// `q.available_from`, of `q.entity` when set: the latest `q.limit` rows, ordered by
    /// `available_at` then `id`.
    pub fn records_before(&self, q: &RecordQuery) -> Result<Vec<RecordRow>, StoreError> {
        let mut stmt = self.conn.prepare(
            "SELECT * FROM (
                 SELECT id, source, kind, external_id, entity, published_at, received_at,
                        available_at, backfilled, payload_sha256, content_sha256, fields_json
                 FROM records
                 WHERE kind = ?1
                   AND (?2 IS NULL OR entity = ?2)
                   AND available_at < ?3
                   AND (?4 IS NULL OR available_at >= ?4)
                 ORDER BY available_at DESC, id DESC
                 LIMIT ?5)
             ORDER BY available_at, id",
        )?;
        let rows = stmt.query_and_then(
            params![
                q.kind.as_str(),
                q.entity,
                instant_text(q.cut),
                q.available_from.map(instant_text),
                i64::from(q.limit)
            ],
            record_row,
        )?;
        rows.collect()
    }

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
