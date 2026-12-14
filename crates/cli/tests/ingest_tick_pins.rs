//! R-968 (D-276, D-124, D-130, D-250, D-253): pins of `trader ingest tick` as built by R79.

mod common;

use common::sources::SourceServer;
use common::{stderr, stdout};
use std::path::PathBuf;
use std::process::{Command, Output};

const BODY: &str = r#"{"synthetic":true,"observations":[{"id":"a1","realtime":"2024-03-01"},{"id":"a2","realtime":"2024-03-01"}]}"#;

const MAPPING: &str = "format = \"json_rows\"\nrecord_kind = \"observation\"\nrows = \"/observations\"\nfields = { external_id = \"/id\", published_at = \"/realtime\" }\n";

/// The config text of one `http` source; `extra` holds further keys of the table.
fn http_source(name: &str, extra: &str) -> String {
    format!(
        "\n[[sources]]\nname = \"{name}\"\ntransport = \"http\"\nhost = \"https://data.example.invalid\"\nrequest = \"/observations\"\n{extra}{MAPPING}"
    )
}

/// The config text of one `file` source.
fn file_source(name: &str) -> String {
    format!(
        "\n[[sources]]\nname = \"{name}\"\ntransport = \"file\"\nrequest = \"observations.json\"\n{MAPPING}"
    )
}

struct Case {
    dir: tempfile::TempDir,
    home: tempfile::TempDir,
}

impl Case {
    /// A temporary directory with the config, and a home with the owner file at stage `ingest`.
    fn new(sources: &[String]) -> Case {
        let dir = tempfile::tempdir().unwrap();
        let home = tempfile::tempdir().unwrap();
        let text = format!(
            "[ingest]\nuser_agent = \"pt-test/1.0\"\n\n[[universe]]\nsymbol = \"SPY\"\nasset_class = \"equity\"\nshortable = true\n{}\n[run]\ndb_path = \"{}\"\noutput_dir = \"{}\"\n",
            sources.concat(),
            dir.path().join("t.sqlite").display(),
            dir.path().join("reports").display()
        );
        std::fs::write(dir.path().join("cfg.toml"), text).unwrap();
        std::fs::write(home.path().join("owner.toml"), "stage = \"ingest\"\n").unwrap();
        Case { dir, home }
    }

    fn db(&self) -> PathBuf {
        self.dir.path().join("t.sqlite")
    }

    /// Runs `trader ingest tick` once with the scrubbed environment and the given overrides.
    fn tick(&self, overrides: &[(&str, &str)]) -> Output {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_trader"));
        cmd.arg("--config")
            .arg(self.dir.path().join("cfg.toml"))
            .args(["ingest", "tick"])
            .current_dir(self.dir.path())
            .env("HOME", self.home.path())
            .env("PT_OWNER_FILE", self.home.path().join("owner.toml"))
            .env_remove("APCA_API_KEY_ID")
            .env_remove("APCA_API_SECRET_KEY")
            .env_remove("PT_ALPACA_TRADING_URL")
            .env_remove("PT_ALPACA_DATA_URL")
            .env_remove("PT_CONFIG")
            .env_remove("PT_SECRETS_FILE")
            .envs(overrides.iter().copied());
        cmd.output().unwrap()
    }
}

#[test]
fn failed_source_prints_its_whole_line_and_exits_one() {
    // R-968 (1)
    let server = SourceServer::start(500, "synthetic failure");
    let case = Case::new(&[http_source("fred", "")]);
    let out = case.tick(&[("PT_SOURCE_URL_FRED", &server.url)]);
    assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
    assert_eq!(
        stdout(&out),
        "fred fetched=1 not_due=0 payloads=0 records=0 duplicates=0 rejected=0 errors=1\n"
    );
    assert_eq!(server.requests(), 1);
}

#[test]
fn name_with_underscore_and_digit_reads_its_upper_case_variable() {
    // R-968 (2)
    let server = SourceServer::start(200, BODY);
    let case = Case::new(&[http_source("fred_2", "")]);
    let out = case.tick(&[("PT_SOURCE_URL_FRED_2", &server.url)]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert_eq!(
        stdout(&out),
        "fred_2 fetched=1 not_due=0 payloads=1 records=2 duplicates=0 rejected=0 errors=0\n"
    );
    assert_eq!(server.requests(), 1);
    assert!(case.db().exists());
}

#[test]
fn non_loopback_override_is_refused_before_the_store_opens() {
    // R-968 (3)
    let server = SourceServer::start(200, BODY);
    let case = Case::new(&[http_source("fred", "")]);
    let out = case.tick(&[("PT_SOURCE_URL_FRED", "https://example.com")]);
    assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
    assert_eq!(stdout(&out), "");
    assert_eq!(server.requests(), 0);
    assert!(!case.db().exists());
}

#[test]
fn refused_override_of_a_later_file_source_stops_the_whole_tick() {
    // R-968 (4)
    let server = SourceServer::start(200, BODY);
    let case = Case::new(&[http_source("fred", ""), file_source("docs")]);
    let out = case.tick(&[
        ("PT_SOURCE_URL_FRED", &server.url),
        ("PT_SOURCE_URL_DOCS", "https://example.com"),
    ]);
    assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
    assert_eq!(stdout(&out), "");
    assert_eq!(server.requests(), 0);
    assert!(!case.db().exists());
}

#[test]
fn source_with_unavailable_secret_counts_an_error_and_the_next_is_served() {
    // R-968 (5): no secrets file, no Alpaca key
    let server = SourceServer::start(200, BODY);
    let case = Case::new(&[
        http_source("keyed", "auth_header = \"x-key\"\nsecret = \"fred\"\n"),
        http_source("open", ""),
    ]);
    let out = case.tick(&[
        ("PT_SOURCE_URL_KEYED", &server.url),
        ("PT_SOURCE_URL_OPEN", &server.url),
    ]);
    assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
    assert_eq!(
        stdout(&out),
        "keyed fetched=1 not_due=0 payloads=0 records=0 duplicates=0 rejected=0 errors=1\nopen fetched=1 not_due=0 payloads=1 records=2 duplicates=0 rejected=0 errors=0\n"
    );
    assert_eq!(server.requests(), 1);
}
