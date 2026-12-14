//! R-971 (D-283, D-125, D-129): pins of `trader agent propose` as built by R80: the order of the
//! checks, the refusal line, the exit codes, and no need of an Alpaca key.

mod common;

use chrono::NaiveDate;
use common::{stderr, stdout};
use pt_mock_model::server::MockModel;
use pt_store::db::Store;
use std::path::PathBuf;
use std::process::{Command, Output};

const WEIGHTS: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const SESSION: &str = "2024-03-01";

/// One command run: its own directory, owner home and model mock.
struct Case {
    mock: MockModel,
    dir: tempfile::TempDir,
    home: tempfile::TempDir,
}

impl Case {
    /// `endpoint` replaces the URL of the mock when given; the store file is not created.
    fn new(stage: &str, enabled: bool, endpoint: Option<&str>) -> Case {
        let mock = MockModel::start();
        let dir = tempfile::tempdir().unwrap();
        let home = tempfile::tempdir().unwrap();
        let endpoint = endpoint.map_or_else(|| mock.url(), str::to_string);
        let text = format!(
            "[[universe]]\nsymbol = \"SPY\"\nasset_class = \"equity\"\nshortable = true\n\n[agent]\nenabled = {enabled}\ntools = [\"tsmom-v1\", \"bh-volscaled-v1\"]\n\n[model]\nendpoint = \"{endpoint}\"\nname = \"m\"\nweights_sha256 = \"{WEIGHTS}\"\ntraining_cutoff = \"2024-01-31\"\ntemperature = 0.7\nseeds = [1, 2]\nmax_tokens = 512\n\n[run]\ndb_path = \"{}\"\noutput_dir = \"{}\"\n",
            dir.path().join("t.sqlite").display(),
            dir.path().join("reports").display()
        );
        std::fs::write(dir.path().join("cfg.toml"), text).unwrap();
        std::fs::write(
            home.path().join("owner.toml"),
            format!(
                "stage = \"{stage}\"\nstrategy_allowlist = [\"tsmom-v1\", \"bh-volscaled-v1\"]\n"
            ),
        )
        .unwrap();
        Case { mock, dir, home }
    }

    /// The same, with the three sessions stored.
    fn with_sessions(stage: &str, enabled: bool, endpoint: Option<&str>) -> Case {
        let case = Case::new(stage, enabled, endpoint);
        let sessions: Vec<NaiveDate> = ["2024-02-29", SESSION, "2999-01-04"]
            .iter()
            .map(|d| d.parse().unwrap())
            .collect();
        Store::open(&case.db())
            .unwrap()
            .put_sessions(&sessions)
            .unwrap();
        case
    }

    fn db(&self) -> PathBuf {
        self.dir.path().join("t.sqlite")
    }

