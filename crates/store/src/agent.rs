//! Agent records: context bundles, model calls and proposals.

use chrono::{DateTime, NaiveDate, SecondsFormat, Utc};
use rusqlite::{params, OptionalExtension};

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

/// A model request and its reply, to log as one row (R-722).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewModelCall<'a> {
    pub agent_id: &'a str,
    pub session: NaiveDate,
    pub seed: i64,
    pub turn: u32,
    pub bundle_sha256: &'a str,
    pub prompt_sha256: &'a str,
    pub request_json: &'a str,
    pub response_json: Option<&'a str>,
    pub status: &'a str,
    pub prompt_tokens: u32,
    pub completion_tokens: u32,
    pub latency_ms: u64,
    pub created_at: DateTime<Utc>,
}

/// A logged model call.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelCallRow {
    pub id: i64,
    pub agent_id: String,
    pub session: NaiveDate,
    pub seed: i64,
    pub turn: u32,
    pub bundle_sha256: String,
    pub prompt_sha256: String,
    pub request_json: String,
    pub response_json: Option<String>,
    pub status: String,
    pub prompt_tokens: u32,
    pub completion_tokens: u32,
    pub latency_ms: u64,
    pub created_at: DateTime<Utc>,
}

/// A proposal to store once per agent, session and seed (R-723).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewProposal<'a> {
    pub agent_id: &'a str,
    pub session: NaiveDate,
    pub seed: i64,
    pub bundle_sha256: &'a str,
    pub status: &'a str,
    pub reason: Option<&'a str>,
    pub allocation_json: Option<&'a str>,
    pub allocatable_json: &'a str,
    pub created_at: DateTime<Utc>,
}

/// A stored proposal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProposalRow {
    pub id: i64,
    pub agent_id: String,
    pub session: NaiveDate,
    pub seed: i64,
    pub bundle_sha256: String,
    pub status: String,
    pub reason: Option<String>,
    pub allocation_json: Option<String>,
    pub allocatable_json: String,
    pub created_at: DateTime<Utc>,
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

/// The columns of `model_calls` as read, before decoding.
type RawModelCall = (
    i64,
    String,
    String,
    i64,
    i64,
    String,
    String,
    String,
    Option<String>,
    String,
    i64,
    i64,
    i64,
    String,
);

/// Reads a stored count into a `u32` field; a value outside `u32` is `Codec`.
fn count_to_u32(column: &str, value: i64) -> Result<u32, StoreError> {
    u32::try_from(value).map_err(|_| StoreError::Codec(format!("invalid {column} {value}")))
}

fn decode_model_call(raw: RawModelCall) -> Result<ModelCallRow, StoreError> {
    let (
        id,
        agent_id,
        session,
        seed,
        turn,
        bundle_sha256,
        prompt_sha256,
        request_json,
        response_json,
        status,
        prompt_tokens,
        completion_tokens,
        latency_ms,
        created_at,
    ) = raw;
    let latency_ms = u64::try_from(latency_ms)
        .map_err(|_| StoreError::Codec(format!("invalid latency_ms {latency_ms}")))?;
    Ok(ModelCallRow {
        id,
        agent_id,
        session: text_to_date(&session)?,
        seed,
        turn: count_to_u32("turn", turn)?,
        bundle_sha256,
        prompt_sha256,
        request_json,
        response_json,
        status,
        prompt_tokens: count_to_u32("prompt_tokens", prompt_tokens)?,
        completion_tokens: count_to_u32("completion_tokens", completion_tokens)?,
        latency_ms,
        created_at: text_to_instant(&created_at)?,
    })
}

/// The columns of `proposals` as read, before decoding.
type RawProposal = (
    i64,
    String,
    String,
    i64,
    String,
    String,
    Option<String>,
    Option<String>,
    String,
    String,
);

