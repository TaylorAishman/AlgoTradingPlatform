//! R-777 (D-130, D-164, S1-X15, D-194, D-195): the edge rows of `HttpTransport` - no auth header,
//! an empty body, a body of exactly the limit, the total timeout and a redirect not followed.

use std::collections::BTreeMap;
use std::net::TcpListener;
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use pt_alpaca::limiter::Sleeper;
use pt_config::secrets::Secret;
use pt_config::sources::{ForEach, Format, IngestCfg, RecordKind, SourceCfg, Transport};
use pt_sources::error::SourcesError;
use pt_sources::transport::{Fetched, HttpTransport, Transport as _};

const KEY: &str = "FAKE-SOURCE-KEY";
const AGENT: &str = "pt-test-agent/1.0 (fake@example.invalid)";

struct NoSleep;

impl Sleeper for NoSleep {
    fn sleep(&self, _d: Duration) {}
}

struct Seen {
    url: String,
    headers: Vec<(String, String)>,
}

impl Seen {
    fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }
}

struct Reply {
    status: u16,
    body: Vec<u8>,
    location: Option<String>,
}

fn reply(status: u16, body: &[u8]) -> Reply {
    Reply {
        status,
        body: body.to_vec(),
        location: None,
    }
}

/// Serves exactly one request per reply on a loopback port, then returns what it saw.
fn serve(replies: Vec<Reply>) -> (String, JoinHandle<Vec<Seen>>) {
    let server = tiny_http::Server::http("127.0.0.1:0").expect("bind loopback");
    let port = server.server_addr().to_ip().expect("ip address").port();
    let handle = std::thread::spawn(move || {
        let mut seen = Vec::new();
        for r in replies {
            let req = server.recv().expect("receive");
            seen.push(Seen {
                url: req.url().to_string(),
                headers: req
                    .headers()
                    .iter()
                    .map(|h| (h.field.to_string(), h.value.to_string()))
                    .collect(),
            });
            let mut resp = tiny_http::Response::from_data(r.body).with_status_code(r.status);
            if let Some(loc) = r.location {
                resp = resp.with_header(
                    tiny_http::Header::from_bytes(&b"Location"[..], loc.as_bytes())
                        .expect("header"),
                );
            }
            req.respond(resp).expect("respond");
        }
        seen
    });
    (format!("http://127.0.0.1:{port}"), handle)
}

fn source(auth_header: &str, secret: &str) -> SourceCfg {
    SourceCfg {
        name: "fred".to_string(),
        transport: Transport::Http,
        host: "api.example.invalid".to_string(),
        request: "/series".to_string(),
        for_each: ForEach::Once,
        of: String::new(),
        series: vec![],
        format: Format::JsonRows,
        record_kind: RecordKind::Observation,
        rows: String::new(),
        fields: BTreeMap::new(),
        min_interval_minutes: 60,
        max_requests_per_minute: 60,
        auth_header: auth_header.to_string(),
        secret: secret.to_string(),
        lookback_days: 7,
    }
}

fn cfg(timeout_secs: u32, max_body_bytes: u64) -> IngestCfg {
    IngestCfg {
        enabled: true,
        user_agent: AGENT.to_string(),
        timeout_secs,
        max_body_bytes,
        time_zone_default: "America/New_York".to_string(),
    }
}

fn secrets() -> BTreeMap<String, Secret> {
    BTreeMap::from([("fred".to_string(), Secret::new(KEY.to_string()))])
}

fn transport(
    cfg: &IngestCfg,
    secrets: BTreeMap<String, Secret>,
    url: &str,
) -> Result<HttpTransport, SourcesError> {
    let sleeper: Arc<dyn Sleeper> = Arc::new(NoSleep);
    let urls = BTreeMap::from([("fred".to_string(), url.to_string())]);
    HttpTransport::with_base_urls(cfg, secrets, sleeper, urls)
}

// R-777 edge "with and without auth": an empty auth_header sends no key header.
#[test]
fn get_without_auth_header_sends_no_key() {
    let (url, handle) = serve(vec![reply(200, b"{}")]);
    let t = transport(&cfg(5, 1000), secrets(), &url).expect("transport");
    let got = t.get(&source("", ""), "/open").expect("fetched");
    assert_eq!(got.status, 200);
    let seen = handle.join().expect("server");
    assert_eq!(seen[0].url, "/open");
    assert_eq!(seen[0].header("user-agent"), Some(AGENT));
    assert_eq!(seen[0].header("x-key"), None);
    assert!(seen[0].headers.iter().all(|(_, v)| !v.contains(KEY)));
}

