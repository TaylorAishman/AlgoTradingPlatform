//! R-875 (D-130, D-276, D-304): `trader ingest tick` serves `alpaca` and `file` sources.

mod common;

use common::sources::SourceServer;
use common::{stderr, stdout};
use pt_mock_alpaca::server::MockAlpaca;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::{Arc, Mutex};

const CSV: &str =
    "# synthetic\nid,published,name,scheduled_at\nm1,2024-01-05,FOMC,2024-03-20T14:00:00-04:00\n";

const NEWS: &str = r#"{"synthetic":true,"observations":[{"id":"a1","realtime":"2024-03-01"}]}"#;

const NEWS_PATH: &str = "/v1beta1/synthetic-news";

const KEY_ID: &str = "FAKE-KEY-ID";
const SECRET: &str = "FAKE-SECRET-KEY";

const MAPPING: &str = "format = \"json_rows\"\nrecord_kind = \"observation\"\nrows = \"/observations\"\nfields = { external_id = \"/id\", published_at = \"/realtime\" }\n";

fn file_source(request: &str) -> String {
    format!("\n[[sources]]\nname = \"events\"\ntransport = \"file\"\nrequest = \"{request}\"\nformat = \"csv\"\nrecord_kind = \"event\"\nfields = {{ external_id = \"id\", published_at = \"published\", name = \"name\", scheduled_at = \"scheduled_at\" }}\n")
}

fn alpaca_source() -> String {
    format!("\n[[sources]]\nname = \"news\"\ntransport = \"alpaca\"\nrequest = \"{NEWS_PATH}\"\n{MAPPING}")
}

fn http_source() -> String {
    format!("\n[[sources]]\nname = \"fred\"\ntransport = \"http\"\nhost = \"https://data.example.invalid\"\nrequest = \"/observations\"\n{MAPPING}")
}

struct Case {
    dir: tempfile::TempDir,
    home: tempfile::TempDir,
}

impl Case {
    /// Writes `paper.toml` and the CSV body `events.csv` beside it.
    fn new(sources: &[String]) -> Case {
        let dir = tempfile::tempdir().unwrap();
        let home = tempfile::tempdir().unwrap();
        let text = format!(
            "[ingest]\nuser_agent = \"pt-test/1.0\"\n\n[[universe]]\nsymbol = \"SPY\"\nasset_class = \"equity\"\nshortable = true\n{}\n[run]\ndb_path = \"{}\"\noutput_dir = \"{}\"\n",
            sources.concat(),
            dir.path().join("t.sqlite").display(),
            dir.path().join("reports").display()
        );
        std::fs::write(dir.path().join("paper.toml"), text).unwrap();
        std::fs::write(dir.path().join("events.csv"), CSV).unwrap();
        std::fs::write(home.path().join("owner.toml"), "stage = \"ingest\"\n").unwrap();
        Case { dir, home }
    }

    fn db_exists(&self) -> bool {
        self.dir.path().join("t.sqlite").exists()
    }

    /// Runs `trader --config <config> ingest <args>` in `cwd`; with `envs` added.
    fn run(&self, config: &Path, cwd: &Path, args: &[&str], envs: &[(&str, &str)]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_trader"))
            .arg("--config")
            .arg(config)
            .arg("ingest")
            .args(args)
            .current_dir(cwd)
            .env("HOME", self.home.path())
            .env("PT_OWNER_FILE", self.home.path().join("owner.toml"))
            .env_remove("APCA_API_KEY_ID")
            .env_remove("APCA_API_SECRET_KEY")
            .env_remove("PT_CONFIG")
            .env_remove("PT_SECRETS_FILE")
            .env_remove("PT_ALPACA_DATA_URL")
            .env_remove("PT_ALPACA_TRADING_URL")
            .envs(envs.iter().copied())
            .output()
            .unwrap()
    }

    fn tick(&self, envs: &[(&str, &str)]) -> Output {
        let cfg: PathBuf = self.dir.path().join("paper.toml");
        self.run(&cfg, self.dir.path(), &["tick"], envs)
    }
}

const KEYED: [(&str, &str); 2] = [("APCA_API_KEY_ID", KEY_ID), ("APCA_API_SECRET_KEY", SECRET)];

const EVENTS_OK: &str =
    "events fetched=1 not_due=0 payloads=1 records=1 duplicates=0 rejected=0 errors=0\n";
const EVENTS_ERR: &str =
    "events fetched=1 not_due=0 payloads=0 records=0 duplicates=0 rejected=0 errors=1\n";
const NEWS_OK: &str =
    "news fetched=1 not_due=0 payloads=1 records=1 duplicates=0 rejected=0 errors=0\n";

