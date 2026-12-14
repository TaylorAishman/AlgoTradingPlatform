//! R-767 (D-124, D-130): a second `trader ingest tick` inside the interval of a source
//! prints `not_due=1`, exits 0 and sends no request.

mod common;

use common::sources::SourceServer;
use common::{stderr, stdout};
use std::process::{Command, Output};

const BODY: &str = r#"{"synthetic":true,"observations":[{"id":"a1","realtime":"2024-03-01","date":"2024-02-01","value":"3.1"},{"id":"a2","realtime":"2024-03-01","date":"2024-03-01","value":7}]}"#;

const CONFIG: &str = "[ingest]\nuser_agent = \"pt-test/1.0\"\n\n[[universe]]\nsymbol = \"SPY\"\nasset_class = \"equity\"\nshortable = true\n\n[[sources]]\nname = \"fred\"\ntransport = \"http\"\nhost = \"https://data.example.invalid\"\nrequest = \"/observations\"\nformat = \"json_rows\"\nrecord_kind = \"observation\"\nrows = \"/observations\"\nfields = { external_id = \"/id\", published_at = \"/realtime\", date = \"/date\", value = \"/value\" }\n";

const FIRST: &str =
    "fred fetched=1 not_due=0 payloads=1 records=2 duplicates=0 rejected=0 errors=0\n";
const SECOND: &str =
    "fred fetched=0 not_due=1 payloads=0 records=0 duplicates=0 rejected=0 errors=0\n";
const FAILED: &str =
    "fred fetched=1 not_due=0 payloads=0 records=0 duplicates=0 rejected=0 errors=1\n";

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

fn tick(e: &Env, url: &str) -> Output {
    Command::new(env!("CARGO_BIN_EXE_trader"))
        .arg("--config")
        .arg(e.dir.path().join("cfg.toml"))
        .args(["ingest", "tick"])
        .current_dir(e.dir.path())
        .env("HOME", e.home.path())
        .env("PT_OWNER_FILE", e.home.path().join("owner.toml"))
        .env("PT_SOURCE_URL_FRED", url)
        .env_remove("PT_CONFIG")
        .env_remove("PT_SECRETS_FILE")
        .output()
        .unwrap()
}

#[test]
fn second_tick_inside_the_interval_prints_not_due_and_sends_no_request() {
    // R-767
    let server = SourceServer::start(200, BODY);
    let e = env();
    let first = tick(&e, &server.url);
    assert_eq!(first.status.code(), Some(0), "{}", stderr(&first));
    assert_eq!(stdout(&first), FIRST);
    assert_eq!(server.requests(), 1);
    let second = tick(&e, &server.url);
    assert_eq!(second.status.code(), Some(0), "{}", stderr(&second));
    assert_eq!(stdout(&second), SECOND);
    assert_eq!(server.requests(), 1);
}

#[test]
fn second_tick_after_a_server_error_fetches_again() {
    // R-767 negative case: only a successful fetch makes a source not due
    let server = SourceServer::start(500, "synthetic failure");
    let e = env();
    let first = tick(&e, &server.url);
    assert_eq!(first.status.code(), Some(1), "{}", stderr(&first));
    assert_eq!(stdout(&first), FAILED);
    let second = tick(&e, &server.url);
    assert_eq!(second.status.code(), Some(1), "{}", stderr(&second));
    assert_eq!(stdout(&second), FAILED);
    assert_eq!(server.requests(), 2);
}
