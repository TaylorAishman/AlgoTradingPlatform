//! R-763 (D-124, D-160, D-348, D-340): a failed ingest tick, a failed derive step or a failed
//! proposal of `trader run` is logged as one `error` line naming the step and changes neither
//! the output line nor the exit code.

mod common;

use common::live::{env, Env};
use common::sources::SourceServer;
use common::{stderr, stdout};
use pt_mock_model::server::MockModel;
use pt_store::db::Store;
use std::net::TcpListener;
use std::process::{Command, Output};

const BODY: &str = r#"{"items":[{"id":"h1","at":"2024-02-29T15:00:00Z","title":"Acme beats estimates","sym":"SPY"}]}"#;

const SOURCE: &str = "\n[[sources]]\nname = \"wire\"\ntransport = \"http\"\nhost = \"https://data.example.invalid\"\nrequest = \"/items\"\nformat = \"json_rows\"\nrecord_kind = \"headline\"\nrows = \"/items\"\nfields = { external_id = \"/id\", published_at = \"/at\", entity = \"/sym\", text = \"/title\" }\n";

/// The live config, plus the ingest section and source when `ingest`, plus the agent and a
/// `[model]` at `endpoint` when given.
fn write_config(e: &Env, ingest: bool, endpoint: Option<&str>) {
    let live = std::fs::read_to_string(&e.cfg).unwrap();
    let mut text = live;
    if ingest {
        text.push_str(&format!(
            "\n[ingest]\nenabled = true\nuser_agent = \"pt-test/1.0\"\n{SOURCE}"
        ));
    }
    if let Some(endpoint) = endpoint {
        text.push_str(&format!(
            "\n[agent]\nenabled = true\ntools = [\"tsmom-v1\"]\n\n[model]\nendpoint = \"{endpoint}\"\nname = \"m\"\nweights_sha256 = \"{}\"\ntraining_cutoff = \"2024-01-31\"\ntemperature = 0.7\nseeds = [1, 2]\nmax_tokens = 512\n",
            "a".repeat(64)
        ));
    }
    std::fs::write(&e.cfg, text).unwrap();
}

/// Sets the stage of the owner file to `dry_run`, keeping its other keys.
fn set_dry_run(e: &Env) {
    let text = std::fs::read_to_string(&e.owner).unwrap();
    let rest = text.split_once('\n').unwrap().1;
    std::fs::write(&e.owner, format!("stage = \"dry_run\"\n{rest}")).unwrap();
}

fn trader(e: &Env, source_url: &str) -> Output {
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
        .env("PT_SOURCE_URL_WIRE", source_url)
        .env_remove("PT_CONFIG")
        .env_remove("PT_SECRETS_FILE")
        .output()
        .unwrap()
}

/// A loopback URL nothing listens on.
fn closed_url() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    drop(listener);
    url
}

/// The line of a run without its run id.
fn after_run_id(out: &Output) -> String {
    let text = stdout(out);
    let (head, tail) = text.trim_end().split_once(' ').expect("`run <id> ...`");
    assert_eq!(head, "run");
    tail.split_once(' ')
        .expect("an id then a status")
        .1
        .to_string()
}

/// The `message` of every `error` line on standard error.
fn error_messages(out: &Output) -> Vec<String> {
    stderr(out)
        .lines()
        .filter_map(|l| serde_json::from_str::<serde_json::Value>(l).ok())
        .filter(|v| v["level"] == "error")
        .map(|v| v["message"].as_str().unwrap().to_string())
        .collect()
}

/// The result of a run without either feature, the baseline of every comparison.
fn baseline(dry_run: bool) -> (Option<i32>, String) {
    let e = env();
    if dry_run {
        set_dry_run(&e);
    }
    let out = trader(&e, "http://127.0.0.1:9");
    assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr(&out));
    (out.status.code(), after_run_id(&out))
}

/// A run with a failing source: the same line and code as the baseline, one `ingest tick` line.
fn check_failed_tick(server_url: &str) {
    let e = env();
    write_config(&e, true, None);
    let out = trader(&e, server_url);
    assert_eq!((out.status.code(), after_run_id(&out)), baseline(false));
    let errors = error_messages(&out);
    assert_eq!(errors.len(), 1, "stderr: {}", stderr(&out));
    assert!(errors[0].contains("ingest tick"), "{}", errors[0]);
}

#[test]
fn run_with_a_closed_source_server_logs_one_ingest_tick_error_and_keeps_the_result() {
    // R-763: the source server is closed
    check_failed_tick(&closed_url());
}

#[test]
fn run_with_a_source_answering_500_logs_one_ingest_tick_error_and_keeps_the_result() {
    // R-763: the source answers status 500
    let server = SourceServer::start(500, "");
    check_failed_tick(&server.url);
}

#[test]
fn run_with_a_healthy_source_logs_no_error_line() {
    // R-763 negative: nothing failed, nothing is logged
    let server = SourceServer::start(200, BODY);
    let e = env();
    write_config(&e, true, None);
    let out = trader(&e, &server.url);
    assert_eq!((out.status.code(), after_run_id(&out)), baseline(false));
    assert_eq!(error_messages(&out), Vec::<String>::new());
}

