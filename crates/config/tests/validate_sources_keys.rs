//! C32 (R-891, D-130, D-182): `parse` rejects a `[[sources]]` entry whose
//! `request`, `rows`, `of`, `max_requests_per_minute` or `secret` breaks a
//! rule of Arch 6.2, naming `sources[<name>].<key>`.

use pt_config::config::parse;
use pt_config::error::ConfigError;

const INGEST: &str = "[[universe]]\nsymbol = \"SPY\"\nasset_class = \"equity\"\nshortable = true\n\n[ingest]\nuser_agent = \"t\"\n\n";

const HTTP_BASE: &str = "name = \"a\"\ntransport = \"http\"\nhost = \"https://data.example.invalid\"\nrequest = \"/x?s={series}\"\nfor_each = \"series\"\nseries = [\"A\"]\nformat = \"json_rows\"\nrecord_kind = \"observation\"\nrows = \"/obs\"\nfields = { external_id = \"/id\", published_at = \"/ts\" }\n";

const FILE_BASE: &str = "name = \"f\"\ntransport = \"file\"\nrequest = \"/tmp/x.csv\"\nformat = \"csv\"\nrecord_kind = \"event\"\nfields = { external_id = \"id\", published_at = \"p\" }\n";

fn source(body: &str) -> String {
    format!("{INGEST}[[sources]]\n{body}")
}

/// A base source with the line starting `key =` replaced (or appended).
fn with_in(base: &str, key: &str, line: &str) -> String {
    let prefix = format!("{key} =");
    let mut out: Vec<String> = base
        .lines()
        .filter(|l| !l.starts_with(&prefix))
        .map(String::from)
        .collect();
    if !line.is_empty() {
        out.push(line.to_string());
    }
    source(&out.join("\n"))
}

fn with(key: &str, line: &str) -> String {
    with_in(HTTP_BASE, key, line)
}

fn assert_path(text: &str, path: &str) {
    match parse(text) {
        Err(ConfigError::Invalid(m)) => {
            assert!(m.contains(path), "text lacks {path}: {m}");
        }
        other => panic!("expected Invalid naming {path}, got {other:?}"),
    }
}

#[test]
fn http_request_without_leading_slash_is_refused() {
    // R-891
    assert_path(&with("request", "request = \"x\""), "sources[a].request");
}

#[test]
fn http_request_empty_is_refused() {
    // R-891
    assert_path(&with("request", "request = \"\""), "sources[a].request");
}

#[test]
fn alpaca_request_without_leading_slash_is_refused() {
    // R-891
    let t = with("host", "")
        .replace("transport = \"http\"", "transport = \"alpaca\"")
        .replace("request = \"/x?s={series}\"", "request = \"x\"");
    assert_path(&t, "sources[a].request");
}

#[test]
fn file_request_empty_is_refused() {
    // R-891
    assert_path(
        &with_in(FILE_BASE, "request", "request = \"\""),
        "sources[f].request",
    );
}

#[test]
fn file_requests_relative_and_absolute_parse() {
    // R-891
    for p in ["data/x.csv", "/tmp/x.csv"] {
        let t = with_in(FILE_BASE, "request", &format!("request = \"{p}\""));
        parse(&t).unwrap_or_else(|e| panic!("{p} should parse: {e:?}"));
    }
}

#[test]
fn rows_without_leading_slash_is_refused() {
    // R-891
    assert_path(&with("rows", "rows = \"obs\""), "sources[a].rows");
}

#[test]
fn empty_rows_parses() {
    // R-891
    parse(&with("rows", "rows = \"\"")).expect("empty rows is the whole body");
}

#[test]
fn zero_max_requests_per_minute_is_refused_and_one_parses() {
    // R-891
    assert_path(
        &with("max_requests_per_minute", "max_requests_per_minute = 0"),
        "sources[a].max_requests_per_minute",
    );
    parse(&with(
        "max_requests_per_minute",
        "max_requests_per_minute = 1",
    ))
    .expect("1 parses");
}

#[test]
fn record_source_naming_itself_is_refused() {
    // R-891
    let t = format!("{}\nof = \"a\"", with("for_each", "for_each = \"record\""));
    assert_path(&t, "sources[a].of");
}

#[test]
fn record_source_without_of_names_of() {
    // R-891 (from R-701)
    assert_path(&with("for_each", "for_each = \"record\""), "sources[a].of");
}

#[test]
fn secret_without_auth_header_names_auth_header() {
    // R-891
    let t = format!("{}\nsecret = \"fred\"", with("x", ""));
    assert_path(&t, "sources[a].auth_header");
}

#[test]
fn auth_header_without_secret_names_secret() {
    // R-891 (from R-701)
    let t = format!("{}\nauth_header = \"X-Key\"", with("x", ""));
    assert_path(&t, "sources[a].secret");
}

#[test]
fn record_source_naming_a_later_source_parses() {
    // R-891
    let first = format!("{}\nof = \"b\"", with("for_each", "for_each = \"record\""));
    let text = format!(
        "{first}\n[[sources]]\n{}",
        HTTP_BASE.replace("name = \"a\"", "name = \"b\"")
    );
    parse(&text).expect("of may name a later source");
}