fn decode_proposal(raw: RawProposal) -> Result<ProposalRow, StoreError> {
    let (
        id,
        agent_id,
        session,
        seed,
        bundle_sha256,
        status,
        reason,
        allocation_json,
        allocatable_json,
        created_at,
    ) = raw;
    Ok(ProposalRow {
        id,
        agent_id,
        session: text_to_date(&session)?,
        seed,
        bundle_sha256,
        status,
        reason,
        allocation_json,
        allocatable_json,
        created_at: text_to_instant(&created_at)?,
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

    /// Logs one model request and its reply, and returns the row id. A
    /// `latency_ms` above `i64::MAX` is `Invalid`; a status outside `ok`,
    /// `http_error`, `timeout`, `malformed` is refused by the table and is an
    /// error. Neither stores a row.
    pub fn log_model_call(&self, c: &NewModelCall) -> Result<i64, StoreError> {
        let latency_ms = i64::try_from(c.latency_ms).map_err(|_| {
            StoreError::Invalid(format!("latency_ms {} exceeds i64::MAX", c.latency_ms))
        })?;
        self.conn.execute(
            "INSERT INTO model_calls (agent_id, session, seed, turn, bundle_sha256, prompt_sha256,
                                      request_json, response_json, status, prompt_tokens,
                                      completion_tokens, latency_ms, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
            params![
                c.agent_id,
                date_to_text(c.session),
                c.seed,
                i64::from(c.turn),
                c.bundle_sha256,
                c.prompt_sha256,
                c.request_json,
                c.response_json,
                c.status,
                i64::from(c.prompt_tokens),
                i64::from(c.completion_tokens),
                latency_ms,
                instant_to_text(c.created_at),
            ],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    /// The logged model calls of one agent, in id order.
    pub fn model_calls(&self, agent_id: &str) -> Result<Vec<ModelCallRow>, StoreError> {
        let mut stmt = self.conn.prepare(
            "SELECT id, agent_id, session, seed, turn, bundle_sha256, prompt_sha256,
                    request_json, response_json, status, prompt_tokens, completion_tokens,
                    latency_ms, created_at
             FROM model_calls
             WHERE agent_id = ?1
             ORDER BY id",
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
                r.get(7)?,
                r.get(8)?,
                r.get(9)?,
                r.get(10)?,
                r.get(11)?,
                r.get(12)?,
                r.get(13)?,
            ))
        })?;
        raws.map(|raw| decode_model_call(raw?)).collect()
    }

    /// Stores a proposal. Returns false, and changes nothing, when a proposal
    /// of that agent, session and seed is stored already. A status outside
    /// `valid`, `invalid`, `error` is refused by the table and is an error.
    pub fn put_proposal(&self, p: &NewProposal) -> Result<bool, StoreError> {
        let changed = self.conn.execute(
            "INSERT INTO proposals (agent_id, session, seed, bundle_sha256, status, reason,
                                    allocation_json, allocatable_json, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
             ON CONFLICT (agent_id, session, seed) DO NOTHING",
            params![
                p.agent_id,
                date_to_text(p.session),
                p.seed,
                p.bundle_sha256,
                p.status,
                p.reason,
                p.allocation_json,
                p.allocatable_json,
                instant_to_text(p.created_at),
            ],
        )?;
        Ok(changed == 1)
    }

    /// The stored proposals of one agent, ordered by session then seed.
    pub fn proposals(&self, agent_id: &str) -> Result<Vec<ProposalRow>, StoreError> {
        let mut stmt = self.conn.prepare(
            "SELECT id, agent_id, session, seed, bundle_sha256, status, reason,
                    allocation_json, allocatable_json, created_at
             FROM proposals
             WHERE agent_id = ?1
             ORDER BY session, seed",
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
                r.get(7)?,
                r.get(8)?,
                r.get(9)?,
            ))
        })?;
        raws.map(|raw| decode_proposal(raw?)).collect()
    }

    /// The latest `valid` proposal of the agent and seed whose session is on
    /// or before `asof`, or `None` (R-724). Invalid and error rows are skipped.
    pub fn effective_allocation(
        &self,
        agent_id: &str,
        seed: i64,
        asof: NaiveDate,
    ) -> Result<Option<ProposalRow>, StoreError> {
        let raw: Option<RawProposal> = self
            .conn
            .query_row(
                "SELECT id, agent_id, session, seed, bundle_sha256, status, reason,
                        allocation_json, allocatable_json, created_at
                 FROM proposals
                 WHERE agent_id = ?1 AND seed = ?2 AND status = 'valid' AND session <= ?3
                 ORDER BY session DESC
                 LIMIT 1",
                params![agent_id, seed, date_to_text(asof)],
                |r| {
                    Ok((
                        r.get(0)?,
                        r.get(1)?,
                        r.get(2)?,
                        r.get(3)?,
                        r.get(4)?,
                        r.get(5)?,
                        r.get(6)?,
                        r.get(7)?,
                        r.get(8)?,
                        r.get(9)?,
                    ))
                },
            )
            .optional()?;
        match raw {
            Some(raw) => Ok(Some(decode_proposal(raw)?)),
            None => Ok(None),
        }
    }
}
