//! `ingest` commands: fetch the configured data sources and derive from the
//! stored records.

use std::collections::BTreeMap;
use std::sync::Arc;

use pt_alpaca::limiter::{Sleeper, ThreadSleeper};
use pt_config::config::Config;
use pt_core::clock::{Clock, SystemClock};
use pt_data::derive::derive;
use pt_sources::tick::{tick, Transports};
use pt_sources::transport::HttpTransport;

use crate::cli::IngestCmd;
use crate::wiring;

/// Run an `ingest` command. The minimum stage is checked by `dispatch`.
pub fn ingest(action: &IngestCmd) -> anyhow::Result<i32> {
    match action {
        IngestCmd::Tick => ingest_tick(),
        IngestCmd::Derive => ingest_derive(),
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
/// error, else 0. A refused `PT_SOURCE_URL_<NAME>` exits 1 before any request.
fn ingest_tick() -> anyhow::Result<i32> {
    let cfg = wiring::load_config()?;
    let sleeper: Arc<dyn Sleeper> = Arc::new(ThreadSleeper);
    let http = HttpTransport::with_base_urls(
        &cfg.ingest,
        BTreeMap::new(),
        sleeper,
        source_base_urls(&cfg),
    )?;
    let store = wiring::open_store(&cfg.run.db_path)?;
    let transports = Transports {
        http: Some(&http),
        alpaca: None,
        file: None,
    };
    let reports = tick(&store, &cfg, &transports, &SystemClock)?;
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

/// The test hook of Arch 6.10: `PT_SOURCE_URL_<NAME>` (the source name in
/// upper case) replaces `sources[].host` of that source. Every set value is
/// passed on, an empty one included, so `HttpTransport::with_base_urls`
/// refuses it with `is_loopback` (D-277).
fn source_base_urls(cfg: &Config) -> BTreeMap<String, String> {
    cfg.sources
        .iter()
        .filter_map(|source| {
            let var = format!("PT_SOURCE_URL_{}", source.name.to_uppercase());
            let url = std::env::var(&var).ok()?;
            Some((source.name.clone(), url))
        })
        .collect()
}
