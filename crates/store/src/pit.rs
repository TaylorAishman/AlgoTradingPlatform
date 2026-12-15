//! Point-in-time records: payloads, fetches, records, documents, features, universe
//! snapshots and text models.

use std::collections::BTreeMap;

use chrono::{DateTime, NaiveDate, SecondsFormat, Utc};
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

/// A sanitised document derived from one record by one sanitiser version.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewDocument<'a> {
    pub record_id: i64,
    pub sanitizer_version: u32,
    pub text: &'a str,
    pub text_sha256: &'a str,
    pub truncated: bool,
    pub duplicate_of: Option<i64>,
    pub stale: Option<bool>,
    pub available_at: DateTime<Utc>,
    pub computed_at: DateTime<Utc>,
}

/// A stored row of `documents`, one field per column.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentRow {
    pub id: i64,
    pub record_id: i64,
    pub sanitizer_version: u32,
    pub text: String,
    pub text_sha256: String,
    pub truncated: bool,
    pub duplicate_of: Option<i64>,
    pub stale: Option<bool>,
    pub available_at: DateTime<Utc>,
    pub computed_at: DateTime<Utc>,
}

/// One computed feature value of an entity for a period, from inputs of the given hash.
#[derive(Debug, Clone, PartialEq)]
pub struct NewFeature<'a> {
    pub entity: &'a str,
    pub name: &'a str,
    pub version: u32,
    pub period: &'a str,
    pub value: f64,
    pub available_at: DateTime<Utc>,
    pub computed_at: DateTime<Utc>,
    pub inputs_sha256: &'a str,
}

/// A stored row of `features`, one field per column.
#[derive(Debug, Clone, PartialEq)]
pub struct FeatureRow {
    pub id: i64,
    pub entity: String,
    pub name: String,
    pub version: u32,
    pub period: String,
    pub value: f64,
    pub available_at: DateTime<Utc>,
    pub computed_at: DateTime<Utc>,
    pub inputs_sha256: String,
}

/// A point-in-time read of documents available strictly before `cut` and,
/// when `known_by` is set, computed at or before it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentQuery {
    pub cut: DateTime<Utc>,
    pub known_by: Option<DateTime<Utc>>,
}

/// A point-in-time read of the documents of the records of one kind: `available_at` in
/// `[available_from, cut)` and, when `known_by` is set, `computed_at` at or before it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentScope<'a> {
    pub kind: RecordKind,
    pub entity: Option<&'a str>,
    pub available_from: Option<DateTime<Utc>>,
    pub cut: DateTime<Utc>,
    pub known_by: Option<DateTime<Utc>>,
}

/// A stored document with the `entity`, `external_id` and `fields_json` of its record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScopedDocument {
    pub document: DocumentRow,
    pub entity: String,
    pub external_id: String,
    pub fields_json: String,
}

/// One symbol of the universe on a date; `kind` is the text `etf` or `stock`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UniverseMember {
    pub symbol: String,
    pub kind: String,
    pub tradable: bool,
}

/// A fitted text model to store; one field per column of `text_models` but `id`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewTextModel<'a> {
    pub name: &'a str,
    pub version: u32,
    pub fitted_through: NaiveDate,
    pub params_json: &'a str,
    pub body_json: &'a str,
    pub n_articles: u32,
    pub created_at: DateTime<Utc>,
}

/// A stored row of `text_models`, one field per column.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextModelRow {
    pub id: i64,
    pub name: String,
    pub version: u32,
    pub fitted_through: NaiveDate,
    pub params_json: String,
    pub body_json: String,
    pub n_articles: u32,
    pub created_at: DateTime<Utc>,
}

/// A date as `YYYY-MM-DD`, so text order is date order.
fn date_text(d: NaiveDate) -> String {
    d.format("%Y-%m-%d").to_string()
}

