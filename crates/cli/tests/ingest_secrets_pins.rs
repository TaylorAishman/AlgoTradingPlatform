//! R-1019 (D-330, D-164, S1-X15): `trader ingest tick` and `trader ingest probe` refuse a
//! `PT_SECRETS_FILE` that cannot be loaded before any request; `status` and `derive` do not read it.

mod common;

use common::sources::SourceServer;
use common::{stderr, stdout};
use std::os::unix::fs::PermissionsExt;
use std::process::{Command, Output};

const BODY: &str = r#"{"synthetic":true,"observations":[{"id":"a1","realtime":"2024-03-01","date":"2024-02-01","value":"3.1"},{"id":"a2","realtime":"2024-03-01","date":"2024-03-01","value":7}]}"#;

/// The shape lines of the R-772 body, in byte order: the test sorts the printed lines.
const SHAPE: [&str; 6] = [
    "/observations/0/date: string",
    "/observations/0/id: string",
    "/observations/0/realtime: string",
    "/observations/0/value: string",
    "/observations: array[2]",
    "/synthetic: bool",
];

const TICK_LINE: &str =
    "fred fetched=1 not_due=0 payloads=1 records=2 duplicates=0 rejected=0 errors=0";
const PREFIX: &str = "source keys could not be loaded from PT_SECRETS_FILE: ";

const CONFIG: &str = "[ingest]\nuser_agent = \"pt-test/1.0\"\n\n[[universe]]\nsymbol = \"SPY\"\nasset_class = \"equity\"\nshortable = true\n\n[[sources]]\nname = \"fred\"\ntransport = \"http\"\nhost = \"https://data.example.invalid\"\nrequest = \"/observations\"\nformat = \"json_rows\"\nrecord_kind = \"observation\"\nrows = \"/observations\"\nfields = { external_id = \"/id\", published_at = \"/realtime\", date = \"/date\", value = \"/value\" }\n";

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

/// Writes `source-keys.toml` with `text` and `mode` into the directory of the test.
fn keys_file(e: &Env, text: &str, mode: u32) -> String {
    let path = e.dir.path().join("source-keys.toml");
    std::fs::write(&path, text).unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(mode)).unwrap();
    path.display().to_string()
}

/// Runs `trader ingest <args>` with `PT_SECRETS_FILE` set to `secrets`.
fn ingest(e: &Env, args: &[&str], url: &str, secrets: &str) -> Output {
    Command::new(env!("CARGO_BIN_EXE_trader"))
        .arg("--config")
        .arg(e.dir.path().join("cfg.toml"))
        .arg("ingest")
        .args(args)
        .current_dir(e.dir.path())
        .env("HOME", e.home.path())
        .env("PT_OWNER_FILE", e.home.path().join("owner.toml"))
        .env("PT_SOURCE_URL_FRED", url)
        .env("PT_SECRETS_FILE", secrets)
        .env_remove("PT_CONFIG")
        .env_remove("APCA_API_KEY_ID")
        .env_remove("APCA_API_SECRET_KEY")
        .output()
        .unwrap()
}

fn assert_refused(out: &Output, server: &SourceServer, e: &Env) {
    assert_eq!(out.status.code(), Some(1), "{}", stderr(out));
    assert_eq!(stdout(out), "");
    let text = stderr(out);
    assert_eq!(text.lines().count(), 1, "{text}");
    let v: serde_json::Value = serde_json::from_str(text.trim_end_matches('\n')).unwrap();
    assert_eq!(v["level"], "error", "{text}");
    let message = v["message"].as_str().unwrap();
    assert!(message.starts_with(PREFIX), "{text}");
    assert!(!text.contains("FAKE-SOURCE-KEY"), "{text}");
    assert_eq!(server.requests(), 0);
    assert!(!e.dir.path().join("t.sqlite").exists());
}

/// Runs `tick` and `probe --source fred` on fresh directories and servers; `make` gives the
/// value of `PT_SECRETS_FILE` for a directory.
fn both(make: impl Fn(&Env) -> String, check: impl Fn(&[&str], &Output, &SourceServer, &Env)) {
    let commands: [&[&str]; 2] = [&["tick"], &["probe", "--source", "fred"]];
    commands.iter().for_each(|args| {
        let server = SourceServer::start(200, BODY);
        let e = env();
        let secrets = make(&e);
        let out = ingest(&e, args, &server.url, &secrets);
        check(args, &out, &server, &e);
    });
}

fn refused(make: impl Fn(&Env) -> String) {
    both(make, |_, out, server, e| assert_refused(out, server, e));
}

fn accepted(make: impl Fn(&Env) -> String) {
    both(make, |args, out, server, _| {
        assert_eq!(out.status.code(), Some(0), "{}", stderr(out));
        assert!(out.stderr.is_empty(), "{}", stderr(out));
        assert_eq!(server.requests(), 1);
        let text = stdout(out);
        if args[0] == "tick" {
            assert_eq!(text, format!("{TICK_LINE}\n"));
        } else {
            let mut lines: Vec<&str> = text.lines().collect();
            lines.sort_unstable();
            assert_eq!(lines, SHAPE, "{text}");
        }
    });
}

#[test]
fn keys_file_of_mode_0644_is_refused() {
    // R-1019 (1)
    refused(|e| keys_file(e, "[sources]\nfred = \"FAKE-SOURCE-KEY\"", 0o644));
}

#[test]
fn keys_file_that_does_not_exist_is_refused() {
    // R-1019 (2)
    refused(|e| e.dir.path().join("missing-keys.toml").display().to_string());
}

#[test]
fn keys_file_that_is_not_toml_is_refused() {
    // R-1019 (3)
    refused(|e| keys_file(e, "FAKE-SOURCE-KEY = = not toml", 0o600));
}

#[test]
fn keys_file_with_an_unknown_top_level_key_is_refused() {
    // R-1019 (4)
    refused(|e| keys_file(e, "other = \"FAKE-SOURCE-KEY\"", 0o600));
}

#[test]
fn empty_secrets_variable_loads_no_keys_and_the_command_runs() {
    // R-1019 (5)
    accepted(|_| String::new());
}

#[test]
fn empty_keys_file_of_mode_0600_loads_no_keys_and_the_command_runs() {
    // R-1019 (6)
    accepted(|e| keys_file(e, "", 0o600));
}

#[test]
fn status_and_derive_do_not_read_the_secrets_file() {
    // R-1019 (7)
    let cases: [(&[&str], &str); 2] = [
        (&["status"], "fred last_ok=never records=0 backfilled=0\n"),
        (
            &["derive"],
            "documents=0 duplicates=0 features=0 skipped=0\n",
        ),
    ];
    let makers: [fn(&Env) -> String; 2] = [
        |e| keys_file(e, "[sources]\nfred = \"FAKE-SOURCE-KEY\"", 0o644),
        |e| e.dir.path().join("missing-keys.toml").display().to_string(),
    ];
    cases.iter().for_each(|(args, line)| {
        makers.iter().for_each(|make| {
            let server = SourceServer::start(200, BODY);
            let e = env();
            let secrets = make(&e);
            let out = ingest(&e, args, &server.url, &secrets);
            assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
            assert!(out.stderr.is_empty(), "{}", stderr(&out));
            assert_eq!(stdout(&out), *line);
            assert_eq!(server.requests(), 0);
        });
    });
}
