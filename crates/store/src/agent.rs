//! Agent records: context bundles, model calls and proposals.

use chrono::{DateTime, NaiveDate, SecondsFormat, Utc};
use rusqlite::params;

use crate::db::Store;
use crate::error::StoreError;

/// A context bundle to store once under its SHA-256 (R-721).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewBundle<'a> {
    pub sha256: &'a str,
    pub agent_id: &'a str,
    pub session: NaiveDate,
    pub cut_at: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
    pub version: u32,
    pub body: &'a [u8],
}

/// A stored context bundle, with its body byte for byte.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BundleRow {
    pub sha256: String,
    pub agent_id: String,
    pub session: NaiveDate,
    pub cut_at: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
    pub version: u32,
    pub body: Vec<u8>,
}

/// The one instant writer of this module (ST-03): RFC 3339 UTC with `Z`,
/// nanoseconds kept so a read gives back the instant written.
fn instant_to_text(t: DateTime<Utc>) -> String {
    t.to_rfc3339_opts(SecondsFormat::Nanos, true)
}

fn text_to_instant(s: &str) -> Result<DateTime<Utc>, StoreError> {
    DateTime::parse_from_rfc3339(s)
        .map(|t| t.with_timezone(&Utc))
        .map_err(|e| StoreError::Codec(format!("invalid instant {s:?}: {e}")))
}

fn date_to_text(d: NaiveDate) -> String {
    d.format("%Y-%m-%d").to_string()
}

fn text_to_date(s: &str) -> Result<NaiveDate, StoreError> {
    NaiveDate::parse_from_str(s, "%Y-%m-%d")
        .map_err(|e| StoreError::Codec(format!("invalid date {s:?}: {e}")))
}

/// The columns of `bundles` as read, before decoding.
type RawBundle = (String, String, String, String, String, i64, Vec<u8>);

fn decode_bundle(raw: RawBundle) -> Result<BundleRow, StoreError> {
    let (sha256, agent_id, session, cut_at, created_at, version, body) = raw;
    let version = u32::try_from(version)
        .map_err(|_| StoreError::Codec(format!("invalid bundle version {version}")))?;
    Ok(BundleRow {
        sha256,
        agent_id,
        session: text_to_date(&session)?,
        cut_at: text_to_instant(&cut_at)?,
        created_at: text_to_instant(&created_at)?,
        version,
        body,
    })
}

impl Store {
    /// Stores a context bundle under its hash. Returns false, and changes
    /// nothing, when a bundle with that hash is stored already.
    pub fn put_bundle(&self, b: &NewBundle) -> Result<bool, StoreError> {
        let changed = self.conn.execute(
            "INSERT INTO bundles (sha256, agent_id, session, cut_at, created_at, version, body)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
             ON CONFLICT (sha256) DO NOTHING",
            params![
                b.sha256,
                b.agent_id,
                date_to_text(b.session),
                instant_to_text(b.cut_at),
                instant_to_text(b.created_at),
                i64::from(b.version),
                b.body,
            ],
        )?;
        Ok(changed == 1)
    }

    /// The stored bundles, of one agent when `agent_id` is given, ordered by
    /// session then hash.
    pub fn bundles(&self, agent_id: Option<&str>) -> Result<Vec<BundleRow>, StoreError> {
        let mut stmt = self.conn.prepare(
            "SELECT sha256, agent_id, session, cut_at, created_at, version, body
             FROM bundles
             WHERE ?1 IS NULL OR agent_id = ?1
             ORDER BY session, sha256",
        )?;
        let raws = stmt.query_map(params![agent_id], |r| {
            Ok((
                r.get(0)?,
                r.get(1)?,
                r.get(2)?,
                r.get(3)?,
                r.get(4)?,
                r.get(5)?,
                r.get(6)?,
            ))
        })?;
        raws.map(|raw| decode_bundle(raw?)).collect()
    }
}
