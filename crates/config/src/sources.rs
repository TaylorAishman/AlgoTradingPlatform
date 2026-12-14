//! The ingestion sections: `[ingest]`, `[[sources]]` and `[[stocks]]`.

use std::collections::{BTreeMap, BTreeSet};

use serde::Deserialize;

use crate::config::Config;
use crate::error::ConfigError;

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

/// The placeholders a `request` may hold.
const PLACEHOLDERS: [&str; 5] = ["symbol", "cik", "series", "from", "to"];

/// The fields every format except `document` must map.
const REQUIRED_FIELDS: [&str; 2] = ["external_id", "published_at"];

/// Checks the `[[sources]]` entries in file order, then the `[ingest]` table,
/// then the `[[stocks]]` entries in file order; the first broken rule is
/// returned as `Invalid` naming `sources[<name>].<key>` (D-182),
/// `ingest.<key>` or `stocks[<symbol>].<key>`.
pub(crate) fn validate(cfg: &Config) -> Result<(), ConfigError> {
    let names: BTreeSet<&str> = cfg.sources.iter().map(|s| s.name.as_str()).collect();
    let mut seen = BTreeSet::new();
    for src in &cfg.sources {
        let name = src.name.as_str();
        let invalid = |key: &str, rule: &str| {
            Err(ConfigError::Invalid(format!(
                "sources[{name}].{key} {rule}"
            )))
        };
        let name_chars_ok = name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_');
        if name.is_empty() || name.chars().count() > 32 || !name_chars_ok {
            return invalid("name", "must be 1 to 32 characters of a-z, 0-9 and _");
        }
        if !seen.insert(name) {
            return invalid("name", "repeats the name of an earlier source");
        }
        if src.transport == Transport::Http {
            let host_ok = src
                .host
                .strip_prefix("https://")
                .is_some_and(|h| !h.is_empty() && !h.contains(['/', '?', '#']));
            if !host_ok {
                return invalid("host", "must be https:// followed by a host and no path");
            }
            // D-187: userinfo would carry a credential into error texts; the
            // message must not repeat the host.
            let host_chars_ok =
                !src.host.contains(['@', '\\']) && !src.host.chars().any(char::is_whitespace);
            if !host_chars_ok {
                return invalid("host", "must not hold @, \\ or white space");
            }
        } else if !src.host.is_empty() {
            return invalid("host", "must be empty unless transport is \"http\"");
        }
        if src.transport == Transport::File {
            if src.request.is_empty() {
                return invalid("request", "must not be empty when transport is \"file\"");
            }
        } else if !src.request.starts_with('/') {
            return invalid("request", "must start with / unless transport is \"file\"");
        }
        let mut rest = src.request.as_str();
        while let Some((_, after)) = rest.split_once('{') {
            let Some((placeholder, tail)) = after.split_once('}') else {
                return invalid("request", "holds a { that is not closed");
            };
            if !PLACEHOLDERS.contains(&placeholder) {
                return invalid(
                    "request",
                    "holds an unknown placeholder; known: {symbol}, {cik}, {series}, {from}, {to}",
                );
            }
            rest = tail;
        }
        if src.for_each == ForEach::Series && src.series.is_empty() {
            return invalid("series", "must not be empty when for_each is \"series\"");
        }
        if src.for_each == ForEach::Record && (src.of == name || !names.contains(src.of.as_str())) {
            return invalid(
                "of",
                "must name another source of the file when for_each is \"record\"",
            );
        }
        // D-302: a document_url of a record must not reach FileTransport.
        if src.for_each == ForEach::Record && src.transport == Transport::File {
            return invalid(
                "transport",
                "must not be \"file\" when for_each is \"record\"",
            );
        }
        if !src.rows.is_empty() && !src.rows.starts_with('/') {
            return invalid("rows", "must be empty or start with /");
        }
        if src.format != Format::Document {
            if let Some(field) = REQUIRED_FIELDS
                .iter()
                .find(|f| !src.fields.contains_key(**f))
            {
                return invalid(&format!("fields.{field}"), "is required");
            }
        }
        if src.record_kind == RecordKind::Document && src.format != Format::Document {
            return invalid(
                "record_kind",
                "may be \"document\" only with format \"document\"",
            );
        }
        if src.min_interval_minutes < 15 {
            return invalid("min_interval_minutes", "must be at least 15");
        }
        if src.max_requests_per_minute < 1 {
            return invalid("max_requests_per_minute", "must be at least 1");
        }
        if !src.auth_header.is_empty() && src.secret.is_empty() {
            return invalid("secret", "is required when auth_header is set");
        }
        if src.auth_header.is_empty() && !src.secret.is_empty() {
            return invalid("auth_header", "is required when secret is set");
        }
    }
    let ingest = &cfg.ingest;
    let invalid = |key: &str, rule: &str| Err(ConfigError::Invalid(format!("ingest.{key} {rule}")));
    let has_http = cfg.sources.iter().any(|s| s.transport == Transport::Http);
    if has_http && ingest.user_agent.is_empty() {
        return invalid(
            "user_agent",
            "must not be empty when a source has transport \"http\"",
        );
    }
    if !(1..=300).contains(&ingest.timeout_secs) {
        return invalid("timeout_secs", "must be 1 to 300");
    }
    if ingest.max_body_bytes < 1 {
        return invalid("max_body_bytes", "must be at least 1");
    }
    if ingest.time_zone_default != "America/New_York" {
        return invalid("time_zone_default", "must be \"America/New_York\"");
    }
    let universe: BTreeSet<&str> = cfg.universe.iter().map(|i| i.symbol.as_str()).collect();
    let mut seen_stocks = BTreeSet::new();
    for stock in &cfg.stocks {
        let symbol = stock.symbol.as_str();
        let invalid = |key: &str, rule: &str| {
            Err(ConfigError::Invalid(format!(
                "stocks[{symbol}].{key} {rule}"
            )))
        };
        if !universe.contains(symbol) {
            return invalid("symbol", "must be a symbol of [[universe]]");
        }
        if !seen_stocks.insert(symbol) {
            return invalid("symbol", "repeats the symbol of an earlier stock");
        }
        let cik_ok =
            (1..=10).contains(&stock.cik.len()) && stock.cik.chars().all(|c| c.is_ascii_digit());
        if !cik_ok {
            return invalid("cik", "must be 1 to 10 digits");
        }
        if stock.sic > 9999 {
            return invalid("sic", "must be 0 to 9999");
        }
    }
    Ok(())
}
