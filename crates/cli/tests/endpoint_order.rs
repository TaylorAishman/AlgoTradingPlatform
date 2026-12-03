//! R-664: a refused endpoint override is reported before any command module
//! runs, so nothing is created and no request is sent. Setup: "the
//! refused-override setup" of requirements.md.

mod common;

use common::{stderr, stdout};
use pt_mock_alpaca::server::MockAlpaca;
use std::path::Path;
use std::process::{Command, Output};

/// The refused URL: its host is not loopback and `.invalid` names no host.
const REFUSED: &str = "http://127.0.0.1.invalid:9";

const CONFIG: &str = r#"
[data]
start = "2024-01-02"

[strategy]
lookback_months = [1]
risk_free_symbol = "BIL"
vol_min_obs = 5
vol_max_obs = 20

[sizing]
max_weight = 0.5

[risk]
max_order_notional = 60000

[[universe]]
symbol = "SPY"
asset_class = "equity"
shortable = true

[[universe]]
symbol = "TLT"
asset_class = "equity"
shortable = true
"#;

struct Setup {
    dir: tempfile::TempDir,
    home: tempfile::TempDir,
    cfg: std::path::PathBuf,
    owner: std::path::PathBuf,
    mock: MockAlpaca,
}

/// A directory holding only the config file, whose `run.db_path` is `db`
/// relative to the directory.
fn setup(db: &str, stage: &str) -> Setup {
    let dir = tempfile::tempdir().unwrap();
    let home = tempfile::tempdir().unwrap();
    let cfg = dir.path().join("cfg.toml");
    std::fs::write(
        &cfg,
        format!(
            "{CONFIG}\n[run]\ndb_path = \"{}\"\noutput_dir = \"{}\"\n",
            dir.path().join(db).display(),
            dir.path().join("reports").display()
        ),
    )
    .unwrap();
    let owner = home.path().join("owner.toml");
    std::fs::write(&owner, format!("stage = \"{stage}\"\n")).unwrap();
    Setup {
        dir,
        home,
        cfg,
        owner,
        mock: MockAlpaca::start(),
    }
}

