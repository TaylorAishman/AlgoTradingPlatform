//! The ingestion tick over every due source, and the source probe.

use std::collections::BTreeMap;

use chrono_tz::America::New_York;
use pt_config::config::Config;
use pt_config::sources::{ForEach, SourceCfg, Transport as TransportKind};
use pt_core::clock::Clock;
use pt_store::db::Store;
use pt_store::error::StoreError;
use pt_store::pit::{FetchLog, NewPayload};
use sha2::{Digest, Sha256};

use crate::error::SourcesError;
use crate::extract::extract;
use crate::template::expand;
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
/// A source sends one request per series, universe symbol or stock, as its
/// `for_each` states, or one for `once` (R-785). Its request key keeps each
/// `{from}` and `{to}` as written (D-249).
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
        .map(|source| tick_source(store, cfg, source, transports, clock))
        .collect()
}

fn tick_source(
    store: &Store,
    cfg: &Config,
    source: &SourceCfg,
    transports: &Transports,
    clock: &dyn Clock,
) -> Result<SourceReport, SourcesError> {
    let mut report = SourceReport::new(&source.name);
    for (entity, vars) in fan_out(cfg, source) {
        tick_request(store, source, transports, clock, &entity, vars, &mut report)?;
    }
    Ok(report)
}

/// The entity and the fan-out placeholders of each request of `source`, in
/// order: one per series, universe symbol or stock, or one for `once` (R-785).
fn fan_out(cfg: &Config, source: &SourceCfg) -> Vec<(String, BTreeMap<String, String>)> {
    let mut requests = Vec::new();
    match source.for_each {
        ForEach::Once | ForEach::Record => {
            requests.push((source.name.clone(), BTreeMap::new()));
        }
        ForEach::Series => {
            for series in &source.series {
                let mut vars = BTreeMap::new();
                vars.insert("series".to_string(), series.clone());
                requests.push((series.clone(), vars));
            }
        }
        ForEach::Symbol => {
            for instrument in &cfg.universe {
                let mut vars = BTreeMap::new();
                vars.insert("symbol".to_string(), instrument.symbol.clone());
                requests.push((instrument.symbol.clone(), vars));
            }
        }
        ForEach::Stock => {
            for stock in &cfg.stocks {
                let mut vars = BTreeMap::new();
                vars.insert("symbol".to_string(), stock.symbol.clone());
                vars.insert("cik".to_string(), stock.cik.clone());
                requests.push((stock.symbol.clone(), vars));
            }
        }
    }
    requests
}

fn tick_request(
    store: &Store,
    source: &SourceCfg,
    transports: &Transports,
    clock: &dyn Clock,
    entity: &str,
    mut vars: BTreeMap<String, String>,
    report: &mut SourceReport,
) -> Result<(), SourcesError> {
    let started_at = clock.now_utc();
    let to = started_at.with_timezone(&New_York).date_naive();
    let days = chrono::Days::new(u64::from(source.lookback_days));
    let Some(from) = to.checked_sub_days(days) else {
        report.errors += 1;
        return Ok(());
    };
    vars.insert("from".to_string(), from.format("%Y-%m-%d").to_string());
    vars.insert("to".to_string(), to.format("%Y-%m-%d").to_string());
    let (request, key) = match (
        expand(&source.request, &vars),
        request_key(&source.request, &vars),
    ) {
        (Ok(request), Ok(key)) => (request, key),
        _ => {
            report.errors += 1;
            return Ok(());
        }
    };
    let request = request.as_str();
    let key = key.as_str();
    if !is_due(store, source, key, started_at)? {
        report.not_due += 1;
        return Ok(());
    }
    let transport = match source.transport {
        TransportKind::Http => transports.http,
        TransportKind::Alpaca => transports.alpaca,
        TransportKind::File => transports.file,
    };
    let Some(transport) = transport else {
        let error = format!("no {:?} transport for this tick", source.transport);
        log_failure(store, source, key, started_at, 0, &error)?;
        report.errors += 1;
        return Ok(());
    };
    report.fetched += 1;
    let fetched = match transport.get(source, request) {
        Ok(fetched) => fetched,
        Err(e) => {
            log_failure(store, source, key, started_at, 0, &e.to_string())?;
            report.errors += 1;
            return Ok(());
        }
    };
    if fetched.status != 200 {
        let error = SourcesError::Status(fetched.status).to_string();
        log_failure(store, source, key, started_at, fetched.status, &error)?;
        report.errors += 1;
        return Ok(());
    }
    let sha256 = hex_sha256(&fetched.body);
    store
        .log_fetch(&FetchLog {
            source: &source.name,
            request_key: key,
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
            request_key: key,
            received_at: started_at,
            body: &fetched.body,
        })
        .map_err(store_error)?;
    if payload_new {
        report.payloads_new += 1;
    }
    let mut extracted = match extract(source, entity, &fetched.body, &sha256, started_at) {
        Ok(extracted) => extracted,
        Err(_) => {
            report.errors += 1;
            return Ok(());
        }
    };
    // R-785: a `once` source that maps `entity` takes each record's entity from it.
    if source.for_each == ForEach::Once && source.fields.contains_key("entity") {
        for row in &mut extracted.rows {
            if let Some(value) = row.fields.get("entity") {
                row.entity = value.clone();
            }
        }
    }
    let stats = store.put_records(&extracted.rows).map_err(store_error)?;
    report.records_new += count(stats.inserted);
    report.duplicates += count(stats.duplicates);
    report.rejected += count(extracted.rejected.len());
    Ok(())
}

/// The request key of `template` (Arch 6.4 "Request key, exact"): the fan-out
/// placeholders filled as `expand` fills them, each `{from}` and `{to}` kept.
fn request_key(template: &str, vars: &BTreeMap<String, String>) -> Result<String, SourcesError> {
    let mut key = String::with_capacity(template.len());
    for (i, part) in template.split("{from}").enumerate() {
        if i > 0 {
            key.push_str("{from}");
        }
        for (j, piece) in part.split("{to}").enumerate() {
            if j > 0 {
                key.push_str("{to}");
            }
            key.push_str(&expand(piece, vars)?);
        }
    }
    Ok(key)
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
