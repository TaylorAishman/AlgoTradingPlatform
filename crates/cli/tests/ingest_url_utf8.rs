//! R-1029 (D-336, D-277, D-130): `trader ingest tick` and `trader ingest probe`
//! refuse a `PT_SOURCE_URL_<NAME>` that is not UTF-8, naming the variable,
//! before any request and before the store is opened.
#![cfg(unix)]

mod common;

use common::sources::SourceServer;
use common::{stderr, stdout};
use std::ffi::OsString;
use std::os::unix::ffi::OsStringExt;
use std::path::PathBuf;
use std::process::{Command, Output};

const BODY: &str = r#"{"synthetic":true,"observations":[{"id":"a1","realtime":"2024-03-01"}]}"#;

const MAPPING: &str = "format = \"json_rows\"\nrecord_kind = \"observation\"\nrows = \"/observations\"\nfields = { external_id = \"/id\", published_at = \"/realtime\" }\n";

const DOCS: &str = "PT_SOURCE_URL_DOCS";
const FRED: &str = "PT_SOURCE_URL_FRED";
const MORE: &str = "PT_SOURCE_URL_MORE";

/// The bytes of `text` followed by the byte 0xFF.
fn v(text: &str) -> OsString {
    let mut bytes = text.as_bytes().to_vec();
    bytes.push(0xFF);
    OsString::from_vec(bytes)
}

/// `V` alone: `V(http://127.0.0.1:9/)`.
fn v_default() -> OsString {
    v("http://127.0.0.1:9/")
}

fn http_source(name: &str) -> String {
    format!(
        "\n[[sources]]\nname = \"{name}\"\ntransport = \"http\"\nhost = \"https://data.example.invalid\"\nrequest = \"/observations\"\n{MAPPING}"
    )
}

fn file_source(name: &str) -> String {
    format!(
        "\n[[sources]]\nname = \"{name}\"\ntransport = \"file\"\nrequest = \"observations.json\"\n{MAPPING}"
    )
}

struct Case {
    dir: tempfile::TempDir,
    home: tempfile::TempDir,
    db: PathBuf,
}

impl Case {
    fn new(sources: &[String], blocked: bool) -> Case {
        let dir = tempfile::tempdir().unwrap();
        let home = tempfile::tempdir().unwrap();
        let db = if blocked {
            std::fs::write(dir.path().join("blocker"), "").unwrap();
            dir.path().join("blocker").join("t.sqlite")
        } else {
            dir.path().join("t.sqlite")
        };
        let text = format!(
            "[ingest]\nuser_agent = \"pt-test/1.0\"\n\n[[universe]]\nsymbol = \"SPY\"\nasset_class = \"equity\"\nshortable = true\n{}\n[run]\ndb_path = \"{}\"\noutput_dir = \"{}\"\n",
            sources.concat(),
            db.display(),
            dir.path().join("reports").display()
        );
        std::fs::write(dir.path().join("cfg.toml"), text).unwrap();
        std::fs::write(dir.path().join("observations.json"), BODY).unwrap();
        std::fs::write(home.path().join("owner.toml"), "stage = \"ingest\"\n").unwrap();
        Case { dir, home, db }
    }

