//! R-969 (D-277, D-130): `trader ingest tick` refuses a `PT_SOURCE_URL_<NAME>` that is set and empty.

mod common;

use common::sources::SourceServer;
use common::{stderr, stdout};
use std::path::PathBuf;
use std::process::{Command, Output};

const BODY: &str = r#"{"synthetic":true,"observations":[{"id":"a1","realtime":"2024-03-01"}]}"#;

const MAPPING: &str = "format = \"json_rows\"\nrecord_kind = \"observation\"\nrows = \"/observations\"\nfields = { external_id = \"/id\", published_at = \"/realtime\" }\n";

/// The config text of one `http` source.
fn http_source(name: &str) -> String {
    format!(
        "\n[[sources]]\nname = \"{name}\"\ntransport = \"http\"\nhost = \"https://data.example.invalid\"\nrequest = \"/observations\"\n{MAPPING}"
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
fn empty_override_of_a_file_source_exits_one_with_no_output_and_no_store() {
    // R-969 (1)
    let case = Case::new(&[file_source("docs")]);
    let out = case.tick(&[("PT_SOURCE_URL_DOCS", "")]);
    assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
    assert_eq!(stdout(&out), "");
    assert!(!case.db().exists());
}

#[test]
fn empty_override_beside_a_valid_one_fetches_nothing() {
    // R-969 (2)
    let server = SourceServer::start(200, BODY);
    let case = Case::new(&[http_source("fred"), file_source("docs")]);
    let out = case.tick(&[
        ("PT_SOURCE_URL_FRED", &server.url),
        ("PT_SOURCE_URL_DOCS", ""),
    ]);
    assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
    assert_eq!(stdout(&out), "");
    assert_eq!(server.requests(), 0);
    assert!(!case.db().exists());
}

#[test]
fn unset_override_is_no_refusal() {
    // R-969 (3)
    let server = SourceServer::start(200, BODY);
    let case = Case::new(&[http_source("fred")]);
    let out = case.tick(&[("PT_SOURCE_URL_FRED", &server.url)]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert_eq!(
        stdout(&out),
        "fred fetched=1 not_due=0 payloads=1 records=1 duplicates=0 rejected=0 errors=0\n"
    );
    assert_eq!(server.requests(), 1);
}