// R-777 edge "empty body returned".
#[test]
fn an_empty_body_is_returned_empty() {
    let (url, handle) = serve(vec![reply(200, b"")]);
    let t = transport(&cfg(5, 1000), secrets(), &url).expect("transport");
    let got = t.get(&source("x-key", "fred"), "/empty").expect("fetched");
    assert_eq!(
        got,
        Fetched {
            status: 200,
            body: vec![]
        }
    );
    handle.join().expect("server");
}

// R-777 edge "one byte over the limit": a body of exactly the limit passes.
#[test]
fn a_body_of_exactly_the_limit_is_returned() {
    let body = vec![b'a'; 16];
    let (url, handle) = serve(vec![reply(200, &body)]);
    let t = transport(&cfg(5, 16), secrets(), &url).expect("transport");
    let got = t.get(&source("x-key", "fred"), "/edge").expect("fetched");
    assert_eq!(got, Fetched { status: 200, body });
    handle.join().expect("server");
}

// R-777 edge "total timeout from ingest.timeout_secs": a server that never answers gives a
// transport error after the one-second total timeout, without the key in the text.
#[test]
fn a_silent_server_ends_at_the_total_timeout() {
    let silent = TcpListener::bind("127.0.0.1:0").expect("bind");
    let url = format!(
        "http://127.0.0.1:{}",
        silent.local_addr().expect("addr").port()
    );
    let t = transport(&cfg(1, 1000), secrets(), &url).expect("transport");
    let err = t
        .get(&source("x-key", "fred"), "/slow")
        .expect_err("timeout");
    assert!(matches!(err, SourcesError::Transport(_)), "{err:?}");
    assert!(!err.to_string().contains(KEY));
    assert!(!format!("{err:?}").contains(KEY));
}

/// The `ingest.timeout_secs` of the timed timeout test.
const TIMEOUT_SECS: u32 = 1;
/// A `get` against a silent server must end before this, so a timeout other than
/// `TIMEOUT_SECS` (for example `TIMEOUT_SECS + 5`, or a fixed 5 s) fails the test.
const TIMEOUT_CEILING: Duration = Duration::from_secs(4);

// R-777 edge "total timeout from ingest.timeout_secs": the `get` against a server that never
// answers ends no sooner than `ingest.timeout_secs` and well before any other timeout. It reads
// the wall clock, so it runs only in the T3 job (R-622, ST-26).
#[test]
#[ignore = "T3: wall clock"]
fn a_silent_server_ends_after_ingest_timeout_secs() {
    let silent = TcpListener::bind("127.0.0.1:0").expect("bind");
    let url = format!(
        "http://127.0.0.1:{}",
        silent.local_addr().expect("addr").port()
    );
    let t = transport(&cfg(TIMEOUT_SECS, 1000), secrets(), &url).expect("transport");
    let start = Instant::now();
    let result = t.get(&source("x-key", "fred"), "/slow");
    let elapsed = start.elapsed();
    let err = result.expect_err("timeout");
    assert!(matches!(err, SourcesError::Transport(_)), "{err:?}");
    let floor = Duration::from_secs(u64::from(TIMEOUT_SECS));
    assert!(
        elapsed >= floor,
        "ended after {elapsed:?}, before {floor:?}"
    );
    assert!(
        elapsed < TIMEOUT_CEILING,
        "ended after {elapsed:?}, not before {TIMEOUT_CEILING:?}"
    );
}

// R-777 (D-195): a 302 is returned as `Fetched { status: 302 }` with its body after one request;
// the server named by `location` receives nothing, so the key never follows.
#[test]
fn a_redirect_is_returned_and_not_followed() {
    let second = tiny_http::Server::http("127.0.0.1:0").expect("bind second");
    let second_port = second.server_addr().to_ip().expect("ip address").port();
    let (url, handle) = serve(vec![Reply {
        status: 302,
        body: b"moved".to_vec(),
        location: Some(format!("http://127.0.0.1:{second_port}/next")),
    }]);
    let t = transport(&cfg(5, 1000), secrets(), &url).expect("transport");
    let got = t.get(&source("x-key", "fred"), "/old").expect("fetched");
    assert_eq!(
        got,
        Fetched {
            status: 302,
            body: b"moved".to_vec()
        }
    );
    let seen = handle.join().expect("server");
    assert_eq!(seen.len(), 1);
    assert_eq!(seen[0].header("x-key"), Some(KEY));
    assert!(second.try_recv().expect("poll").is_none());
}