/// A run at `dry_run` with the model at `endpoint` and a healthy source off; returns the env.
fn run_with_model(endpoint: &str) -> (Env, Output) {
    let e = env();
    set_dry_run(&e);
    write_config(&e, false, Some(endpoint));
    let out = trader(&e, "http://127.0.0.1:9");
    (e, out)
}

/// The stored (seed, status) pairs of every proposal.
fn statuses(e: &Env) -> Vec<(i64, String)> {
    let store = Store::open(&e.dir.path().join("test.sqlite")).unwrap();
    store
        .bundles(None)
        .unwrap()
        .iter()
        .flat_map(|b| store.proposals(&b.agent_id).unwrap())
        .map(|p| (p.seed, p.status))
        .collect()
}

/// Asserts the baseline result and one `agent propose` error line, the seeds stored as `error`.
fn check_failed_proposal(e: &Env, out: &Output) {
    assert_eq!((out.status.code(), after_run_id(out)), baseline(true));
    let errors = error_messages(out);
    assert_eq!(errors.len(), 1, "stderr: {}", stderr(out));
    assert!(errors[0].contains("agent propose"), "{}", errors[0]);
    assert_eq!(
        statuses(e),
        [(1, "error".to_string()), (2, "error".to_string())]
    );
}

#[test]
fn run_with_a_model_answering_500_logs_one_agent_propose_error_once() {
    // R-763, D-348: the primary seed is stored as `error`; the second run only reads it
    let mock = MockModel::start();
    (0..2).for_each(|_| mock.reply_next(500, ""));
    let (e, out) = run_with_model(&mock.url());
    check_failed_proposal(&e, &out);
    assert_eq!(mock.requests().len(), 2);

    let again = trader(&e, "http://127.0.0.1:9");
    assert_eq!(again.status.code(), Some(0), "stderr: {}", stderr(&again));
    assert_eq!(error_messages(&again), Vec::<String>::new());
    assert_eq!(mock.requests().len(), 2);
}

#[test]
fn run_with_a_model_at_a_closed_port_logs_one_agent_propose_error_once() {
    // R-763, D-348, D-340: `propose` returns Ok with the seeds stored as `error`
    let (e, out) = run_with_model(&closed_url());
    check_failed_proposal(&e, &out);

    let again = trader(&e, "http://127.0.0.1:9");
    assert_eq!(again.status.code(), Some(0), "stderr: {}", stderr(&again));
    assert_eq!(error_messages(&again), Vec::<String>::new());
}

#[test]
fn run_with_a_working_model_logs_no_error_line() {
    // R-763 negative: both seeds are `valid`, nothing is logged
    let mock = MockModel::start();
    let (e, out) = run_with_model(&mock.url());
    assert_eq!((out.status.code(), after_run_id(&out)), baseline(true));
    assert_eq!(error_messages(&out), Vec::<String>::new());
    assert_eq!(
        statuses(&e),
        [(1, "valid".to_string()), (2, "valid".to_string())]
    );
}

/// The store of the run, its schema created when the run has not made it yet.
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

/// A run with a healthy source whose store refuses every insert into `table`: the same line
/// and code as the baseline, one `derive` line.
fn check_failed_derive_step(table: &str) {
    let server = SourceServer::start(200, BODY);
    let e = env();
    write_config(&e, true, None);
    store(&e)
        .execute_raw(&format!(
            "CREATE TRIGGER refuse_{table} BEFORE INSERT ON {table} \
             BEGIN SELECT RAISE(ABORT, 'refused by the test'); END"
        ))
        .unwrap();
    let out = trader(&e, &server.url);
    assert_eq!((out.status.code(), after_run_id(&out)), baseline(false));
    let errors = error_messages(&out);
    assert_eq!(errors.len(), 1, "stderr: {}", stderr(&out));
    assert!(errors[0].contains("derive"), "{}", errors[0]);
    assert!(errors[0].contains("refused by the test"), "{}", errors[0]);
    assert_eq!(rows(&e, table), 0);
}

#[test]
fn run_whose_documents_cannot_be_stored_logs_one_derive_error_and_keeps_the_result() {
    // R-763: `derive` fails storing the headline document
    check_failed_derive_step("documents");
}

#[test]
fn run_whose_universe_snapshot_cannot_be_stored_logs_one_derive_error_and_keeps_the_result() {
    // R-763: the snapshot of the derive steps fails
    check_failed_derive_step("universe_snapshots");
}

#[test]
fn run_with_ingest_and_the_agent_ticks_snapshots_proposes_and_keeps_the_result() {
    // R-760 to R-763, edge-case row M: both switches on
    let server = SourceServer::start(200, BODY);
    let mock = MockModel::start();
    let e = env();
    set_dry_run(&e);
    write_config(&e, true, Some(&mock.url()));
    let out = trader(&e, &server.url);
    assert_eq!((out.status.code(), after_run_id(&out)), baseline(true));
    assert_eq!(error_messages(&out), Vec::<String>::new());
    assert_eq!(server.requests(), 1);
    assert_eq!(rows(&e, "records"), 1);
    assert_eq!(rows(&e, "documents"), 1);
    assert_eq!(rows(&e, "universe_snapshots"), 2);
    assert_eq!(
        statuses(&e),
        [(1, "valid".to_string()), (2, "valid".to_string())]
    );
    assert_eq!(mock.requests().len(), 2);
}
