//! R-1088 to R-1090 (D-376, D-379): the failures of the derive steps of `trader run`, as built.
//! Pin tests: every case passes on the code of R98.

mod common;

use common::live::{d, env, sessions, Env};
use common::sources::SourceServer;
use common::{stderr, stdout};
use pt_store::db::Store;
use pt_store::pit::{NewRecord, RecordKind};
use std::collections::BTreeMap;
use std::process::{Command, Output};

const BODY: &str = r#"{"items":[{"id":"h1","at":"2024-02-29T15:00:00Z","title":"Acme beats estimates","sym":"SPY"}]}"#;

const SOURCE: &str = "\n[[sources]]\nname = \"wire\"\ntransport = \"http\"\nhost = \"https://data.example.invalid\"\nrequest = \"/items\"\nformat = \"json_rows\"\nrecord_kind = \"headline\"\nrows = \"/items\"\nfields = { external_id = \"/id\", published_at = \"/at\", entity = \"/sym\", text = \"/title\" }\n";

const FIT_TOOLS: &str = "\n[tools]\nsestm_lambda = 5\nsestm_words_per_side = 1\nsestm_kappa_quantile = 0\nsestm_min_articles = 10\n\n[[stocks]]\nsymbol = \"SPY\"\ncik = \"1\"\nsic = 6726\n\n[[stocks]]\nsymbol = \"TLT\"\ncik = \"2\"\nsic = 6726\n";

const REFUSED: &str = "refused by the test";

/// A fixture with the ingest table (`enabled` as given) and the headline source `wire`.
fn fixture(enabled: bool, tools: &str) -> Env {
    let e = env();
    let live = std::fs::read_to_string(&e.cfg).unwrap();
    let base = live.split("\n[ingest]").next().unwrap();
    let text = format!(
        "{base}\n[ingest]\nenabled = {enabled}\nuser_agent = \"pt-test/1.0\"\n{SOURCE}{tools}"
    );
    std::fs::write(&e.cfg, text).unwrap();
    e
}

fn trader(e: &Env, url: &str) -> Output {
    Command::new(env!("CARGO_BIN_EXE_trader"))
        .arg("--config")
        .arg(&e.cfg)
        .arg("run")
        .current_dir(e.dir.path())
        .env("HOME", e.home.path())
        .env("PT_OWNER_FILE", &e.owner)
        .env("APCA_API_KEY_ID", "fake-key-id")
        .env("APCA_API_SECRET_KEY", "fake-secret")
        .env("PT_ALPACA_TRADING_URL", e.mock.url())
        .env("PT_ALPACA_DATA_URL", e.mock.url())
        .env("PT_SOURCE_URL_WIRE", url)
        .env_remove("PT_CONFIG")
        .env_remove("PT_SECRETS_FILE")
        .output()
        .unwrap()
}

fn store(e: &Env) -> Store {
    Store::open(&e.dir.path().join("test.sqlite")).unwrap()
}

/// The number of rows of `table`.
fn rows(e: &Env, table: &str) -> usize {
    let store = store(e);
    store
        .execute_raw("CREATE TEMP TABLE IF NOT EXISTS row_probe (x INTEGER)")
        .unwrap();
    store.execute_raw("DELETE FROM temp.row_probe").unwrap();
    store
        .execute_raw(&format!("INSERT INTO temp.row_probe SELECT 1 FROM {table}"))
        .unwrap()
}

/// The trigger on `table`: every insert is refused.
fn refuse(e: &Env, table: &str) {
    store(e)
        .execute_raw(&format!(
            "CREATE TRIGGER refuse_{table} BEFORE INSERT ON {table} \
             BEGIN SELECT RAISE(ABORT, '{REFUSED}'); END"
        ))
        .unwrap();
}

/// The exit code and the standard-output line after the run id.
fn result(out: &Output) -> (Option<i32>, String) {
    let text = stdout(out);
    let line = text.trim_end();
    assert_eq!(line.lines().count(), 1, "stdout: {text}");
    let tail = line.splitn(3, ' ').nth(2).expect("`run <id> <status>`");
    (out.status.code(), tail.to_string())
}

/// The `message` of each standard-error line of level `error`, in order.
fn error_messages(out: &Output) -> Vec<String> {
    stderr(out)
        .lines()
        .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
        .filter(|v| v["level"] == "error")
        .map(|v| v["message"].as_str().unwrap().to_string())
        .collect()
}

/// The messages of the errors that start with `derive failed`.
fn derive_lines(out: &Output) -> Vec<String> {
    error_messages(out)
        .into_iter()
        .filter(|m| m.starts_with("derive failed"))
        .collect()
}

fn tagged_headline(symbol: &str, text: &str, day: chrono::NaiveDate) -> NewRecord {
    NewRecord {
        source: "wire".to_string(),
        kind: RecordKind::Headline,
        external_id: format!("{symbol}-{day}"),
        entity: symbol.to_string(),
        published_at: None,
        received_at: format!("{day}T15:00:00Z").parse().unwrap(),
        payload_sha256: "p".repeat(64),
        fields: BTreeMap::from([
            ("text".to_string(), text.to_string()),
            ("symbols".to_string(), symbol.to_string()),
        ]),
    }
}