/// Runs `trader` in the setup with the given endpoint values and keys.
fn run_with(
    s: &Setup,
    config: &Path,
    args: &[&str],
    trading: &str,
    data: &str,
    keys: bool,
) -> Output {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_trader"));
    cmd.arg("--config")
        .arg(config)
        .args(args)
        .current_dir(s.dir.path())
        .env("HOME", s.home.path())
        .env("PT_OWNER_FILE", &s.owner)
        .env("PT_ALPACA_TRADING_URL", trading)
        .env("PT_ALPACA_DATA_URL", data)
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

/// The refused-override setup: refused trading URL, mock data URL, fake keys.
fn refused(s: &Setup, args: &[&str]) -> Output {
    run_with(s, &s.cfg, args, REFUSED, &s.mock.url(), true)
}

/// Asserts the refusal for `url`: exit 1, empty stdout, last stderr line JSON
/// with the endpoint message, and no request at the mock.
fn assert_refusal(out: &Output, s: &Setup, url: &str, what: &str) {
    let err = stderr(out);
    assert_eq!(out.status.code(), Some(1), "{what}: stderr: {err}");
    assert!(stdout(out).is_empty(), "{what}: stdout: {}", stdout(out));
    let last = err.lines().last().unwrap_or_default();
    let json: serde_json::Value =
        serde_json::from_str(last).unwrap_or_else(|e| panic!("{what}: `{last}`: {e}"));
    assert_eq!(json["level"], "error", "{what}: {last}");
    assert_eq!(
        json["message"],
        format!("endpoint not allowed: {url}"),
        "{what}: {last}"
    );
    assert!(
        s.mock.requests().is_empty(),
        "{what}: requests: {:?}",
        s.mock.requests()
    );
}

/// The names in the directory, sorted.
fn entries(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

fn assert_only_config(s: &Setup, what: &str) {
    assert_eq!(entries(s.dir.path()), vec!["cfg.toml"], "{what}");
}

#[test]
fn six_commands_report_the_refusal_and_create_nothing() {
    // R-664: db_path is <dir>/missing/pt.sqlite.
    let cap = "cap";
    for args in [
        vec!["calendar", "sync"],
        vec!["data", "ingest"],
        vec!["universe", "verify"],
        vec!["doctor"],
        vec!["capture", "--out", cap],
        vec!["run"],
    ] {
        let s = setup("missing/pt.sqlite", "ingest");
        let args: Vec<String> = args
            .iter()
            .map(|a| {
                if *a == cap {
                    s.dir.path().join(cap).display().to_string()
                } else {
                    (*a).to_string()
                }
            })
            .collect();
        let refs: Vec<&str> = args.iter().map(String::as_str).collect();
        let out = refused(&s, &refs);
        assert_refusal(&out, &s, REFUSED, &format!("{refs:?}"));
        assert_only_config(&s, &format!("{refs:?}"));
    }
}

#[test]
fn calendar_sync_and_run_create_no_database_or_lock() {
    // R-664: db_path is <dir>/pt.sqlite.
    for args in [vec!["calendar", "sync"], vec!["run"]] {
        let s = setup("pt.sqlite", "ingest");
        let out = refused(&s, &args);
        assert_refusal(&out, &s, REFUSED, &format!("{args:?}"));
        assert_only_config(&s, &format!("{args:?}"));
    }
}

#[test]
fn calendar_sync_refuses_the_data_url_when_the_urls_are_exchanged() {
    // R-664
    let s = setup("missing/pt.sqlite", "ingest");
    let out = run_with(
        &s,
        &s.cfg,
        &["calendar", "sync"],
        &s.mock.url(),
        REFUSED,
        true,
    );
    assert_refusal(&out, &s, REFUSED, "exchanged");
}

#[test]
fn calendar_sync_with_a_missing_config_file_gives_the_refusal() {
    // R-664: before step R76 the message started with `config `.
    let s = setup("missing/pt.sqlite", "ingest");
    let nofile = s.dir.path().join("nofile.toml");
    let out = run_with(
        &s,
        &nofile,
        &["calendar", "sync"],
        REFUSED,
        &s.mock.url(),
        true,
    );
    assert_refusal(&out, &s, REFUSED, "missing config");
}

#[test]
fn stage_backtest_exits_four_with_no_endpoint_in_the_message() {
    // R-664: the stage check keeps its place before the override check.
    let s = setup("missing/pt.sqlite", "backtest");
    let out = refused(&s, &["calendar", "sync"]);
    let err = stderr(&out);
    assert_eq!(out.status.code(), Some(4), "stderr: {err}");
    assert!(!err.contains("endpoint"), "stderr: {err}");
}

#[test]
fn missing_keys_message_starts_with_api_keys_are_missing() {
    // R-664: the key check keeps its place before the override check.
    let s = setup("missing/pt.sqlite", "ingest");
    let out = run_with(
        &s,
        &s.cfg,
        &["calendar", "sync"],
        REFUSED,
        &s.mock.url(),
        false,
    );
    let err = stderr(&out);
    assert_eq!(out.status.code(), Some(1), "stderr: {err}");
    let last = err.lines().last().unwrap_or_default();
    let json: serde_json::Value = serde_json::from_str(last).unwrap();
    let message = json["message"].as_str().unwrap();
    assert!(message.starts_with("API keys are missing"), "{message}");
}

#[test]
fn doctor_with_an_empty_trading_url_is_refused() {
    // R-664 edge case: the empty override is not loopback.
    let s = setup("missing/pt.sqlite", "ingest");
    let out = run_with(&s, &s.cfg, &["doctor"], "", &s.mock.url(), true);
    assert_refusal(&out, &s, "", "empty override");
}

#[test]
fn calendar_sync_twice_is_refused_both_times_and_creates_nothing() {
    // R-664 edge case
    let s = setup("missing/pt.sqlite", "ingest");
    for round in 1..=2 {
        let out = refused(&s, &["calendar", "sync"]);
        assert_refusal(&out, &s, REFUSED, &format!("round {round}"));
        assert!(!s.dir.path().join("missing").exists(), "round {round}");
    }
}

/// The `crates/cli/src` code with whitespace and `//` lines removed, per file.
fn sources() -> Vec<(String, String)> {
    let src_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files: Vec<_> = std::fs::read_dir(src_dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().and_then(|e| e.to_str()) == Some("rs"))
        .collect();
    files.sort();
    files
        .iter()
        .map(|p| {
            let code: String = std::fs::read_to_string(p)
                .unwrap()
                .lines()
                .filter(|l| !l.trim_start().starts_with("//"))
                .flat_map(|l| l.chars().filter(|c| !c.is_whitespace()))
                .collect();
            (p.file_name().unwrap().to_string_lossy().into_owned(), code)
        })
        .collect()
}

#[test]
fn the_override_check_is_built_once_in_wiring_and_called_from_main() {
    // R-664: scan of crates/cli/src. Needles are assembled so this file does
    // not contain them.
    let build = ["Endpoints::with_", "overrides("].concat();
    let call = ["wiring::endpoi", "nts()"].concat();
    let builds: Vec<(String, usize)> = sources()
        .into_iter()
        .map(|(name, code)| (name, code.matches(&build).count()))
        .filter(|(_, n)| *n > 0)
        .collect();
    assert_eq!(builds, vec![("wiring.rs".to_string(), 1)]);
    let calls: Vec<(String, usize)> = sources()
        .into_iter()
        .map(|(name, code)| (name, code.matches(&call).count()))
        .filter(|(name, n)| *n > 0 && name == "main.rs")
        .collect();
    assert_eq!(calls.len(), 1, "no `{call}` in main.rs");
}
