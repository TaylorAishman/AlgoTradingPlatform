//! R-874 (D-164, D-276): `trader ingest tick` sends a source's secret header from the secrets file.

mod common;

use common::{stderr, stdout};
use std::io::{Read, Write};
use std::net::TcpListener;
use std::os::unix::fs::PermissionsExt;
use std::process::{Command, Output};
use std::sync::{Arc, Mutex};

const BODY: &str = r#"{"synthetic":true,"observations":[{"id":"a1","realtime":"2024-03-01"},{"id":"a2","realtime":"2024-03-01"}]}"#;

const MAPPING: &str = "format = \"json_rows\"\nrecord_kind = \"observation\"\nrows = \"/observations\"\nfields = { external_id = \"/id\", published_at = \"/realtime\" }\n";

/// A loopback server that keeps the text of every request it receives.
struct Recorder {
    url: String,
    seen: Arc<Mutex<Vec<String>>>,
}

impl Recorder {
    fn start() -> Recorder {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind loopback");
        let url = format!("http://{}", listener.local_addr().unwrap());
        let seen = Arc::new(Mutex::new(Vec::new()));
        let log = Arc::clone(&seen);
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let Ok(mut s) = stream else { break };
                let mut buf = Vec::new();
                let mut chunk = [0u8; 1024];
                while !buf.windows(4).any(|w| w == b"\r\n\r\n") {
                    match s.read(&mut chunk) {
                        Ok(0) | Err(_) => break,
                        Ok(n) => buf.extend_from_slice(&chunk[..n]),
                    }
                }
                log.lock()
                    .unwrap()
                    .push(String::from_utf8_lossy(&buf).into_owned());
                let reply = format!(
                    "HTTP/1.1 200 X\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{BODY}",
                    BODY.len()
                );
                let _ = s.write_all(reply.as_bytes());
            }
        });
        Recorder { url, seen }
    }

    fn requests(&self) -> Vec<String> {
        self.seen.lock().unwrap().clone()
    }

    /// The values of the header `name` (compared in lower case) over all requests.
    fn header_values(&self, name: &str) -> Vec<String> {
        let prefix = format!("{name}:");
        self.requests()
            .iter()
            .flat_map(|r| r.lines().map(str::to_string).collect::<Vec<_>>())
            .filter(|l| l.to_lowercase().starts_with(&prefix))
            .map(|l| l[prefix.len()..].trim().to_string())
            .collect()
    }
}

fn keyed_source(name: &str, header: &str, secret: &str) -> String {
    format!(
        "\n[[sources]]\nname = \"{name}\"\ntransport = \"http\"\nhost = \"https://data.example.invalid\"\nrequest = \"/observations\"\nauth_header = \"{header}\"\nsecret = \"{secret}\"\n{MAPPING}"
    )
}

struct Case {
    dir: tempfile::TempDir,
    home: tempfile::TempDir,
}

impl Case {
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

    /// Writes a secrets file with mode 600 and returns its path.
    fn secrets(&self, text: &str) -> String {
        let path = self.dir.path().join("secrets.toml");
        std::fs::write(&path, text).unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600)).unwrap();
        path.display().to_string()
    }

    fn tick(&self, overrides: &[(&str, &str)]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_trader"))
            .arg("--config")
            .arg(self.dir.path().join("cfg.toml"))
            .args(["ingest", "tick"])
            .current_dir(self.dir.path())
            .env("HOME", self.home.path())
            .env("PT_OWNER_FILE", self.home.path().join("owner.toml"))
            .env_remove("APCA_API_KEY_ID")
            .env_remove("APCA_API_SECRET_KEY")
            .env_remove("PT_CONFIG")
            .env_remove("PT_SECRETS_FILE")
            .envs(overrides.iter().copied())
            .output()
            .unwrap()
    }
}

#[test]
fn each_source_sends_its_own_secret_from_the_file_and_never_prints_it() {
    // R-874
    let fred = Recorder::start();
    let bls = Recorder::start();
    let case = Case::new(&[
        keyed_source("fred", "x-key", "fred"),
        keyed_source("bls", "x-token", "bls"),
    ]);
    let secrets = case.secrets("[sources]\nfred = \"FAKE-SOURCE-KEY\"\nbls = \"FAKE-OTHER-KEY\"\n");
    let out = case.tick(&[
        ("PT_SECRETS_FILE", &secrets),
        ("PT_SOURCE_URL_FRED", &fred.url),
        ("PT_SOURCE_URL_BLS", &bls.url),
    ]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    // R-784: lines in config order (fred, then bls). Both servers answer the same BODY, and
    // payloads are keyed by sha256, so the second source's payload is not new.
    assert_eq!(
        stdout(&out),
        "fred fetched=1 not_due=0 payloads=1 records=2 duplicates=0 rejected=0 errors=0\nbls fetched=1 not_due=0 payloads=0 records=2 duplicates=0 rejected=0 errors=0\n"
    );
    assert_eq!(fred.header_values("x-key"), vec!["FAKE-SOURCE-KEY"]);
    assert_eq!(bls.header_values("x-token"), vec!["FAKE-OTHER-KEY"]);
    assert!(fred.header_values("x-token").is_empty());
    for key in ["FAKE-SOURCE-KEY", "FAKE-OTHER-KEY"] {
        assert!(!stdout(&out).contains(key));
        assert!(!stderr(&out).contains(key));
    }
}

#[test]
fn secrets_file_without_the_entry_counts_an_error_and_sends_no_request() {
    // R-874: no such entry in the secrets file
    let server = Recorder::start();
    let case = Case::new(&[keyed_source("fred", "x-key", "fred")]);
    let secrets = case.secrets("[sources]\nother = \"FAKE-UNUSED-KEY\"\n");
    let out = case.tick(&[
        ("PT_SECRETS_FILE", &secrets),
        ("PT_SOURCE_URL_FRED", &server.url),
    ]);
    assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
    assert_eq!(
        stdout(&out),
        "fred fetched=1 not_due=0 payloads=0 records=0 duplicates=0 rejected=0 errors=1\n"
    );
    assert!(server.requests().is_empty());
    assert!(!stdout(&out).contains("FAKE-UNUSED-KEY"));
    assert!(!stderr(&out).contains("FAKE-UNUSED-KEY"));
}

#[test]
fn secrets_file_without_a_sources_table_counts_an_error_and_sends_no_request() {
    // R-874: an absent [sources] table is an empty map
    let server = Recorder::start();
    let case = Case::new(&[keyed_source("fred", "x-key", "fred")]);
    let secrets = case.secrets("");
    let out = case.tick(&[
        ("PT_SECRETS_FILE", &secrets),
        ("PT_SOURCE_URL_FRED", &server.url),
    ]);
    assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
    assert_eq!(
        stdout(&out),
        "fred fetched=1 not_due=0 payloads=0 records=0 duplicates=0 rejected=0 errors=1\n"
    );
    assert!(server.requests().is_empty());
}
