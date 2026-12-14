//! C40 (R-984, D-302): `parse` refuses `for_each = "record"` with
//! `transport = "file"`, naming `sources[<name>].transport`.

use pt_config::config::parse;
use pt_config::error::ConfigError;
use pt_config::sources::ForEach;

const INGEST: &str = "[[universe]]\nsymbol = \"SPY\"\nasset_class = \"equity\"\nshortable = true\n\n[ingest]\nuser_agent = \"t\"\n\n";

const SOURCE_A: &str = "[[sources]]\nname = \"a\"\ntransport = \"http\"\nhost = \"https://data.example.invalid\"\nrequest = \"/x?s={series}\"\nfor_each = \"series\"\nseries = [\"A\"]\nformat = \"json_rows\"\nrecord_kind = \"observation\"\nrows = \"/obs\"\nfields = { external_id = \"/id\", published_at = \"/ts\" }\n\n";

const DOC: &str = "format = \"document\"\nrecord_kind = \"document\"\n\n";

/// `lines` is the transport-specific part of source d, ending in newline.
fn source_d(lines: &str) -> String {
    format!("[[sources]]\nname = \"d\"\n{lines}{DOC}")
}

fn record_file() -> String {
    source_d("transport = \"file\"\nrequest = \"docs/x.txt\"\nfor_each = \"record\"\nof = \"a\"\n")
}

#[test]
fn record_source_over_file_after_its_target_is_refused() {
    // R-984 (1)
    let text = format!("{INGEST}{SOURCE_A}{}", record_file());
    match parse(&text) {
        Err(ConfigError::Invalid(m)) => assert!(m.contains("sources[d].transport"), "{m}"),
        other => panic!("expected Invalid, got {other:?}"),
    }
}

#[test]
fn record_source_over_file_before_its_target_is_refused() {
    // R-984 (2)
    let text = format!("{INGEST}{}{SOURCE_A}", record_file());
    match parse(&text) {
        Err(ConfigError::Invalid(m)) => assert!(m.contains("sources[d].transport"), "{m}"),
        other => panic!("expected Invalid, got {other:?}"),
    }
}

#[test]
fn record_source_over_http_parses() {
    // R-984 (3)
    let d = source_d("transport = \"http\"\nhost = \"https://data.example.invalid\"\nrequest = \"/d\"\nfor_each = \"record\"\nof = \"a\"\n");
    parse(&format!("{INGEST}{SOURCE_A}{d}")).expect("http record source parses");
}

#[test]
fn record_source_over_alpaca_parses() {
    // R-984 (4)
    let d =
        source_d("transport = \"alpaca\"\nrequest = \"/d\"\nfor_each = \"record\"\nof = \"a\"\n");
    parse(&format!("{INGEST}{SOURCE_A}{d}")).expect("alpaca record source parses");
}

#[test]
fn file_source_without_for_each_parses_as_once() {
    // R-984 (5)
    let d = source_d("transport = \"file\"\nrequest = \"docs/x.txt\"\n");
    let cfg = parse(&format!("{INGEST}{SOURCE_A}{d}")).expect("once file source parses");
    assert_eq!(cfg.sources[1].for_each, ForEach::Once);
}

#[test]
fn base_alone_parses() {
    // R-984 (6)
    parse(&format!("{INGEST}{SOURCE_A}")).expect("base parses");
}
