//! R-1028 (D-336, D-277): a `PT_ALPACA_TRADING_URL` or `PT_ALPACA_DATA_URL`
//! that is not UTF-8 is refused, naming the variable, before any request.
#![cfg(unix)]

mod common;

use common::{stderr, stdout};
use pt_mock_alpaca::server::MockAlpaca;
use std::ffi::OsString;
use std::os::unix::ffi::OsStringExt;
use std::path::Path;
use std::process::{Command, Output};

const TRADING: &str = "PT_ALPACA_TRADING_URL";
const DATA: &str = "PT_ALPACA_DATA_URL";

const MAPPING: &str = "format = \"json_rows\"\nrecord_kind = \"observation\"\nrows = \"/observations\"\nfields = { external_id = \"/id\", published_at = \"/realtime\" }\n";

/// The bytes of `text` followed by the byte 0xFF.
fn not_utf8(text: &str) -> OsString {
    let mut bytes = text.as_bytes().to_vec();
    bytes.push(0xFF);
    OsString::from_vec(bytes)
}

struct Setup {
    dir: tempfile::TempDir,
    home: tempfile::TempDir,
    owner: std::path::PathBuf,
    mock: MockAlpaca,
}

fn setup() -> Setup {
    let dir = tempfile::tempdir().unwrap();
    let home = tempfile::tempdir().unwrap();
    let owner = home.path().join("owner.toml");
    std::fs::write(&owner, "stage = \"ingest\"\n").unwrap();
    Setup {
        dir,
        home,
        owner,
        mock: MockAlpaca::start(),
    }
}

/// Runs `trader --config <config> <args>` with the two endpoint variables.
fn run(
    s: &Setup,
    config: &Path,
    args: &[&str],
    trading: &OsString,
    data: &OsString,
    keys: bool,
) -> Output {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_trader"));
    cmd.arg("--config")
        .arg(config)
        .args(args)
        .current_dir(s.dir.path())
        .env("HOME", s.home.path())
        .env("PT_OWNER_FILE", &s.owner)
        .env(TRADING, trading)
        .env(DATA, data)
        .env_remove("PT_CONFIG")
        .env_remove("PT_SECRETS_FILE")
        .env_remove("APCA_API_KEY_ID")
        .env_remove("APCA_API_SECRET_KEY");
    if keys {
        cmd.env("APCA_API_KEY_ID", "fake-key-id")
            .env("APCA_API_SECRET_KEY", "fake-secret");
    }
    cmd.output().unwrap()
}

fn doctor(s: &Setup, trading: &OsString, data: &OsString, keys: bool) -> Output {
    let missing = s.dir.path().join("missing.toml");
    run(s, &missing, &["doctor"], trading, data, keys)
}

/// The only line of standard error parsed as the error line.
fn error_line(out: &Output) -> serde_json::Value {
    let err = stderr(out);
    let lines: Vec<&str> = err.lines().collect();
    assert_eq!(lines.len(), 1, "stderr: {err}");
    let line: serde_json::Value =
        serde_json::from_str(lines[0]).unwrap_or_else(|e| panic!("`{err}`: {e}"));
    assert!(line.is_object(), "not a JSON object: {err}");
    line
}

/// "Refused naming X": exit 1, the exact message, no 0xFF, U+FFFD or mock URL
/// in standard error, empty standard output, and no request at the mock.
fn assert_refused_naming(out: &Output, s: &Setup, var: &str, what: &str) {
    let err = stderr(out);
    assert_eq!(out.status.code(), Some(1), "{what}: stderr: {err}");
    assert_eq!(stdout(out), "", "{what}");
    let line = error_line(out);
    assert_eq!(
        line["message"],
        format!("{var} is set to a value that is not UTF-8"),
        "{what}: {err}"
    );
    assert_eq!(line["level"], "error", "{what}: {err}");
    assert!(!out.stderr.contains(&0xFF), "{what}: 0xFF in stderr");
    assert!(!err.contains('\u{FFFD}'), "{what}: U+FFFD in stderr");
    assert!(!err.contains(&s.mock.url()), "{what}: URL in stderr: {err}");
    assert!(
        s.mock.requests().is_empty(),
        "{what}: requests: {:?}",
        s.mock.requests()
    );
}

#[test]
fn doctor_refuses_a_trading_url_that_is_not_utf8() {
    // R-1028 (1)
    let s = setup();
    let url = s.mock.url();
    let out = doctor(&s, &not_utf8(&url), &OsString::from(&url), true);
    assert_refused_naming(&out, &s, TRADING, "(1)");
}

#[test]
fn doctor_refuses_a_data_url_that_is_not_utf8() {
    // R-1028 (2)
    let s = setup();
    let url = s.mock.url();
    let out = doctor(&s, &OsString::from(&url), &not_utf8(&url), true);
    assert_refused_naming(&out, &s, DATA, "(2)");
}

#[test]
fn doctor_names_the_trading_variable_when_both_are_not_utf8() {
    // R-1028 (3)
    let s = setup();
    let v = not_utf8(&s.mock.url());
    let out = doctor(&s, &v, &v, true);
    assert_refused_naming(&out, &s, TRADING, "(3)");
}

#[test]
fn non_utf8_data_url_is_refused_before_the_loopback_check_of_the_trading_url() {
    // R-1028 (4): both variables are read before the loopback check
    let s = setup();
    let out = doctor(
        &s,
        &OsString::from("http://127.0.0.1.invalid:9"),
        &not_utf8(&s.mock.url()),
        true,
    );
    assert_refused_naming(&out, &s, DATA, "(4)");
}

#[test]
fn missing_keys_are_reported_before_a_non_utf8_trading_url() {
    // R-1028 (5): the keys are loaded first, as landed
    let s = setup();
    let url = s.mock.url();
    let out = doctor(&s, &not_utf8(&url), &OsString::from(&url), false);
    let err = stderr(&out);
    assert_eq!(out.status.code(), Some(1), "{err}");
    assert_eq!(stdout(&out), "");
    let line = error_line(&out);
    assert_eq!(line["level"], "error", "{err}");
    let message = line["message"].as_str().unwrap().to_string();
    assert!(message.starts_with("API keys are missing"), "{message}");
    assert!(s.mock.requests().is_empty());
}

#[test]
fn ingest_tick_with_an_alpaca_source_refuses_a_non_utf8_data_url() {
    // R-1028 (6): through `wiring::build_client`, before the store is opened
    let s = setup();
    std::fs::write(s.dir.path().join("blocker"), "x").unwrap();
    let cfg = s.dir.path().join("paper.toml");
    let text = format!(
        "[ingest]\nuser_agent = \"pt-test/1.0\"\n\n[[universe]]\nsymbol = \"SPY\"\nasset_class = \"equity\"\nshortable = true\n\n[[sources]]\nname = \"news\"\ntransport = \"alpaca\"\nrequest = \"/v1beta1/synthetic-news\"\n{MAPPING}\n[run]\ndb_path = \"{}\"\noutput_dir = \"{}\"\n",
        s.dir.path().join("blocker/t.sqlite").display(),
        s.dir.path().join("reports").display()
    );
    std::fs::write(&cfg, text).unwrap();
    let url = s.mock.url();
    let out = run(
        &s,
        &cfg,
        &["ingest", "tick"],
        &OsString::from(&url),
        &not_utf8(&url),
        true,
    );
    assert_refused_naming(&out, &s, DATA, "(6)");
    assert!(stdout(&out).is_empty(), "stdout: {}", stdout(&out));
}