    /// Runs `trader agent propose --session <session>` once, with no Alpaca key, URL or file.
    fn propose(&self, session: &str) -> Output {
        Command::new(env!("CARGO_BIN_EXE_trader"))
            .arg("--config")
            .arg(self.dir.path().join("cfg.toml"))
            .args(["agent", "propose", "--session", session])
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

    fn bundle_count(&self) -> usize {
        Store::open(&self.db())
            .unwrap()
            .bundles(None)
            .unwrap()
            .len()
    }
}

/// Checks a refusal line and returns its `message`: empty standard output, one line of standard
/// error that is a JSON object with `level` `error`, `message` and `ts`.
fn refusal_message(out: &Output) -> String {
    assert_eq!(stdout(out), "");
    let err = stderr(out);
    assert!(err.ends_with('\n'), "{err:?}");
    assert_eq!(err.lines().count(), 1, "{err:?}");
    let v: serde_json::Value = serde_json::from_str(err.trim_end()).expect("one JSON line");
    let obj = v.as_object().expect("a JSON object");
    assert_eq!(obj["level"], "error", "{err}");
    assert!(obj["ts"].is_string(), "{err}");
    obj["message"].as_str().expect("message").to_string()
}

#[test]
fn stage_ingest_refuses_with_exit_four_before_config_or_store() {
    // R-971 (1)
    let case = Case::new("ingest", false, None);
    let out = case.propose(SESSION);
    assert_eq!(out.status.code(), Some(4), "{}", stderr(&out));
    let message = refusal_message(&out);
    assert!(message.contains("agent propose"), "{message}");
    assert!(message.contains("dry_run"), "{message}");
    assert!(case.mock.requests().is_empty());
    assert!(!case.db().exists());
}

#[test]
fn disabled_agent_is_refused_before_the_endpoint_is_checked() {
    // R-971 (2)
    let case = Case::new("dry_run", false, Some("https://example.com"));
    let out = case.propose(SESSION);
    assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
    let message = refusal_message(&out);
    assert!(message.contains("agent is not enabled"), "{message}");
    assert!(!message.contains("model.endpoint"), "{message}");
    assert!(!case.db().exists());
}

#[test]
fn non_loopback_endpoint_is_refused_before_the_store_is_opened() {
    // R-971 (3)
    let case = Case::new("dry_run", true, Some("https://example.com"));
    let out = case.propose(SESSION);
    assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
    let message = refusal_message(&out);
    assert!(message.contains("model.endpoint"), "{message}");
    assert!(!case.db().exists());
}

#[test]
fn a_date_that_is_no_session_is_refused_and_stores_nothing() {
    // R-971 (4): Saturday 2024-03-02
    let case = Case::with_sessions("dry_run", true, None);
    let out = case.propose("2024-03-02");
    assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
    let message = refusal_message(&out);
    assert!(
        message.contains("2024-03-02 is not a stored session"),
        "{message}"
    );
    assert!(case.mock.requests().is_empty());
    assert_eq!(case.bundle_count(), 0);
}

#[test]
fn a_stored_session_that_is_not_complete_is_refused() {
    // R-971 (5)
    let case = Case::with_sessions("dry_run", true, None);
    let out = case.propose("2999-01-04");
    assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
    let message = refusal_message(&out);
    assert!(
        message.contains("session not complete: 2999-01-04"),
        "{message}"
    );
    assert!(case.mock.requests().is_empty());
    assert_eq!(case.bundle_count(), 0);
}

#[test]
fn a_future_date_that_is_not_stored_is_no_stored_session_not_incomplete() {
    // R-971 (6)
    let case = Case::with_sessions("dry_run", true, None);
    let out = case.propose("2999-01-05");
    assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
    let message = refusal_message(&out);
    assert!(
        message.contains("2999-01-05 is not a stored session"),
        "{message}"
    );
    assert!(!message.contains("session not complete"), "{message}");
    assert!(case.mock.requests().is_empty());
    assert_eq!(case.bundle_count(), 0);
}

#[test]
fn a_store_without_a_session_is_refused_with_exit_one() {
    // R-971 (7): the message is not compared.
    let case = Case::new("dry_run", true, None);
    let out = case.propose(SESSION);
    assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
    refusal_message(&out);
    assert!(case.mock.requests().is_empty());
}

#[test]
fn a_date_that_is_no_calendar_date_exits_two_at_every_stage() {
    // R-971 (8): 2024-02-30
    for stage in ["dry_run", "ingest"] {
        let case = Case::with_sessions(stage, true, None);
        let out = case.propose("2024-02-30");
        assert_eq!(out.status.code(), Some(2), "{stage}: {}", stderr(&out));
        assert_eq!(stdout(&out), "", "{stage}");
        assert!(!stderr(&out).is_empty(), "{stage}");
        assert!(case.mock.requests().is_empty(), "{stage}");
    }
}

#[test]
fn a_complete_session_prints_one_line_per_seed_and_needs_no_alpaca_key() {
    // R-971 (9)
    let case = Case::with_sessions("dry_run", true, None);
    let out = case.propose(SESSION);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert_eq!(stderr(&out), "");
    let bundles = Store::open(&case.db()).unwrap().bundles(None).unwrap();
    assert_eq!(bundles.len(), 1);
    let id = &bundles[0].agent_id;
    assert_eq!(
        stdout(&out),
        format!("proposal {id} {SESSION} seed=1 valid\nproposal {id} {SESSION} seed=2 valid\n")
    );
    assert_eq!(case.mock.requests().len(), 2);
}
