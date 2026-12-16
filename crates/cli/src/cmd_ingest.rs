//! `ingest` commands: fetch the configured data sources and derive from the
//! stored records.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;

use chrono::SecondsFormat;
use pt_alpaca::http::HttpClient;
use pt_alpaca::limiter::{Sleeper, ThreadSleeper};
use pt_config::config::Config;
use pt_config::secrets::{load_source_secrets, Secret};
use pt_config::sources::{RecordKind as SourceKind, SourceCfg, Transport as SourceTransport};
use pt_core::clock::{Clock, SystemClock};
use pt_data::derive::derive;
use pt_sources::tick::{probe, tick, SourceReport, Transports};
use pt_sources::transport::{AlpacaTransport, FileTransport, HttpTransport, Transport};
use pt_store::db::Store;
use pt_store::pit::{RecordKind, RecordQuery};

use crate::cli::IngestCmd;
use crate::wiring;

/// Run an `ingest` command. The minimum stage is checked by `dispatch`.
pub fn ingest(action: &IngestCmd) -> anyhow::Result<i32> {
    match action {
        IngestCmd::Tick => ingest_tick(),
        IngestCmd::Derive => ingest_derive(),
        IngestCmd::Status => ingest_status(),
        IngestCmd::Probe { source } => ingest_probe(source),
    }
}

/// Print one line per source, in config order (Arch 6.10):
/// `<name> last_ok=<instant or never> records=<n> backfilled=<n>`.
/// Needs no key and no owner stage; it reads the store only and sends no request.
fn ingest_status() -> anyhow::Result<i32> {
    let cfg = wiring::load_config()?;
    let store = wiring::open_store(&cfg.run.db_path)?;
    let now = SystemClock.now_utc();
    for source in &cfg.sources {
        let last_ok = match store.last_source_fetch_ok(&source.name)? {
            Some(at) => at.to_rfc3339_opts(SecondsFormat::Nanos, true),
            None => "never".to_string(),
        };
        let (records, backfilled) = record_counts(&store, source, now)?;
        println!(
            "{} last_ok={last_ok} records={records} backfilled={backfilled}",
            source.name
        );
    }
    Ok(0)
}

/// The number of stored records of `source` available before `now`, and how
/// many of them are backfilled.
fn record_counts(
    store: &Store,
    source: &SourceCfg,
    now: chrono::DateTime<chrono::Utc>,
) -> anyhow::Result<(usize, usize)> {
    let query = RecordQuery {
        kind: store_kind(source.record_kind),
        entity: None,
        cut: now,
        available_from: None,
        limit: u32::MAX,
    };
    let rows = store.records_before(&query)?;
    let own: Vec<_> = rows.iter().filter(|r| r.source == source.name).collect();
    let backfilled = own.iter().filter(|r| r.backfilled).count();
    Ok((own.len(), backfilled))
}

/// The store kind of a configured record kind, as `pt_sources` maps it.
fn store_kind(kind: SourceKind) -> RecordKind {
    match kind {
        SourceKind::Observation => RecordKind::Observation,
        SourceKind::Filing => RecordKind::Filing,
        SourceKind::Fundamental => RecordKind::Fundamental,
        SourceKind::Headline => RecordKind::Headline,
        SourceKind::Event => RecordKind::Event,
        SourceKind::Document => RecordKind::Document,
    }
}

/// Derive once from the stored records and print the line of Arch 6.10.
/// Needs no key and no owner stage; it reads and writes the store only.
fn ingest_derive() -> anyhow::Result<i32> {
    let cfg = wiring::load_config()?;
    let store = wiring::open_store(&cfg.run.db_path)?;
    let report = derive(&store, &cfg, SystemClock.now_utc())?;
    println!(
        "documents={} duplicates={} features={} skipped={}",
        report.documents, report.duplicates, report.features, report.skipped
    );
    Ok(0)
}

/// Fetch every source once and print one line per source, in config order.
/// Runs whatever `ingest.enabled` says. Exits 1 when any source counts an
/// error, else 0. A refused `PT_SOURCE_URL_<NAME>`, or an `alpaca` source
/// without a usable client, exits 1 before any request.
fn ingest_tick() -> anyhow::Result<i32> {
    let cfg = wiring::load_config()?;
    let transports = tick_transports(&cfg)?;
    let store = wiring::open_store(&cfg.run.db_path)?;
    let reports = run_tick(&cfg, &transports, &store)?;
    let mut code = 0;
    for r in &reports {
        println!(
            "{} fetched={} not_due={} payloads={} records={} duplicates={} rejected={} errors={}",
            r.name,
            r.fetched,
            r.not_due,
            r.payloads_new,
            r.records_new,
            r.duplicates,
            r.rejected,
            r.errors
        );
        if r.errors > 0 {
            code = 1;
        }
    }
    Ok(code)
}

/// The transports of one tick, built before the store is opened, so a refused
/// `PT_SOURCE_URL_<NAME>`, a missing Alpaca key or an unloadable
/// `PT_SECRETS_FILE` fails before the file of `run.db_path` exists.
#[derive(Debug)]
pub(crate) struct TickTransports {
    http: HttpTransport,
    client: Option<HttpClient>,
    file: FileTransport,
}

