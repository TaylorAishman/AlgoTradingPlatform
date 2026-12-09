//! Point-in-time records: payloads, fetches and records.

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
