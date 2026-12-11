//! C34 (R-898, D-187): `parse` refuses a `sources[].host` whose text holds
//! `@`, a backslash or white space, without repeating the host in the error.

use pt_config::config::parse;
use pt_config::error::ConfigError;

const INGEST: &str = "[[universe]]\nsymbol = \"SPY\"\nasset_class = \"equity\"\nshortable = true\n\n[ingest]\nuser_agent = \"t\"\n\n";

const REST: &str = "request = \"/x?s={series}\"\nfor_each = \"series\"\nseries = [\"A\"]\nformat = \"json_rows\"\nrecord_kind = \"observation\"\nrows = \"/obs\"\nfields = { external_id = \"/id\", published_at = \"/ts\" }\n";

/// `toml_host` is the TOML basic-string content, escapes included.
fn with_host(toml_host: &str) -> String {
    format!(
        "{INGEST}[[sources]]\nname = \"a\"\ntransport = \"http\"\nhost = \"{toml_host}\"\n{REST}"
    )
}

fn assert_refused(toml_host: &str) -> String {
    match parse(&with_host(toml_host)) {
        Err(ConfigError::Invalid(m)) => {
            assert!(m.contains("sources[a].host"), "text lacks the key: {m}");
            m
        }
        other => panic!("expected Invalid for {toml_host:?}, got {other:?}"),
    }
}

#[test]
fn host_with_user_and_password_is_refused_without_echoing_them() {
    // R-898
    let m = assert_refused("https://u5er:s3cr3t@data.example.invalid");
    assert!(!m.contains("u5er"), "text repeats the user: {m}");
    assert!(!m.contains("s3cr3t"), "text repeats the password: {m}");
}

#[test]
fn host_with_user_only_is_refused_without_echoing_it() {
    // R-898
    let m = assert_refused("https://u5er@data.example.invalid");
    assert!(!m.contains("u5er"), "text repeats the user: {m}");
}

#[test]
fn host_with_trailing_space_is_refused() {
    // R-898
    assert_refused("https://data.example.invalid ");
}

#[test]
fn host_with_inner_space_is_refused() {
    // R-898
    assert_refused("https://data .example.invalid");
}

#[test]
fn host_with_trailing_tab_is_refused() {
    // R-898
    assert_refused("https://data.example.invalid\\t");
}

#[test]
fn host_with_backslash_is_refused() {
    // R-898
    assert_refused("https://data.example.invalid\\\\evil");
}

#[test]
fn plain_host_is_accepted() {
    // R-898
    assert!(parse(&with_host("https://data.example.invalid")).is_ok());
}

#[test]
fn host_with_port_is_accepted() {
    // R-898
    assert!(parse(&with_host("https://data.example.invalid:8443")).is_ok());
}
