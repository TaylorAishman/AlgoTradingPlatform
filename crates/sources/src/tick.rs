//! The ingestion tick over every due source, and the source probe.

use pt_config::config::Config;
use pt_config::sources::{SourceCfg, Transport as TransportKind};
use pt_core::clock::Clock;
use pt_store::db::Store;
use pt_store::error::StoreError;
use pt_store::pit::{FetchLog, NewPayload};
use sha2::{Digest, Sha256};

use crate::error::SourcesError;
use crate::extract::extract;
use crate::transport::Transport;

/// The transport that serves each `sources[].transport` kind; `None` when the
/// kind is not available to this tick.
#[derive(Clone, Copy)]
pub struct Transports<'a> {
    pub http: Option<&'a dyn Transport>,
    pub alpaca: Option<&'a dyn Transport>,
    pub file: Option<&'a dyn Transport>,
}

impl std::fmt::Debug for Transports<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Transports")
            .field("http", &self.http.is_some())
            .field("alpaca", &self.alpaca.is_some())
            .field("file", &self.file.is_some())
            .finish()
    }
}

/// The counts of one source over one tick.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceReport {
    pub name: String,
    pub fetched: u32,
    pub not_due: u32,
    pub payloads_new: u32,
    pub records_new: u32,
    pub duplicates: u32,
    pub rejected: u32,
    pub errors: u32,
}

impl SourceReport {
    fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
            fetched: 0,
            not_due: 0,
            payloads_new: 0,
            records_new: 0,
            duplicates: 0,
            rejected: 0,
            errors: 0,
        }
    }
}

/// Fetches every due source of `cfg` once, in config order (R-782, D-130).
///
/// A request is due when its last status 200 fetch is at least
/// `min_interval_minutes` before the clock reading, or when it has none
/// (R-781); a request that is not due counts one `not_due` and sends nothing.
///
/// Each reply is logged in `fetches` and its body stored in `payloads` before
/// it is extracted (S1-X13); the extracted records are stored with
/// `put_records`. A failed request, a status other than 200 or a body that
/// `extract` cannot read counts one error and the tick goes on. No source
/// gives an empty list and writes nothing (R-787). A store failure is
/// `SourcesError::Store`.
pub fn tick(
    store: &Store,
    cfg: &Config,
    transports: &Transports,
    clock: &dyn Clock,
) -> Result<Vec<SourceReport>, SourcesError> {
    cfg.sources
        .iter()
        .map(|source| tick_source(store, source, transports, clock))
        .collect()
}

fn tick_source(
    store: &Store,
    source: &SourceCfg,
    transports: &Transports,
    clock: &dyn Clock,
) -> Result<SourceReport, SourcesError> {
    let mut report = SourceReport::new(&source.name);
    let request = source.request.as_str();
    let started_at = clock.now_utc();
    if !is_due(store, source, request, started_at)? {
        report.not_due += 1;
        return Ok(report);
    }
    let transport = match source.transport {
        TransportKind::Http => transports.http,
        TransportKind::Alpaca => transports.alpaca,
        TransportKind::File => transports.file,
    };
    let Some(transport) = transport else {
        let error = format!("no {:?} transport for this tick", source.transport);
        log_failure(store, source, request, started_at, 0, &error)?;
        report.errors += 1;
        return Ok(report);
    };
    report.fetched += 1;
    let fetched = match transport.get(source, request) {
        Ok(fetched) => fetched,
        Err(e) => {
            log_failure(store, source, request, started_at, 0, &e.to_string())?;
            report.errors += 1;
            return Ok(report);
        }
    };
    if fetched.status != 200 {
        let error = SourcesError::Status(fetched.status).to_string();
        log_failure(store, source, request, started_at, fetched.status, &error)?;
        report.errors += 1;
        return Ok(report);
    }
    let sha256 = hex_sha256(&fetched.body);
    store
        .log_fetch(&FetchLog {
            source: &source.name,
            request_key: request,
            started_at,
            status: fetched.status,
            sha256: Some(&sha256),
            error: None,
        })
        .map_err(store_error)?;
    let payload_new = store
        .put_payload(&NewPayload {
            sha256: &sha256,
            source: &source.name,
            request_key: request,
            received_at: started_at,
            body: &fetched.body,
        })
        .map_err(store_error)?;
    if payload_new {
        report.payloads_new += 1;
    }
    let extracted = match extract(source, &source.name, &fetched.body, &sha256, started_at) {
        Ok(extracted) => extracted,
        Err(_) => {
            report.errors += 1;
            return Ok(report);
        }
    };
    let stats = store.put_records(&extracted.rows).map_err(store_error)?;
    report.records_new += count(stats.inserted);
    report.duplicates += count(stats.duplicates);
    report.rejected += count(extracted.rejected.len());
    Ok(report)
}

/// Whether `request` of `source` is due at `now`: no status 200 fetch of its
/// request key, or the latest one at least `min_interval_minutes` before `now`.
fn is_due(
    store: &Store,
    source: &SourceCfg,
    request_key: &str,
    now: chrono::DateTime<chrono::Utc>,
) -> Result<bool, SourcesError> {
    let last_ok = store
        .last_fetch_ok(&source.name, request_key)
        .map_err(store_error)?;
    let Some(last_ok) = last_ok else {
        return Ok(true);
    };
    let interval = chrono::Duration::minutes(i64::from(source.min_interval_minutes));
    Ok(now - last_ok >= interval)
}

/// Logs a request that gave no usable reply: `status` 0 for a transport failure.
fn log_failure(
    store: &Store,
    source: &SourceCfg,
    request: &str,
    started_at: chrono::DateTime<chrono::Utc>,
    status: u16,
    error: &str,
) -> Result<(), SourcesError> {
    store
        .log_fetch(&FetchLog {
            source: &source.name,
            request_key: request,
            started_at,
            status,
            sha256: None,
            error: Some(error),
        })
        .map_err(store_error)?;
    Ok(())
}

fn hex_sha256(body: &[u8]) -> String {
    Sha256::digest(body)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// A count for a report; a count above `u32::MAX` is reported as `u32::MAX`.
fn count(n: usize) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}

fn store_error(e: StoreError) -> SourcesError {
    SourcesError::Store(e.to_string())
}