    /// Runs `trader ingest <args>` with the scrubbed environment and the overrides.
    fn run(&self, args: &[&str], envs: &[(&str, OsString)]) -> Output {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_trader"));
        cmd.arg("--config")
            .arg(self.dir.path().join("cfg.toml"))
            .arg("ingest")
            .args(args)
            .current_dir(self.dir.path())
            .env("HOME", self.home.path())
            .env("PT_OWNER_FILE", self.home.path().join("owner.toml"))
            .env_remove("APCA_API_KEY_ID")
            .env_remove("APCA_API_SECRET_KEY")
            .env_remove("PT_ALPACA_TRADING_URL")
            .env_remove("PT_ALPACA_DATA_URL")
            .env_remove("PT_CONFIG")
            .env_remove("PT_SECRETS_FILE")
            .envs(envs.iter().map(|(k, val)| (*k, val)));
        cmd.output().unwrap()
    }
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

/// "Refused naming X": exit 1, the exact message, no 0xFF, U+FFFD or `u` in
/// standard error, empty standard output, and no request at the server.
fn assert_refused_naming(out: &Output, var: &str, u: &str, servers: &[&SourceServer], what: &str) {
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
    assert!(!err.contains(u), "{what}: value in stderr: {err}");
    assert!(
        servers.iter().all(|s| s.requests() == 0),
        "{what}: a request was received"
    );
}

#[test]
fn tick_refuses_a_file_source_override_that_is_not_utf8_and_creates_no_store() {
    // R-1029 (1)
    let case = Case::new(&[file_source("docs")], false);
    let out = case.run(&["tick"], &[(DOCS, v_default())]);
    assert_refused_naming(&out, DOCS, "http://127.0.0.1:9/", &[], "(1)");
    assert!(!case.db.exists());
}

#[test]
fn probe_refuses_an_override_that_is_not_utf8() {
    // R-1029 (2)
    let case = Case::new(&[file_source("docs")], false);
    let out = case.run(&["probe", "--source", "docs"], &[(DOCS, v_default())]);
    assert_refused_naming(&out, DOCS, "http://127.0.0.1:9/", &[], "(2)");
}

#[test]
fn tick_refuses_one_bad_override_beside_a_valid_one_and_fetches_nothing() {
    // R-1029 (3)
    let server = SourceServer::start(200, BODY);
    let case = Case::new(&[http_source("fred"), file_source("docs")], false);
    let envs = [(FRED, OsString::from(&server.url)), (DOCS, v_default())];
    let out = case.run(&["tick"], &envs);
    assert_refused_naming(&out, DOCS, "http://127.0.0.1:9/", &[&server], "(3) tick");
    assert!(!case.db.exists());
}

#[test]
fn probe_reads_the_variable_of_every_configured_source() {
    // R-1029 (3)
    let server = SourceServer::start(200, BODY);
    let case = Case::new(&[http_source("fred"), file_source("docs")], false);
    let envs = [(FRED, OsString::from(&server.url)), (DOCS, v_default())];
    let out = case.run(&["probe", "--source", "fred"], &envs);
    assert_refused_naming(&out, DOCS, "http://127.0.0.1:9/", &[&server], "(3) probe");
}

#[test]
fn tick_refuses_before_the_store_is_opened() {
    // R-1029 (4): the blocked store path would otherwise fail with `creating ...`
    let server = SourceServer::start(200, BODY);
    let case = Case::new(&[http_source("fred")], true);
    let out = case.run(&["tick"], &[(FRED, v(&server.url))]);
    assert_refused_naming(&out, FRED, &server.url, &[&server], "(4)");
}

#[test]
fn two_bad_overrides_name_the_first_in_config_order() {
    // R-1029 (5)
    let case = Case::new(&[file_source("docs"), file_source("more")], false);
    let out = case.run(&["tick"], &[(DOCS, v_default()), (MORE, v_default())]);
    assert_refused_naming(&out, DOCS, "http://127.0.0.1:9/", &[], "(5)");
}

#[test]
fn every_variable_is_read_before_the_loopback_check() {
    // R-1029 (6)
    let case = Case::new(&[file_source("docs"), file_source("more")], false);
    let envs = [
        (DOCS, OsString::from("http://127.0.0.1.invalid:9")),
        (MORE, v_default()),
    ];
    let out = case.run(&["tick"], &envs);
    assert_refused_naming(&out, MORE, "http://127.0.0.1:9/", &[], "(6)");
}

#[test]
fn source_keys_are_loaded_before_the_override_is_read() {
    // R-1029 (7)
    let case = Case::new(&[file_source("docs")], false);
    let missing = case.dir.path().join("absent").join("source-keys.toml");
    let envs = [
        (DOCS, v_default()),
        ("PT_SECRETS_FILE", missing.into_os_string()),
    ];
    let out = case.run(&["tick"], &envs);
    assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
    assert_eq!(stdout(&out), "");
    let line = error_line(&out);
    assert_eq!(line["level"], "error", "{}", stderr(&out));
    let message = line["message"].as_str().unwrap().to_string();
    assert!(
        message.starts_with("source keys could not be loaded from PT_SECRETS_FILE: "),
        "{message}"
    );
}

#[test]
fn status_and_derive_ignore_the_override() {
    // R-1029 (8)
    let case = Case::new(&[file_source("docs")], false);
    let status = case.run(&["status"], &[(DOCS, v_default())]);
    assert_eq!(status.status.code(), Some(0), "{}", stderr(&status));
    assert_eq!(stderr(&status), "");
    assert_eq!(
        stdout(&status),
        "docs last_ok=never records=0 backfilled=0\n"
    );
    let derive = case.run(&["derive"], &[(DOCS, v_default())]);
    assert_eq!(derive.status.code(), Some(0), "{}", stderr(&derive));
    assert_eq!(stderr(&derive), "");
    assert_eq!(
        stdout(&derive),
        "documents=0 duplicates=0 features=0 skipped=0\n"
    );
}