/// The fit setup of `run_derive.rs`: ten tagged headlines before the training cut.
fn fit_fixture(enabled: bool) -> Env {
    let e = fixture(enabled, FIT_TOOLS);
    let days = sessions();
    let good = days[5..10]
        .iter()
        .map(|day| tagged_headline("SPY", "good good neutral", *day));
    let bad = days[10..15]
        .iter()
        .map(|day| tagged_headline("TLT", "bad bad neutral", *day));
    let articles: Vec<NewRecord> = good.chain(bad).collect();
    store(&e).put_records(&articles).unwrap();
    e
}

/// A fixture whose cycle ends `failed`, with a calendar of one future session.
fn failed_cycle_fixture(enabled: bool) -> Env {
    let e = fixture(enabled, "");
    store(&e)
        .put_sessions(&[chrono::NaiveDate::from_ymd_opt(2999, 1, 4).unwrap()])
        .unwrap();
    e.mock.fail_next(1000, 401);
    e
}

#[test]
fn failed_fit_logs_one_fitting_line_and_keeps_the_result() {
    // R-1088: the trigger on `text_models` refuses the stored model
    let server = SourceServer::start(200, BODY);
    let baseline_env = fit_fixture(false);
    let baseline = result(&trader(&baseline_env, &server.url));
    assert_eq!(baseline.0, Some(0));
    assert!(baseline.1.starts_with("ok: "), "{}", baseline.1);

    let e = fit_fixture(true);
    refuse(&e, "text_models");
    let out = trader(&e, &server.url);
    assert_eq!(result(&out), baseline, "stderr: {}", stderr(&out));
    let lines = derive_lines(&out);
    assert_eq!(lines.len(), 1, "stderr: {}", stderr(&out));
    assert!(
        lines[0].starts_with("derive failed: fitting the sestm model: "),
        "{}",
        lines[0]
    );
    assert!(lines[0].contains(REFUSED), "{}", lines[0]);
    assert_eq!(
        store(&e)
            .text_model_before("sestm", d(12, 31), None)
            .unwrap(),
        None
    );
    assert_eq!(rows(&e, "universe_snapshots"), 2);
    assert_eq!(rows(&e, "documents"), 11);
}

#[test]
fn run_without_a_completed_session_logs_one_snapshot_line_derives_and_skips_the_fit() {
    // R-1089: the stored calendar holds only 2999-01-04 and the cycle fails before it stores one
    let server = SourceServer::start(200, BODY);
    let baseline_env = failed_cycle_fixture(false);
    let baseline = result(&trader(&baseline_env, &server.url));
    assert_eq!(baseline.0, Some(1));
    assert!(baseline.1.starts_with("failed:"), "{}", baseline.1);

    let e = failed_cycle_fixture(true);
    let out = trader(&e, &server.url);
    assert_eq!(result(&out), baseline, "stderr: {}", stderr(&out));
    assert_eq!(
        derive_lines(&out),
        ["derive failed: snapshotting the universe: no completed session in the stored calendar"]
    );
    assert_eq!(rows(&e, "documents"), 1);
    assert_eq!(rows(&e, "universe_snapshots"), 0);
    assert_eq!(rows(&e, "text_models"), 0);
}

#[test]
fn failed_snapshot_and_failed_derive_log_a_line_each_with_the_snapshot_first() {
    // R-1090: triggers on `universe_snapshots` and `documents`
    let server = SourceServer::start(200, BODY);
    let baseline_env = fixture(false, "");
    let baseline = result(&trader(&baseline_env, &server.url));
    assert_eq!(baseline.0, Some(0));

    let e = fixture(true, "");
    refuse(&e, "universe_snapshots");
    refuse(&e, "documents");
    let out = trader(&e, &server.url);
    assert_eq!(result(&out), baseline, "stderr: {}", stderr(&out));
    let lines = derive_lines(&out);
    assert_eq!(lines.len(), 2, "stderr: {}", stderr(&out));
    assert!(
        lines[0].starts_with("derive failed: snapshotting the universe: "),
        "{}",
        lines[0]
    );
    assert!(lines[0].contains(REFUSED), "{}", lines[0]);
    assert!(lines[1].starts_with("derive failed: "), "{}", lines[1]);
    assert!(lines[1].contains(REFUSED), "{}", lines[1]);
    assert!(
        !lines[1].starts_with("derive failed: snapshotting"),
        "{}",
        lines[1]
    );
    assert!(
        !lines[1].starts_with("derive failed: fitting"),
        "{}",
        lines[1]
    );
    assert_eq!(rows(&e, "universe_snapshots"), 0);
    assert_eq!(rows(&e, "documents"), 0);
}
