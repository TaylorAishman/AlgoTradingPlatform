//! R-777 (D-130, D-164, S1-X15, D-194, D-195): `HttpTransport` sends one `GET` to the mapped
//! host with the user agent, the optional auth header and a total timeout, and refuses a body
//! over the size limit.

use std::collections::BTreeMap;
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::Duration;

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
    method: String,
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
}

fn reply(status: u16, body: &[u8]) -> Reply {
    Reply {
        status,
        body: body.to_vec(),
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
                method: req.method().to_string(),
                url: req.url().to_string(),
                headers: req
                    .headers()
                    .iter()
                    .map(|h| (h.field.to_string(), h.value.to_string()))
                    .collect(),
            });
            let resp = tiny_http::Response::from_data(r.body).with_status_code(r.status);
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

// R-777: method GET, the expanded path, the user agent and the auth header with the secret.
#[test]
fn get_sends_the_path_user_agent_and_auth_header() {
    let (url, handle) = serve(vec![reply(200, b"{\"a\":1}")]);
    let t = transport(&cfg(5, 1000), secrets(), &url).expect("transport");
    let got = t
        .get(&source("x-key", "fred"), "/series?id=GDP&n=2")
        .expect("fetched");
    assert_eq!(
        got,
        Fetched {
            status: 200,
            body: b"{\"a\":1}".to_vec()
        }
    );
    let seen = handle.join().expect("server");
    assert_eq!(seen.len(), 1);
    assert_eq!(seen[0].method, "GET");
    assert_eq!(seen[0].url, "/series?id=GDP&n=2");
    assert_eq!(seen[0].header("user-agent"), Some(AGENT));
    assert_eq!(seen[0].header("x-key"), Some(KEY));
}

// R-777: a 404 is a result, not an error.
#[test]
fn a_404_is_returned_as_fetched() {
    let (url, handle) = serve(vec![reply(404, b"nope")]);
    let t = transport(&cfg(5, 1000), secrets(), &url).expect("transport");
    let got = t
        .get(&source("x-key", "fred"), "/missing")
        .expect("fetched");
    assert_eq!(
        got,
        Fetched {
            status: 404,
            body: b"nope".to_vec()
        }
    );
    handle.join().expect("server");
}

// R-777: a body one byte over `max_body_bytes` is `TooLarge`, and the key is not in the error.
#[test]
fn a_body_one_byte_over_the_limit_is_too_large() {
    let (url, handle) = serve(vec![reply(200, &[b'a'; 17])]);
    let t = transport(&cfg(5, 16), secrets(), &url).expect("transport");
    let err = t
        .get(&source("x-key", "fred"), "/big")
        .expect_err("too large");
    assert_eq!(err, SourcesError::TooLarge);
    assert!(!err.to_string().contains(KEY));
    assert!(!format!("{err:?}").contains(KEY));
    assert!(!format!("{t:?}").contains(KEY));
    handle.join().expect("server");
}

// R-777: a missing secret is `Secret("fred")` before any request.
#[test]
fn a_missing_secret_is_refused_before_any_request() {
    let server = tiny_http::Server::http("127.0.0.1:0").expect("bind loopback");
    let port = server.server_addr().to_ip().expect("ip address").port();
    let url = format!("http://127.0.0.1:{port}");
    let t = transport(&cfg(5, 1000), BTreeMap::new(), &url).expect("transport");
    let err = t
        .get(&source("x-key", "fred"), "/series")
        .expect_err("no secret");
    assert_eq!(err, SourcesError::Secret("fred".to_string()));
    assert!(server.try_recv().expect("poll").is_none());
}

// R-777: a base URL that is not loopback is `Host`; neither its text nor `Debug` holds a key.
#[test]
fn a_non_loopback_base_url_is_a_host_error() {
    let Err(err) = transport(&cfg(5, 1000), secrets(), "https://example.com") else {
        panic!("a non-loopback host must be refused");
    };
    assert!(matches!(err, SourcesError::Host(_)), "{err:?}");
    assert!(!err.to_string().contains(KEY));
    assert!(!format!("{err:?}").contains(KEY));
}
