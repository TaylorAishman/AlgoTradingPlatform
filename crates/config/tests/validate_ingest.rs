//! C23 (R-702, D-130, S65-X03): `parse` rejects an `[ingest]` table that
//! breaks a rule of Arch 6.2, naming `ingest.<key>`.

use pt_config::config::parse;
use pt_config::error::ConfigError;

const UNIVERSE: &str =
    "[[universe]]\nsymbol = \"SPY\"\nasset_class = \"equity\"\nshortable = true\n\n";

const HTTP_SOURCE: &str = "[[sources]]\nname = \"a\"\ntransport = \"http\"\nhost = \"https://data.example.invalid\"\nrequest = \"/x?s={series}\"\nfor_each = \"series\"\nseries = [\"A\"]\nformat = \"json_rows\"\nrecord_kind = \"observation\"\nrows = \"/obs\"\nfields = { external_id = \"/id\", published_at = \"/ts\" }\n";

const FILE_SOURCE: &str = "[[sources]]\nname = \"f\"\ntransport = \"file\"\nrequest = \"/tmp/x.csv\"\nformat = \"csv\"\nrecord_kind = \"event\"\nfields = { external_id = \"id\", published_at = \"p\" }\n";

/// A config with one http source and the given `[ingest]` lines; the
/// user agent is "t" unless the lines set it.
fn http_with(lines: &str) -> String {
    let ua = if lines.contains("user_agent") {
        ""
    } else {
        "user_agent = \"t\"\n"
    };
    format!("{UNIVERSE}[ingest]\n{ua}{lines}\n\n{HTTP_SOURCE}")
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
fn empty_user_agent_with_http_source_is_refused() {
    // R-702
    assert_path(&http_with("user_agent = \"\""), "ingest.user_agent");
}

#[test]
fn absent_user_agent_with_http_source_is_refused() {
    // R-702 (default is empty)
    let t = format!("{UNIVERSE}{HTTP_SOURCE}");
    assert_path(&t, "ingest.user_agent");
}

#[test]
fn empty_user_agent_without_http_source_parses() {
    // R-702
    let t = format!("{UNIVERSE}[ingest]\nuser_agent = \"\"\n\n{FILE_SOURCE}");
    let cfg = parse(&t).expect("no http source: empty user_agent parses");
    assert_eq!(cfg.ingest.user_agent, "");
}

#[test]
fn timeout_zero_is_refused() {
    // R-702
    assert_path(&http_with("timeout_secs = 0"), "ingest.timeout_secs");
}

#[test]
fn timeout_301_is_refused() {
    // R-702
    assert_path(&http_with("timeout_secs = 301"), "ingest.timeout_secs");
}

#[test]
fn timeout_bounds_1_and_300_parse() {
    // R-702
    for v in [1u32, 300] {
        let cfg = parse(&http_with(&format!("timeout_secs = {v}"))).expect("bound parses");
        assert_eq!(cfg.ingest.timeout_secs, v);
    }
}

#[test]
fn time_zone_other_than_new_york_is_refused() {
    // R-702, S65-X03
    assert_path(
        &http_with("time_zone_default = \"UTC\""),
        "ingest.time_zone_default",
    );
}

#[test]
fn time_zone_new_york_parses() {
    // R-702
    let cfg = parse(&http_with("time_zone_default = \"America/New_York\"")).expect("parses");
    assert_eq!(cfg.ingest.time_zone_default, "America/New_York");
}

#[test]
fn max_body_bytes_zero_is_refused() {
    // R-702
    assert_path(&http_with("max_body_bytes = 0"), "ingest.max_body_bytes");
}

#[test]
fn max_body_bytes_one_parses() {
    // R-702
    let cfg = parse(&http_with("max_body_bytes = 1")).expect("parses");
    assert_eq!(cfg.ingest.max_body_bytes, 1);
}
