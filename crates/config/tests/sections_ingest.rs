//! C20 (R-700, D-130, D-138): the `[ingest]`, `[[sources]]` and `[[stocks]]`
//! sections parse, take the defaults of Arch 6.2 and reject unknown keys.

use pt_config::config::parse;
use pt_config::error::ConfigError;

const EXAMPLE: &str = include_str!("../../../config/paper-trader.example.toml");

const UNIVERSE: &str =
    "[[universe]]\nsymbol = \"SPY\"\nasset_class = \"equity\"\nshortable = true\n";

const MINIMAL_SOURCE: &str = "[[sources]]\nname = \"a\"\ntransport = \"file\"\nrequest = \"/tmp/x.csv\"\nformat = \"csv\"\nrecord_kind = \"event\"\nfields = { external_id = \"id\", published_at = \"published\" }\n";

/// The enums of Arch 6.2 have no named variants in the design, so compare
/// their lowercase Debug text with the TOML value.
fn word<T: std::fmt::Debug>(value: &T) -> String {
    format!("{value:?}").to_lowercase()
}

fn parse_error(text: &str) -> String {
    match parse(text) {
        Err(ConfigError::Parse(message)) => message,
        other => panic!("expected ConfigError::Parse, got {other:?}"),
    }
}

#[test]
fn example_config_has_ingest_defaults_and_no_sources_or_stocks() {
    // R-700
    let cfg = parse(EXAMPLE).expect("the example config parses");
    assert!(!cfg.ingest.enabled);
    assert_eq!(cfg.ingest.timeout_secs, 30);
    assert_eq!(cfg.ingest.max_body_bytes, 20_000_000);
    assert_eq!(cfg.ingest.time_zone_default, "America/New_York");
    assert!(cfg.sources.is_empty());
    assert!(cfg.stocks.is_empty());
}

#[test]
fn minimal_source_entry_takes_the_source_defaults() {
    // R-700
    let cfg = parse(&format!("{UNIVERSE}\n{MINIMAL_SOURCE}")).expect("the minimal source parses");
    assert_eq!(cfg.sources.len(), 1);
    let s = &cfg.sources[0];
    assert_eq!(s.name, "a");
    assert_eq!(word(&s.transport), "file");
    assert_eq!(s.request, "/tmp/x.csv");
    assert_eq!(word(&s.format), "csv");
    assert_eq!(word(&s.record_kind), "event");
    assert_eq!(s.fields.get("external_id").map(String::as_str), Some("id"));
    assert_eq!(
        s.fields.get("published_at").map(String::as_str),
        Some("published")
    );
    assert_eq!(word(&s.for_each), "once");
    assert_eq!(s.min_interval_minutes, 60);
    assert_eq!(s.max_requests_per_minute, 60);
    assert_eq!(s.lookback_days, 7);
}

#[test]
fn unknown_key_in_ingest_is_a_parse_error_naming_it() {
    // R-700
    let message = parse_error(&format!("{UNIVERSE}\n[ingest]\nfoo = 1\n"));
    assert!(message.contains("foo"), "{message}");
}

#[test]
fn unknown_key_in_a_source_entry_is_a_parse_error_naming_it() {
    // R-700
    let message = parse_error(&format!("{UNIVERSE}\n{MINIMAL_SOURCE}foo = 1\n"));
    assert!(message.contains("foo"), "{message}");
}