/// Build the transports of one tick: `http_transport`, `alpaca_client` and
/// `file_transport`, in that order.
pub(crate) fn tick_transports(cfg: &Config) -> anyhow::Result<TickTransports> {
    let http = http_transport(cfg)?;
    let client = alpaca_client(cfg)?;
    let file = file_transport()?;
    Ok(TickTransports { http, client, file })
}

/// Fetch every source once with `transports` into `store` and return one
/// report per source, in config order. Prints nothing.
pub(crate) fn run_tick(
    cfg: &Config,
    transports: &TickTransports,
    store: &Store,
) -> anyhow::Result<Vec<SourceReport>> {
    let alpaca = transports.client.as_ref().map(AlpacaTransport::new);
    let tick_transports = Transports {
        http: Some(&transports.http),
        alpaca: alpaca.as_ref().map(|t| t as &dyn Transport),
        file: Some(&transports.file),
    };
    let reports = tick(store, cfg, &tick_transports, &SystemClock)?;
    Ok(reports)
}

/// Fetch the first request of `source` and print the shape of the response,
/// one `path: type` per line (Arch 6.10). Opens no store, so nothing is
/// stored and every run sends its request. An unknown source, a refused
/// `PT_SOURCE_URL_<NAME>`, a failed request or a body that is not JSON exits 1
/// with nothing on standard output.
fn ingest_probe(source: &str) -> anyhow::Result<i32> {
    let cfg = wiring::load_config()?;
    let http = http_transport(&cfg)?;
    let client = alpaca_client(&cfg)?;
    let alpaca = client.as_ref().map(AlpacaTransport::new);
    let file = file_transport()?;
    let transports = Transports {
        http: Some(&http),
        alpaca: alpaca.as_ref().map(|t| t as &dyn Transport),
        file: Some(&file),
    };
    let text = probe(&cfg, &transports, source, &SystemClock)?;
    if !text.is_empty() {
        println!("{text}");
    }
    Ok(0)
}

/// The HTTP transport of the `ingest` commands, with the source overrides
/// of `source_base_urls` and the secrets of `source_secrets`.
fn http_transport(cfg: &Config) -> anyhow::Result<HttpTransport> {
    let sleeper: Arc<dyn Sleeper> = Arc::new(ThreadSleeper);
    let http = HttpTransport::with_base_urls(
        &cfg.ingest,
        source_secrets()?,
        sleeper,
        source_base_urls(cfg)?,
    )?;
    Ok(http)
}

/// The Alpaca client of the `ingest` commands, built with `wiring::build_client`
/// when a configured source has `transport = "alpaca"` (R-875), else none.
/// Without keys, or with a host override that is not loopback, it fails, so
/// the command exits 1 before any request and before the store is opened.
fn alpaca_client(cfg: &Config) -> anyhow::Result<Option<HttpClient>> {
    let wanted = cfg
        .sources
        .iter()
        .any(|source| source.transport == SourceTransport::Alpaca);
    if !wanted {
        return Ok(None);
    }
    let client = wiring::build_client(cfg.data.max_requests_per_minute)?;
    Ok(Some(client))
}

/// The file transport of the `ingest` commands. Its root is the directory part
/// of the config path, or `.` when the path has none (R-875).
fn file_transport() -> anyhow::Result<FileTransport> {
    let config = wiring::config_path()?;
    let root = match config.parent() {
        Some(dir) if !dir.as_os_str().is_empty() => dir.to_path_buf(),
        _ => PathBuf::from("."),
    };
    Ok(FileTransport::new(root))
}

/// The source keys of table `[sources]` of the file named by `PT_SECRETS_FILE`
/// (D-164). No such variable gives an empty map, so a source that names a
/// secret counts an error and sends no request. The error text never quotes
/// the file content.
fn source_secrets() -> anyhow::Result<BTreeMap<String, Secret>> {
    let env: BTreeMap<String, String> = std::env::var("PT_SECRETS_FILE")
        .ok()
        .map(|path| ("PT_SECRETS_FILE".to_string(), path))
        .into_iter()
        .collect();
    load_source_secrets(&env).map_err(|err| {
        anyhow::anyhow!("source keys could not be loaded from PT_SECRETS_FILE: {err}")
    })
}

/// The test hook of Arch 6.10: `PT_SOURCE_URL_<NAME>` (the source name in
/// upper case) replaces `sources[].host` of that source. Every set value is
/// passed on, an empty one included, so `HttpTransport::with_base_urls`
/// refuses it with `is_loopback` (D-277). Every variable is read, in config
/// order, before that check; a value that is not UTF-8 is refused by
/// `wiring::url_override` (D-336).
fn source_base_urls(cfg: &Config) -> anyhow::Result<BTreeMap<String, String>> {
    let mut urls = BTreeMap::new();
    for source in &cfg.sources {
        let var = format!("PT_SOURCE_URL_{}", source.name.to_uppercase());
        if let Some(url) = wiring::url_override(&var)? {
            urls.insert(source.name.clone(), url);
        }
    }
    Ok(urls)
}
