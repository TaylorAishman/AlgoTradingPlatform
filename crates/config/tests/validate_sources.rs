//! C22 (R-701, D-130): `parse` rejects a `[[sources]]` entry that breaks a
//! rule of Arch 6.2 with `ConfigError::Invalid` naming `sources[<name>]` and
//! the key.

use pt_config::config::parse;
use pt_config::error::ConfigError;

const INGEST: &str = "[[universe]]\nsymbol = \"SPY\"\nasset_class = \"equity\"\nshortable = true\n\n[ingest]\nuser_agent = \"t\"\n\n";

const HTTP_BASE: &str = "name = \"a\"\ntransport = \"http\"\nhost = \"https://data.example.invalid\"\nrequest = \"/x?s={series}\"\nfor_each = \"series\"\nseries = [\"A\"]\nformat = \"json_rows\"\nrecord_kind = \"observation\"\nrows = \"/obs\"\nfields = { external_id = \"/id\", published_at = \"/ts\" }\n";

fn source(body: &str) -> String {
    format!("{INGEST}[[sources]]\n{body}")
}

/// The base source with the line starting `key =` replaced (or appended).
fn with(key: &str, line: &str) -> String {
    let prefix = format!("{key} =");
    let mut out: Vec<String> = HTTP_BASE
        .lines()
        .filter(|l| !l.starts_with(&prefix))
        .map(String::from)
        .collect();
    if !line.is_empty() {
        out.push(line.to_string());
    }
    source(&out.join("\n"))
}

fn without(key: &str) -> String {
    with(key, "")
}

fn assert_invalid(text: &str, name: &str, key: &str) {
    match parse(text) {
        Err(ConfigError::Invalid(m)) => {
            assert!(
                m.contains(&format!("sources[{name}]")),
                "no source name: {m}"
            );
            assert!(m.contains(key), "no key {key}: {m}");
        }
        other => panic!("expected Invalid naming sources[{name}] {key}, got {other:?}"),
    }
}

#[test]
fn valid_http_source_parses() {
    // R-701
    let cfg = parse(&source(HTTP_BASE)).expect("the base source parses");
    assert_eq!(cfg.sources.len(), 1);
    assert_eq!(cfg.sources[0].name, "a");
}

#[test]
fn second_source_with_the_same_name_is_refused() {
    // R-701
    let text = format!("{}\n[[sources]]\n{HTTP_BASE}", source(HTTP_BASE));
    assert_invalid(&text, "a", "name");
}

#[test]
fn name_outside_a_z_0_9_underscore_is_refused() {
    // R-701
    assert_invalid(&with("name", "name = \"A b\""), "A b", "name");
}

#[test]
fn name_of_32_characters_parses_and_33_or_none_is_refused() {
    // R-701 (1 to 32 characters, Arch 6.2)
    let ok = "a".repeat(32);
    parse(&with("name", &format!("name = \"{ok}\""))).expect("32 characters parse");
    let long = "a".repeat(33);
    assert_invalid(&with("name", &format!("name = \"{long}\"")), &long, "name");
    assert_invalid(&with("name", "name = \"\""), "", "name");
}

#[test]
fn http_source_without_host_is_refused() {
    // R-701
    assert_invalid(&without("host"), "a", "host");
}

#[test]
fn http_host_with_plain_scheme_is_refused() {
    // R-701
    let t = with("host", "host = \"http://data.example.invalid\"");
    assert_invalid(&t, "a", "host");
}

#[test]
fn http_host_with_a_path_is_refused() {
    // R-701
    let t = with("host", "host = \"https://data.example.invalid/p\"");
    assert_invalid(&t, "a", "host");
}

#[test]
fn alpaca_source_with_a_host_is_refused() {
    // R-701
    let t = with("transport", "transport = \"alpaca\"");
    assert_invalid(&t, "a", "host");
}

#[test]
fn alpaca_and_file_sources_without_host_parse() {
    // R-701 (three transports)
    let alpaca = without("host").replace("transport = \"http\"", "transport = \"alpaca\"");
    parse(&alpaca).expect("alpaca without host parses");
    let file = format!(
        "{INGEST}[[sources]]\nname = \"f\"\ntransport = \"file\"\nrequest = \"/tmp/x.csv\"\nformat = \"csv\"\nrecord_kind = \"event\"\nfields = {{ external_id = \"id\", published_at = \"p\" }}\n"
    );
    parse(&file).expect("file without host parses");
    let file_host = file.replace(
        "request =",
        "host = \"https://h.example.invalid\"\nrequest =",
    );
    assert_invalid(&file_host, "f", "host");
}

#[test]
fn series_source_with_empty_series_is_refused() {
    // R-701
    assert_invalid(&with("series", "series = []"), "a", "series");
}

#[test]
fn record_source_without_of_is_refused() {
    // R-701
    let t = with("for_each", "for_each = \"record\"");
    assert_invalid(&t, "a", "of");
}

#[test]
fn record_source_naming_no_source_is_refused() {
    // R-701
    let t = format!(
        "{}\nof = \"nope\"",
        with("for_each", "for_each = \"record\"")
    );
    assert_invalid(&t, "a", "of");
}

#[test]
fn record_source_naming_a_stored_source_parses() {
    // R-701
    let text = format!(
        "{}\n[[sources]]\n{}\nname = \"b\"\nfor_each = \"record\"\nof = \"a\"\nrequest = \"/d\"\nformat = \"document\"\nrecord_kind = \"document\"\n",
        source(HTTP_BASE),
        "transport = \"http\"\nhost = \"https://data.example.invalid\"\n"
    );
    parse(&text).expect("a record source of an existing source parses");
}

#[test]
fn source_without_external_id_field_is_refused() {
    // R-701
    let t = with("fields", "fields = { published_at = \"/ts\" }");
    assert_invalid(&t, "a", "external_id");
}

#[test]
fn min_interval_of_14_is_refused_and_15_parses() {
    // R-701
    let t = with("min_interval_minutes", "min_interval_minutes = 14");
    assert_invalid(&t, "a", "min_interval_minutes");
    parse(&with("min_interval_minutes", "min_interval_minutes = 15")).expect("15 parses");
}

#[test]
fn auth_header_without_secret_is_refused() {
    // R-701
    let t = with("auth_header", "auth_header = \"X-Key\"");
    match parse(&t) {
        Err(ConfigError::Invalid(m)) => {
            assert!(m.contains("sources[a]"), "no source name: {m}");
            assert!(m.contains("secret"), "no key: {m}");
        }
        other => panic!("expected Invalid, got {other:?}"),
    }
}

#[test]
fn auth_header_with_secret_parses() {
    // R-701
    let t = format!(
        "{}\nauth_header = \"X-Key\"\nsecret = \"fred\"",
        with("x", "")
    );
    parse(&t).expect("both auth keys parse");
}

#[test]
fn document_record_kind_with_json_rows_is_refused() {
    // R-701
    let t = with("record_kind", "record_kind = \"document\"");
    assert_invalid(&t, "a", "record_kind");
}

#[test]
fn request_with_an_unknown_placeholder_is_refused() {
    // R-701
    assert_invalid(&with("request", "request = \"/x?{foo}\""), "a", "request");
}

#[test]
fn request_with_an_unclosed_placeholder_is_refused() {
    // R-701 (placeholder braces)
    assert_invalid(&with("request", "request = \"/x?{series\""), "a", "request");
}

#[test]
fn request_with_every_known_placeholder_parses() {
    // R-701
    let r = "request = \"/x?{symbol}{cik}{series}{from}{to}{series}\"";
    parse(&with("request", r)).expect("the five placeholders parse");
}
