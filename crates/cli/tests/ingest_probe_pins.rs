//! R-1017 (D-331, D-130): pins of `trader ingest probe`: the required flag, the exact
//! error texts and the empty shape of a body without a key.

mod common;

use common::sources::SourceServer;
use common::{stderr, stdout};
use std::process::{Command, Output};

const BODY: &str = r#"{"synthetic":true,"observations":[{"id":"a1","realtime":"2024-03-01","date":"2024-02-01","value":"3.1"},{"id":"a2","realtime":"2024-03-01","date":"2024-03-01","value":7}]}"#;

const CONFIG: &str = "[ingest]\nuser_agent = \"pt-test/1.0\"\n\n[[universe]]\nsymbol = \"SPY\"\nasset_class = \"equity\"\nshortable = true\n\n[[sources]]\nname = \"fred\"\ntransport = \"http\"\nhost = \"https://data.example.invalid\"\nrequest = \"/observations\"\nformat = \"json_rows\"\nrecord_kind = \"observation\"\nrows = \"/observations\"\nfields = { external_id = \"/id\", published_at = \"/realtime\", date = \"/date\", value = \"/value\" }\n";

struct Env {
    dir: tempfile::TempDir,
    home: tempfile::TempDir,
}

fn env() -> Env {
    let dir = tempfile::tempdir().unwrap();
    let home = tempfile::tempdir().unwrap();
    let text = format!(
        "{CONFIG}\n[run]\ndb_path = \"{}\"\noutput_dir = \"{}\"\n",
        dir.path().join("t.sqlite").display(),
        dir.path().join("reports").display()
    );
    std::fs::write(dir.path().join("cfg.toml"), text).unwrap();
    std::fs::write(home.path().join("owner.toml"), "stage = \"ingest\"\n").unwrap();
    Env { dir, home }
}

/// Runs `trader ingest probe` with `args` after it and no Alpaca key or secrets file.
fn probe(e: &Env, args: &[&str], url: &str) -> Output {
    Command::new(env!("CARGO_BIN_EXE_trader"))
        .arg("--config")
        .arg(e.dir.path().join("cfg.toml"))
        .args(["ingest", "probe"])
        .args(args)
        .current_dir(e.dir.path())
        .env("HOME", e.home.path())
        .env("PT_OWNER_FILE", e.home.path().join("owner.toml"))
        .env("PT_SOURCE_URL_FRED", url)
        .env_remove("PT_CONFIG")
        .env_remove("PT_SECRETS_FILE")
        .env_remove("APCA_API_KEY_ID")
        .env_remove("APCA_API_SECRET_KEY")
        .output()
        .unwrap()
}

/// Asserts the error line of R-1017: one JSON object, level `error`, the exact message.
fn assert_error_line(out: &Output, message: &str) {
    assert_eq!(out.status.code(), Some(1), "{}", stderr(out));
    assert_eq!(stdout(out), "");
    let text = stderr(out);
    assert_eq!(text.lines().count(), 1, "{text}");
    let v: serde_json::Value = serde_json::from_str(text.trim_end_matches('\n')).unwrap();
    assert_eq!(v["level"], "error", "{text}");
    assert_eq!(v["message"], message, "{text}");
}

fn no_store(e: &Env) {
    assert!(!e.dir.path().join("t.sqlite").exists());
}

#[test]
fn probe_without_source_exits_two_with_a_usage_text_and_sends_nothing() {
    // R-1017 (1)
    let server = SourceServer::start(200, BODY);
    let e = env();
    let out = probe(&e, &[], &server.url);
    assert_eq!(out.status.code(), Some(2), "{}", stderr(&out));
    assert_eq!(stdout(&out), "");
    let text = stderr(&out);
    assert!(text.contains("--source"), "{text}");
    let first = text.lines().next().unwrap_or("");
    assert!(
        serde_json::from_str::<serde_json::Value>(first)
            .map(|v| !v.is_object())
            .unwrap_or(true),
        "{text}"
    );
    assert_eq!(server.requests(), 0);
    no_store(&e);
}

#[test]
fn unknown_source_error_line_names_the_source() {
    // R-1017 (2)
    let server = SourceServer::start(200, BODY);
    let e = env();
    let out = probe(&e, &["--source", "nosuch"], &server.url);
    assert_error_line(&out, "unknown source: nosuch");
    assert_eq!(server.requests(), 0);
    no_store(&e);
}

#[test]
fn empty_source_name_is_unknown_and_the_message_ends_with_a_space() {
    // R-1017 (3)
    let server = SourceServer::start(200, BODY);
    let e = env();
    let out = probe(&e, &["--source", ""], &server.url);
    assert_error_line(&out, "unknown source: ");
    assert_eq!(server.requests(), 0);
    no_store(&e);
}

#[test]
fn status_503_error_line_names_the_status() {
    // R-1017 (4)
    let server = SourceServer::start(503, "synthetic failure");
    let e = env();
    let out = probe(&e, &["--source", "fred"], &server.url);
    assert_error_line(&out, "unexpected HTTP status 503");
    assert_eq!(server.requests(), 1);
    no_store(&e);
}

#[test]
fn status_404_error_line_names_the_status() {
    // R-1017 (5)
    let server = SourceServer::start(404, "synthetic failure");
    let e = env();
    let out = probe(&e, &["--source", "fred"], &server.url);
    assert_error_line(&out, "unexpected HTTP status 404");
    assert_eq!(server.requests(), 1);
    no_store(&e);
}

#[test]
fn empty_object_body_prints_nothing_and_exits_zero() {
    // R-1017 (6)
    let server = SourceServer::start(200, "{}");
    let e = env();
    let out = probe(&e, &["--source", "fred"], &server.url);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert!(out.stdout.is_empty());
    assert!(out.stderr.is_empty(), "{}", stderr(&out));
    assert_eq!(server.requests(), 1);
    no_store(&e);
}
