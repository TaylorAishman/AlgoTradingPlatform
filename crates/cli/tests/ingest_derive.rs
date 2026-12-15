//! R-769 (D-135, Arch 6.10): `trader ingest derive` derives once and prints one line.

mod common;

use common::{stderr, stdout};
use pt_store::db::Store;
use pt_store::pit::{NewRecord, RecordKind};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::process::{Command, Output};

struct Case {
    dir: tempfile::TempDir,
    home: tempfile::TempDir,
}

impl Case {
    /// A config, and a home whose owner file holds `stage`. No Alpaca key is set.
    fn new(stage: &str) -> Case {
        let dir = tempfile::tempdir().unwrap();
        let home = tempfile::tempdir().unwrap();
        let text = format!(
            "[[universe]]\nsymbol = \"SPY\"\nasset_class = \"equity\"\nshortable = true\n\n[run]\ndb_path = \"{}\"\noutput_dir = \"{}\"\n",
            dir.path().join("t.sqlite").display(),
            dir.path().join("reports").display()
        );
        std::fs::write(dir.path().join("cfg.toml"), text).unwrap();
        std::fs::write(
            home.path().join("owner.toml"),
            format!("stage = \"{stage}\"\n"),
        )
        .unwrap();
        Case { dir, home }
    }

    fn db(&self) -> PathBuf {
        self.dir.path().join("t.sqlite")
    }

    /// Stores one `headline` record with the field `text`.
    fn seed_headline(&self) {
        let store = Store::open(&self.db()).unwrap();
        let mut fields = BTreeMap::new();
        fields.insert("text".to_string(), "Acme beats estimates".to_string());
        let row = NewRecord {
            source: "news".to_string(),
            kind: RecordKind::Headline,
            external_id: "h1".to_string(),
            entity: "SPY".to_string(),
            published_at: None,
            received_at: "2024-03-01T15:00:00Z".parse().unwrap(),
            payload_sha256: "a".repeat(64),
            fields,
        };
        store.put_records(&[row]).unwrap();
    }

    /// Runs `trader ingest <args>` with the scrubbed environment.
    fn run(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_trader"))
            .arg("--config")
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
            .output()
            .unwrap()
    }
}

#[test]
fn derive_prints_the_line_for_one_headline_and_then_nothing_new() {
    // R-769: first call, then the second call over the same store.
    let case = Case::new("ingest");
    case.seed_headline();
    let first = case.run(&["derive"]);
    assert_eq!(first.status.code(), Some(0), "{}", stderr(&first));
    assert_eq!(
        stdout(&first),
        "documents=1 duplicates=0 features=0 skipped=0\n"
    );
    let second = case.run(&["derive"]);
    assert_eq!(second.status.code(), Some(0), "{}", stderr(&second));
    assert_eq!(
        stdout(&second),
        "documents=0 duplicates=0 features=0 skipped=0\n"
    );
}

#[test]
fn derive_runs_at_stage_backtest_without_a_key() {
    // R-769: the command needs no key and no owner stage.
    let case = Case::new("backtest");
    case.seed_headline();
    let out = case.run(&["derive"]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert_eq!(
        stdout(&out),
        "documents=1 duplicates=0 features=0 skipped=0\n"
    );
}

#[test]
fn derive_over_an_empty_store_prints_zero_counts() {
    // R-769 with Defaults "empty input": Ok with a count of 0.
    let case = Case::new("ingest");
    drop(Store::open(&case.db()).unwrap());
    let out = case.run(&["derive"]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert_eq!(
        stdout(&out),
        "documents=0 duplicates=0 features=0 skipped=0\n"
    );
}

#[test]
fn ingest_help_lists_derive() {
    // R-768: `trader ingest --help` lists `derive`.
    let case = Case::new("ingest");
    let out = case.run(&["--help"]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert!(stdout(&out).contains("derive"), "{}", stdout(&out));
}