/// Decode text written by [`date_text`].
fn text_date(s: &str) -> Result<NaiveDate, StoreError> {
    NaiveDate::parse_from_str(s, "%Y-%m-%d")
        .map_err(|e| StoreError::Codec(format!("invalid date {s:?}: {e}")))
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

/// Decodes one `documents` row selected with the columns of [`DocumentRow`] in field order.
fn document_row(row: &Row) -> Result<DocumentRow, StoreError> {
    let sanitizer_version: i64 = row.get(2)?;
    let sanitizer_version = u32::try_from(sanitizer_version)
        .map_err(|_| StoreError::Codec(format!("invalid sanitizer_version {sanitizer_version}")))?;
    let truncated: i64 = row.get(5)?;
    let stale: Option<i64> = row.get(7)?;
    let available_at: String = row.get(8)?;
    let computed_at: String = row.get(9)?;
    Ok(DocumentRow {
        id: row.get(0)?,
        record_id: row.get(1)?,
        sanitizer_version,
        text: row.get(3)?,
        text_sha256: row.get(4)?,
        truncated: truncated != 0,
        duplicate_of: row.get(6)?,
        stale: stale.map(|v| v != 0),
        available_at: text_instant(&available_at)?,
        computed_at: text_instant(&computed_at)?,
    })
}

/// Decodes one row selected with the columns of [`DocumentRow`] in field order followed
/// by the `entity`, `external_id` and `fields_json` of its record.
fn scoped_document(row: &Row) -> Result<ScopedDocument, StoreError> {
    Ok(ScopedDocument {
        document: document_row(row)?,
        entity: row.get(10)?,
        external_id: row.get(11)?,
        fields_json: row.get(12)?,
    })
}

/// Decodes one `universe_snapshots` row selected as `symbol, kind, tradable`.
fn universe_member(row: &Row) -> Result<UniverseMember, StoreError> {
    let tradable: i64 = row.get(2)?;
    Ok(UniverseMember {
        symbol: row.get(0)?,
        kind: row.get(1)?,
        tradable: tradable != 0,
    })
}

/// Decodes one `features` row selected with the columns of [`FeatureRow`] in field order.
fn feature_row(row: &Row) -> Result<FeatureRow, StoreError> {
    let version: i64 = row.get(3)?;
    let version = u32::try_from(version)
        .map_err(|_| StoreError::Codec(format!("invalid version {version}")))?;
    let available_at: String = row.get(6)?;
    let computed_at: String = row.get(7)?;
    Ok(FeatureRow {
        id: row.get(0)?,
        entity: row.get(1)?,
        name: row.get(2)?,
        version,
        period: row.get(4)?,
        value: row.get(5)?,
        available_at: text_instant(&available_at)?,
        computed_at: text_instant(&computed_at)?,
        inputs_sha256: row.get(8)?,
    })
}

/// Decodes one `text_models` row selected with the columns of [`TextModelRow`] in field order.
fn text_model_row(row: &Row) -> Result<TextModelRow, StoreError> {
    let version: i64 = row.get(2)?;
    let version = u32::try_from(version)
        .map_err(|_| StoreError::Codec(format!("invalid version {version}")))?;
    let fitted_through: String = row.get(3)?;
    let n_articles: i64 = row.get(6)?;
    let n_articles = u32::try_from(n_articles)
        .map_err(|_| StoreError::Codec(format!("invalid n_articles {n_articles}")))?;
    let created_at: String = row.get(7)?;
    Ok(TextModelRow {
        id: row.get(0)?,
        name: row.get(1)?,
        version,
        fitted_through: text_date(&fitted_through)?,
        params_json: row.get(4)?,
        body_json: row.get(5)?,
        n_articles,
        created_at: text_instant(&created_at)?,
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

    /// The latest `started_at` among the status 200 fetches of the source, over every
    /// request key (D-328).
    pub fn last_source_fetch_ok(&self, source: &str) -> Result<Option<DateTime<Utc>>, StoreError> {
        let latest: Option<String> = self.conn.query_row(
            "SELECT MAX(started_at) FROM fetches
             WHERE source = ?1 AND status = 200",
            params![source],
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

    /// The records that have no document of `sanitizer_version`, ordered by `id`.
    pub fn records_without_document(
        &self,
        sanitizer_version: u32,
    ) -> Result<Vec<RecordRow>, StoreError> {
        let mut stmt = self.conn.prepare(
            "SELECT id, source, kind, external_id, entity, published_at, received_at,
                    available_at, backfilled, payload_sha256, content_sha256, fields_json
             FROM records AS r
             WHERE NOT EXISTS (
                 SELECT 1 FROM documents AS d
                 WHERE d.record_id = r.id AND d.sanitizer_version = ?1)
             ORDER BY id",
        )?;
        let rows = stmt.query_and_then(params![i64::from(sanitizer_version)], record_row)?;
        rows.collect()
    }

    /// Stores one document. Returns false, and keeps the stored row, when a
    /// document of the same record and sanitiser version is stored already.
    pub fn put_document(&self, d: &NewDocument) -> Result<bool, StoreError> {
        let changed = self.conn.execute(
            "INSERT INTO documents
             (record_id, sanitizer_version, text, text_sha256, truncated, duplicate_of,
              stale, available_at, computed_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
             ON CONFLICT (record_id, sanitizer_version) DO NOTHING",
            params![
                d.record_id,
                i64::from(d.sanitizer_version),
                d.text,
                d.text_sha256,
                i64::from(d.truncated),
                d.duplicate_of,
                d.stale.map(i64::from),
                instant_text(d.available_at),
                instant_text(d.computed_at)
            ],
        )?;
        Ok(changed == 1)
    }

    /// The documents with `available_at` strictly before `q.cut` and, when
    /// `q.known_by` is set, `computed_at` at or before it; ordered by
    /// `available_at` then `id`.
    pub fn documents_before(&self, q: &DocumentQuery) -> Result<Vec<DocumentRow>, StoreError> {
        let mut stmt = self.conn.prepare(
            "SELECT id, record_id, sanitizer_version, text, text_sha256, truncated,
                    duplicate_of, stale, available_at, computed_at
             FROM documents
             WHERE available_at < ?1
               AND (?2 IS NULL OR computed_at <= ?2)
             ORDER BY available_at, id",
        )?;
        let rows = stmt.query_and_then(
            params![instant_text(q.cut), q.known_by.map(instant_text)],
            document_row,
        )?;
        rows.collect()
    }

    /// The documents of the records of `q.kind`, of `q.entity` when set, with the
    /// document's `available_at` strictly before `q.cut` and at or after `q.available_from`
    /// and, when `q.known_by` is set, `computed_at` at or before it; every sanitiser version
    /// and duplicate, ordered by `available_at` then `id`.
    pub fn documents_of(&self, q: &DocumentScope) -> Result<Vec<ScopedDocument>, StoreError> {
        let mut stmt = self.conn.prepare(
            "SELECT d.id, d.record_id, d.sanitizer_version, d.text, d.text_sha256, d.truncated,
                    d.duplicate_of, d.stale, d.available_at, d.computed_at,
                    r.entity, r.external_id, r.fields_json
             FROM documents AS d
             JOIN records AS r ON d.record_id = r.id
             WHERE r.kind = ?1
               AND (?2 IS NULL OR r.entity = ?2)
               AND d.available_at < ?3
               AND (?4 IS NULL OR d.available_at >= ?4)
               AND (?5 IS NULL OR d.computed_at <= ?5)
             ORDER BY d.available_at, d.id",
        )?;
        let rows = stmt.query_and_then(
            params![
                q.kind.as_str(),
                q.entity,
                instant_text(q.cut),
                q.available_from.map(instant_text),
                q.known_by.map(instant_text)
            ],
            scoped_document,
        )?;
        rows.collect()
    }

    /// Stores a batch of features in one transaction, all or none. A feature equal to a
    /// stored one in entity, name, version, period and `inputs_sha256` is not stored and is
    /// counted in `duplicates`. A batch holding a value that is not finite is refused whole
    /// with `StoreError::Invalid`.
    pub fn put_features(&self, rows: &[NewFeature]) -> Result<PutStats, StoreError> {
        if let Some(i) = rows.iter().position(|f| !f.value.is_finite()) {
            return Err(StoreError::Invalid(format!(
                "feature {i} of the batch has a value that is not finite"
            )));
        }
        let tx = self.conn.unchecked_transaction()?;
        let inserted = {
            let mut insert = tx.prepare(
                "INSERT INTO features
                 (entity, name, version, period, value, available_at, computed_at, inputs_sha256)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
                 ON CONFLICT (entity, name, version, period, inputs_sha256) DO NOTHING",
            )?;
            rows.iter()
                .map(|f| {
                    Ok(insert.execute(params![
                        f.entity,
                        f.name,
                        i64::from(f.version),
                        f.period,
                        f.value,
                        instant_text(f.available_at),
                        instant_text(f.computed_at),
                        f.inputs_sha256
                    ])?)
                })
                .sum::<Result<usize, StoreError>>()?
        };
        tx.commit()?;
        Ok(PutStats {
            inserted,
            duplicates: rows.len() - inserted,
        })
    }

    /// Every version of the features of `entity` and `name` with, when `known_by` is set,
    /// `computed_at` at or before it; ordered by `available_at` then `id`.
    pub fn features_known(
        &self,
        entity: &str,
        name: &str,
        known_by: Option<DateTime<Utc>>,
    ) -> Result<Vec<FeatureRow>, StoreError> {
        let mut stmt = self.conn.prepare(
            "SELECT id, entity, name, version, period, value, available_at, computed_at,
                    inputs_sha256
             FROM features
             WHERE entity = ?1
               AND name = ?2
               AND (?3 IS NULL OR computed_at <= ?3)
             ORDER BY available_at, id",
        )?;
        let rows = stmt.query_and_then(
            params![entity, name, known_by.map(instant_text)],
            feature_row,
        )?;
        rows.collect()
    }

    /// Stores the universe of `date` in one transaction, all or none, and returns the
    /// number of rows stored. A date that is stored already is not written again: its
    /// rows are kept and the call returns 0.
    pub fn put_universe_snapshot(
        &self,
        date: NaiveDate,
        rows: &[UniverseMember],
    ) -> Result<usize, StoreError> {
        let date = date_text(date);
        let tx = self.conn.unchecked_transaction()?;
        let stored: bool = tx.query_row(
            "SELECT EXISTS (SELECT 1 FROM universe_snapshots WHERE date = ?1)",
            params![date],
            |r| r.get(0),
        )?;
        if stored {
            return Ok(0);
        }
        let inserted = {
            let mut insert = tx.prepare(
                "INSERT INTO universe_snapshots (date, symbol, kind, tradable)
                 VALUES (?1, ?2, ?3, ?4)",
            )?;
            rows.iter()
                .map(|m| {
                    Ok(insert.execute(params![date, m.symbol, m.kind, i64::from(m.tradable)])?)
                })
                .sum::<Result<usize, StoreError>>()?
        };
        tx.commit()?;
        Ok(inserted)
    }

    /// The universe stored for `date`, ordered by symbol; empty when the date is not stored.
    pub fn universe_on(&self, date: NaiveDate) -> Result<Vec<UniverseMember>, StoreError> {
        let mut stmt = self.conn.prepare(
            "SELECT symbol, kind, tradable
             FROM universe_snapshots
             WHERE date = ?1
             ORDER BY symbol",
        )?;
        let rows = stmt.query_and_then(params![date_text(date)], universe_member)?;
        rows.collect()
    }

    /// The earliest stored universe date; `None` when no snapshot is stored.
    pub fn first_universe_date(&self) -> Result<Option<NaiveDate>, StoreError> {
        let first: Option<String> =
            self.conn
                .query_row("SELECT MIN(date) FROM universe_snapshots", [], |r| r.get(0))?;
        first.as_deref().map(text_date).transpose()
    }

    /// Stores a fitted text model; returns false, and keeps the stored row, when a model
    /// of the same name, version and `fitted_through` is stored already.
    pub fn put_text_model(&self, m: &NewTextModel) -> Result<bool, StoreError> {
        let changed = self.conn.execute(
            "INSERT INTO text_models
             (name, version, fitted_through, params_json, body_json, n_articles, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
             ON CONFLICT (name, version, fitted_through) DO NOTHING",
            params![
                m.name,
                i64::from(m.version),
                date_text(m.fitted_through),
                m.params_json,
                m.body_json,
                i64::from(m.n_articles),
                instant_text(m.created_at)
            ],
        )?;
        Ok(changed == 1)
    }

    /// The model of `name` with the greatest `fitted_through` strictly before `session`
    /// among those with `created_at` at or before `known_by` (no limit when `None`).
    /// Among models fitted through the same date: the highest version, then the highest id.
    pub fn text_model_before(
        &self,
        name: &str,
        session: NaiveDate,
        known_by: Option<DateTime<Utc>>,
    ) -> Result<Option<TextModelRow>, StoreError> {
        let mut stmt = self.conn.prepare(
            "SELECT id, name, version, fitted_through, params_json, body_json, n_articles,
                    created_at
             FROM text_models
             WHERE name = ?1
               AND fitted_through < ?2
               AND (?3 IS NULL OR created_at <= ?3)
             ORDER BY fitted_through DESC, version DESC, id DESC
             LIMIT 1",
        )?;
        let mut rows = stmt.query_and_then(
            params![name, date_text(session), known_by.map(instant_text)],
            text_model_row,
        )?;
        rows.next().transpose()
    }
}
