//! C35 (R-899, D-192, D-182): the as-built `[[sources]]` and `[[stocks]]`
//! rules of Arch 6.2 that no test of R-701, R-703 or R-891 reaches. Every
//! case holds on the code of C24 and after C34.

use pt_config::config::parse;
use pt_config::error::ConfigError;

const HEAD: &str = "[[universe]]\nsymbol = \"AAPL\"\nasset_class = \"equity\"\nshortable = true\n\n[[universe]]\nsymbol = \"MSFT\"\nasset_class = \"equity\"\nshortable = true\n\n[ingest]\nuser_agent = \"t\"\n\n";

const FIELDS: &str = "{ external_id = \"/id\", published_at = \"/ts\" }";

/// One source named `a` with the valid values of R-701; each argument is the
/// TOML value text of its key.
fn source(host: &str, request: &str, format: &str, fields: &str) -> String {
    format!(
        "{HEAD}[[sources]]\nname = \"a\"\ntransport = \"http\"\nhost = {host}\nrequest = {request}\nfor_each = \"series\"\nseries = [\"A\"]\nformat = {format}\nrecord_kind = \"observation\"\nrows = \"/obs\"\nfields = {fields}\n"
    )
}

fn valid_with(host: &str, request: &str, format: &str, fields: &str) -> String {
    source(
        &format!("\"{host}\""),
        &format!("\"{request}\""),
        &format!("\"{format}\""),
        fields,
    )
}

fn invalid_text(toml: &str) -> String {
    match parse(toml) {
        Err(ConfigError::Invalid(m)) => m,
        other => panic!("expected Invalid, got {other:?}"),
    }
}

fn with_request(request: &str) -> String {
    valid_with("https://data.example.invalid", request, "json_rows", FIELDS)
}

fn with_host(host: &str) -> String {
    valid_with(host, "/x?s={series}", "json_rows", FIELDS)
}

fn with_fields(format: &str, fields: &str) -> String {
    valid_with(
        "https://data.example.invalid",
        "/x?s={series}",
        format,
        fields,
    )
}

fn assert_has(m: &str, key: &str) {
    assert!(m.contains(key), "text lacks {key}: {m}");
}

#[test]
fn valid_source_of_the_rules_parses() {
    // R-899 baseline
    assert!(parse(&with_request("/x?s={series}")).is_ok());
}

#[test]
fn missing_published_at_is_refused_for_json_rows() {
    // R-899
    let m = invalid_text(&with_fields("json_rows", "{ external_id = \"/id\" }"));
    assert_has(&m, "sources[a].fields.published_at");
}

#[test]
fn missing_published_at_is_refused_for_csv() {
    // R-899
    let m = invalid_text(&with_fields("csv", "{ external_id = \"/id\" }"));
    assert_has(&m, "sources[a].fields.published_at");
}

#[test]
fn missing_published_at_is_refused_for_json_columns() {
    // R-899
    let m = invalid_text(&with_fields("json_columns", "{ external_id = \"/id\" }"));
    assert_has(&m, "sources[a].fields.published_at");
}

#[test]
fn empty_fields_table_is_refused_naming_external_id() {
    // R-899
    let m = invalid_text(&with_fields("json_rows", "{}"));
    assert_has(&m, "sources[a].fields.external_id");
}

#[test]
fn stray_closing_brace_in_request_is_literal_text() {
    // R-899
    let cfg = parse(&with_request("/x?a}b")).expect("parses");
    assert_eq!(cfg.sources[0].request, "/x?a}b");
}

#[test]
fn closing_brace_before_a_placeholder_parses() {
    // R-899
    assert!(parse(&with_request("/x?}{series}")).is_ok());
}

#[test]
fn extra_closing_brace_after_a_placeholder_parses() {
    // R-899
    assert!(parse(&with_request("/x?{series}}")).is_ok());
}

#[test]
fn empty_placeholder_is_refused() {
    // R-899
    assert_has(&invalid_text(&with_request("/x?{}")), "sources[a].request");
}

#[test]
fn doubled_braces_around_a_placeholder_are_refused() {
    // R-899
    assert_has(
        &invalid_text(&with_request("/x?{{series}}")),
        "sources[a].request",
    );
}

#[test]
fn host_with_trailing_slash_is_refused() {
    // R-899
    assert_has(
        &invalid_text(&with_host("https://data.example.invalid/")),
        "sources[a].host",
    );
}

#[test]
fn host_with_question_mark_is_refused() {
    // R-899
    assert_has(
        &invalid_text(&with_host("https://data.example.invalid?x")),
        "sources[a].host",
    );
}

#[test]
fn host_with_fragment_is_refused() {
    // R-899
    assert_has(
        &invalid_text(&with_host("https://data.example.invalid#x")),
        "sources[a].host",
    );
}

#[test]
fn scheme_alone_is_refused_as_host() {
    // R-899, R-898
    assert_has(&invalid_text(&with_host("https://")), "sources[a].host");
}

#[test]
fn upper_case_scheme_is_refused_as_host() {
    // R-899
    assert_has(
        &invalid_text(&with_host("HTTPS://data.example.invalid")),
        "sources[a].host",
    );
}

#[test]
fn host_with_port_parses() {
    // R-899
    assert!(parse(&with_host("https://data.example.invalid:8443")).is_ok());
}

/// The universe holds AAPL and MSFT; each stock is `(symbol, cik, sic)` with
/// the TOML value text of `sic`.
fn stocks(entries: &[(&str, &str, &str)]) -> String {
    let mut out = HEAD.to_string();
    for (symbol, cik, sic) in entries {
        out.push_str(&format!(
            "[[stocks]]\nsymbol = \"{symbol}\"\ncik = \"{cik}\"\nsic = {sic}\n\n"
        ));
    }
    out
}

#[test]
fn valid_stock_parses() {
    // R-899 baseline
    assert!(parse(&stocks(&[("AAPL", "1", "1")])).is_ok());
}

#[test]
fn stock_outside_universe_names_its_symbol() {
    // R-899
    let m = invalid_text(&stocks(&[("TSLA", "1", "1")]));
    assert_has(&m, "stocks[TSLA].symbol");
}

#[test]
fn stock_with_letters_in_cik_names_cik() {
    // R-899
    let m = invalid_text(&stocks(&[("AAPL", "12a", "1")]));
    assert_has(&m, "stocks[AAPL].cik");
}

#[test]
fn stock_with_sic_10000_names_sic() {
    // R-899
    let m = invalid_text(&stocks(&[("AAPL", "1", "10000")]));
    assert_has(&m, "stocks[AAPL].sic");
}

#[test]
fn repeated_stock_symbol_names_symbol() {
    // R-899
    let m = invalid_text(&stocks(&[("AAPL", "1", "1"), ("AAPL", "1", "1")]));
    assert_has(&m, "stocks[AAPL].symbol");
}

#[test]
fn first_bad_stock_in_file_order_is_named() {
    // R-899
    let m = invalid_text(&stocks(&[("MSFT", "12a", "1"), ("AAPL", "1", "10000")]));
    assert_has(&m, "stocks[MSFT]");
    assert!(!m.contains("stocks[AAPL]"), "names the later stock: {m}");
}

#[test]
fn negative_sic_is_a_parse_error() {
    // R-899
    assert!(matches!(
        parse(&stocks(&[("AAPL", "1", "-1")])),
        Err(ConfigError::Parse(_))
    ));
}
