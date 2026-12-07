//! The ingestion sections: `[ingest]`, `[[sources]]` and `[[stocks]]`.

use std::collections::BTreeMap;

use serde::Deserialize;

/// Settings shared by every source fetch.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct IngestCfg {
    pub enabled: bool,
    pub user_agent: String,
    pub timeout_secs: u32,
    pub max_body_bytes: u64,
    pub time_zone_default: String,
}

impl Default for IngestCfg {
    fn default() -> Self {
        Self {
            enabled: false,
            user_agent: String::new(),
            timeout_secs: 30,
            max_body_bytes: 20_000_000,
            time_zone_default: "America/New_York".into(),
        }
    }
}

/// How a source is fetched.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Transport {
    Http,
    Alpaca,
    File,
}

/// What one request of a source is made for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ForEach {
    #[default]
    Once,
    Symbol,
    Stock,
    Series,
    Record,
}

/// The layout of a fetched body.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Format {
    JsonRows,
    JsonColumns,
    Csv,
    Document,
}

/// The kind of record a source stores.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RecordKind {
    Observation,
    Filing,
    Fundamental,
    Headline,
    Event,
    Document,
}

fn default_min_interval_minutes() -> u32 {
    60
}

fn default_max_requests_per_minute() -> u32 {
    60
}

fn default_lookback_days() -> u32 {
    7
}

/// One configured data source.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SourceCfg {
    pub name: String,
    pub transport: Transport,
    #[serde(default)]
    pub host: String,
    pub request: String,
    #[serde(default)]
    pub for_each: ForEach,
    #[serde(default)]
    pub of: String,
    #[serde(default)]
    pub series: Vec<String>,
    pub format: Format,
    pub record_kind: RecordKind,
    #[serde(default)]
    pub rows: String,
    #[serde(default)]
    pub fields: BTreeMap<String, String>,
    #[serde(default = "default_min_interval_minutes")]
    pub min_interval_minutes: u32,
    #[serde(default = "default_max_requests_per_minute")]
    pub max_requests_per_minute: u32,
    #[serde(default)]
    pub auth_header: String,
    #[serde(default)]
    pub secret: String,
    #[serde(default = "default_lookback_days")]
    pub lookback_days: u32,
}

/// The filing identifiers of one universe stock.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StockCfg {
    pub symbol: String,
    pub cik: String,
    pub sic: u32,
}
