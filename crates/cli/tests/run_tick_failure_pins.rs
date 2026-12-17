//! R-1091 to R-1093 (D-379, D-124, D-277): the failures of the ingest tick of `trader run`, as built.
//! Pin tests: every case passes on the code of R98.

mod common;

use common::live::{env, Env};
use common::sources::SourceServer;
use common::{stderr, stdout};
use pt_store::db::Store;
use std::net::TcpListener;
use std::process::{Command, Output};

const BODY: &str = r#"{"items":[{"id":"h1","at":"2024-02-29T15:00:00Z","title":"Acme beats estimates","sym":"SPY"}]}"#;

/// The headline source `name`.
fn source(name: &str) -> String {
    format!("\n[[sources]]\nname = \"{name}\"\ntransport = \"http\"\nhost = \"https://data.example.invalid\"\nrequest = \"/items\"\nformat = \"json_rows\"\nrecord_kind = \"headline\"\nrows = \"/items\"\nfields = {{ external_id = \"/id\", published_at = \"/at\", entity = \"/sym\", text = \"/title\" }}\n")
}

/// A fixture with the ingest table (`enabled` as given) and the headline sources `names`.
fn fixture(enabled: bool, names: &[&str]) -> Env {
    let e = env();
    write_config(&e, enabled, names);
    e
}

fn write_config(e: &Env, enabled: bool, names: &[&str]) {
    let live = std::fs::read_to_string(&e.cfg).unwrap();
    let base = live.split("\n[ingest]").next().unwrap();
    let sources: String = names.iter().map(|n| source(n)).collect();
    let text =
        format!("{base}\n[ingest]\nenabled = {enabled}\nuser_agent = \"pt-test/1.0\"\n{sources}");
    std::fs::write(&e.cfg, text).unwrap();
}

/// `trader run <args>` with `PT_SOURCE_URL_<NAME>` set for each pair of `urls`.
fn trader(e: &Env, args: &[&str], urls: &[(&str, &str)]) -> Output {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_trader"));
    cmd.arg("--config")
        .arg(&e.cfg)
        .arg("run")
        .args(args)
        .current_dir(e.dir.path())
        .env("HOME", e.home.path())
        .env("PT_OWNER_FILE", &e.owner)
        .env("APCA_API_KEY_ID", "fake-key-id")
        .env("APCA_API_SECRET_KEY", "fake-secret")
        .env("PT_ALPACA_TRADING_URL", e.mock.url())
        .env("PT_ALPACA_DATA_URL", e.mock.url())
        .env_remove("PT_CONFIG")
        .env_remove("PT_SECRETS_FILE");
    cmd.envs(
        urls.iter()
            .map(|(name, url)| (format!("PT_SOURCE_URL_{name}"), *url)),
    );
    cmd.output().unwrap()
}

/// The URL of a port that no listener holds.
fn released_port() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    drop(listener);
    url
}

/// The number of rows of `table`.
fn rows(e: &Env, table: &str) -> usize {
    let store = Store::open(&e.dir.path().join("test.sqlite")).unwrap();
    store
        .execute_raw("CREATE TEMP TABLE IF NOT EXISTS row_probe (x INTEGER)")
        .unwrap();
    store.execute_raw("DELETE FROM temp.row_probe").unwrap();
    store
        .execute_raw(&format!("INSERT INTO temp.row_probe SELECT 1 FROM {table}"))
        .unwrap()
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

/// The result of a run with `enabled = false` on a fixture of its own.
fn baseline(names: &[&str]) -> (Option<i32>, String) {
    let e = fixture(false, names);
    let base = result(&trader(&e, &[], &[]));
    assert_eq!(base.0, Some(0));
    assert!(base.1.starts_with("ok: "), "{}", base.1);
    base
}

#[test]
fn two_failing_sources_log_one_line_naming_both_in_config_order() {
    // R-1091 (1): both sources refuse the connection
    let base = baseline(&["wire", "news"]);
    let e = fixture(true, &["wire", "news"]);
    let (wire, news) = (released_port(), released_port());
    let out = trader(&e, &[], &[("WIRE", &wire), ("NEWS", &news)]);
    assert_eq!(result(&out), base, "stderr: {}", stderr(&out));
    assert_eq!(
        error_messages(&out),
        ["the ingest tick failed for sources: wire,news"]
    );
}

#[test]
fn one_failing_source_is_named_alone_and_the_healthy_one_is_fetched_once() {
    // R-1091 (2): `wire` is served, `news` refuses the connection
    let base = baseline(&["wire", "news"]);
    let server = SourceServer::start(200, BODY);
    let e = fixture(true, &["wire", "news"]);
    let news = released_port();
    let out = trader(&e, &[], &[("WIRE", &server.url), ("NEWS", &news)]);
    assert_eq!(result(&out), base, "stderr: {}", stderr(&out));
    assert_eq!(
        error_messages(&out),
        ["the ingest tick failed for sources: news"]
    );
    assert_eq!(server.requests(), 1);
}

#[test]
fn not_due_run_with_a_failing_source_logs_the_tick_and_prints_nothing() {
    // R-1092: the tick runs before the slot check
    let e = fixture(false, &["wire"]);
    let first = trader(&e, &[], &[]);
    assert_eq!(first.status.code(), Some(0), "stderr: {}", stderr(&first));
    write_config(&e, true, &["wire"]);
    let wire = released_port();
    let out = trader(&e, &["--if-due"], &[("WIRE", &wire)]);
    assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr(&out));
    assert_eq!(stdout(&out), "");
    assert_eq!(
        error_messages(&out),
        ["the ingest tick failed for sources: wire"]
    );
}

#[test]
fn tick_whose_transports_cannot_be_built_logs_one_line_and_sends_no_request() {
    // R-1093: a non-loopback override is refused when the transports are built
    let base = baseline(&["wire"]);
    let e = fixture(true, &["wire"]);
    let out = trader(&e, &[], &[("WIRE", "http://192.0.2.1:9")]);
    assert_eq!(result(&out), base, "stderr: {}", stderr(&out));
    let errors = error_messages(&out);
    assert_eq!(errors.len(), 1, "stderr: {}", stderr(&out));
    assert!(
        errors[0].starts_with("the ingest tick failed: "),
        "{}",
        errors[0]
    );
    assert!(
        !errors[0].starts_with("the ingest tick failed for sources: "),
        "{}",
        errors[0]
    );
    assert_eq!(rows(&e, "fetches"), 0);
    assert_eq!(rows(&e, "records"), 0);
}