#[test]
fn file_source_beside_the_config_is_read_whatever_the_working_directory() {
    // R-875: `--config <dir>/paper.toml`, run from another directory
    let case = Case::new(&[file_source("events.csv")]);
    let elsewhere = tempfile::tempdir().unwrap();
    let cfg = case.dir.path().join("paper.toml");
    let out = case.run(&cfg, elsewhere.path(), &["tick"], &[]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert_eq!(stdout(&out), EVENTS_OK);
}

#[test]
fn file_source_is_read_with_a_config_path_that_has_no_directory_part() {
    // R-875: `--config paper.toml`, run in the directory holding both files
    let case = Case::new(&[file_source("events.csv")]);
    let out = case.run(Path::new("paper.toml"), case.dir.path(), &["tick"], &[]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert_eq!(stdout(&out), EVENTS_OK);
}

#[test]
fn file_request_leaving_the_root_counts_an_error() {
    // R-875: `../x`
    let case = Case::new(&[file_source("../x")]);
    let out = case.tick(&[]);
    assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
    assert_eq!(stdout(&out), EVENTS_ERR);
}

#[test]
fn file_request_with_a_leading_slash_counts_an_error() {
    // R-875: `/events.csv`
    let case = Case::new(&[file_source("/events.csv")]);
    let out = case.tick(&[]);
    assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
    assert_eq!(stdout(&out), EVENTS_ERR);
}

#[test]
fn alpaca_source_reads_the_mock_data_host_with_one_get() {
    // R-875: reply_next answers before the auth check
    let mock = MockAlpaca::start();
    mock.reply_next("GET", NEWS_PATH, 200, NEWS);
    let case = Case::new(&[alpaca_source()]);
    let url = mock.url();
    let out = case.tick(&[
        KEYED[0],
        KEYED[1],
        ("PT_ALPACA_TRADING_URL", &url),
        ("PT_ALPACA_DATA_URL", &url),
    ]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert_eq!(stdout(&out), NEWS_OK);
    let gets: Vec<String> = mock
        .requests()
        .into_iter()
        .filter(|r| r.method == "GET" && r.path == NEWS_PATH)
        .map(|r| r.path)
        .collect();
    assert_eq!(gets, [NEWS_PATH]);
}

#[test]
fn alpaca_source_sends_both_key_headers_with_the_fake_keys() {
    // R-875 (D-304): a listener of the test's own keeps the request text
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind loopback");
    let url = format!("http://{}", listener.local_addr().unwrap());
    let seen = Arc::new(Mutex::new(String::new()));
    let log = Arc::clone(&seen);
    std::thread::spawn(move || {
        let Ok((mut s, _)) = listener.accept() else {
            return;
        };
        let mut buf = Vec::new();
        let mut chunk = [0u8; 1024];
        while !buf.windows(4).any(|w| w == b"\r\n\r\n") {
            match s.read(&mut chunk) {
                Ok(0) | Err(_) => break,
                Ok(n) => buf.extend_from_slice(&chunk[..n]),
            }
        }
        *log.lock().unwrap() = String::from_utf8_lossy(&buf).into_owned();
        let reply = format!(
            "HTTP/1.1 200 X\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{NEWS}",
            NEWS.len()
        );
        let _ = s.write_all(reply.as_bytes());
    });
    let case = Case::new(&[alpaca_source()]);
    let out = case.tick(&[KEYED[0], KEYED[1], ("PT_ALPACA_DATA_URL", &url)]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert_eq!(stdout(&out), NEWS_OK);
    let text = seen.lock().unwrap().clone();
    let header = |name: &str| -> Vec<String> {
        let prefix = format!("{name}:");
        text.lines()
            .filter(|l| l.to_lowercase().starts_with(&prefix))
            .map(|l| l[prefix.len()..].trim().to_string())
            .collect()
    };
    assert_eq!(header("apca-api-key-id"), [KEY_ID]);
    assert_eq!(header("apca-api-secret-key"), [SECRET]);
}

/// Asserts the refusal of R-875 (Revision 13): exit 1, nothing on standard output, no request
/// to the source server and no store file.
fn assert_refused(case: &Case, server: &SourceServer, out: &Output) {
    assert_eq!(out.status.code(), Some(1), "{}", stderr(out));
    assert_eq!(stdout(out), "");
    assert_eq!(server.requests(), 0);
    assert!(!case.db_exists());
}

#[test]
fn tick_with_an_alpaca_source_and_no_key_exits_one_before_any_request() {
    // R-875
    let server = SourceServer::start(200, NEWS);
    let case = Case::new(&[http_source(), alpaca_source()]);
    let out = case.tick(&[("PT_SOURCE_URL_FRED", &server.url)]);
    assert_refused(&case, &server, &out);
}

#[test]
fn tick_with_an_alpaca_source_and_a_non_loopback_data_url_exits_one_before_any_request() {
    // R-875: fake keys and PT_ALPACA_DATA_URL=https://example.com
    let server = SourceServer::start(200, NEWS);
    let case = Case::new(&[http_source(), alpaca_source()]);
    let out = case.tick(&[
        KEYED[0],
        KEYED[1],
        ("PT_ALPACA_DATA_URL", "https://example.com"),
        ("PT_SOURCE_URL_FRED", &server.url),
    ]);
    assert_refused(&case, &server, &out);
}

#[test]
fn probe_with_an_alpaca_source_and_no_key_exits_one_before_any_request() {
    // R-875: `ingest probe` builds the client too
    let server = SourceServer::start(200, NEWS);
    let case = Case::new(&[http_source(), alpaca_source()]);
    let cfg = case.dir.path().join("paper.toml");
    let out = case.run(
        &cfg,
        case.dir.path(),
        &["probe", "--source", "fred"],
        &[("PT_SOURCE_URL_FRED", &server.url)],
    );
    assert_refused(&case, &server, &out);
}
