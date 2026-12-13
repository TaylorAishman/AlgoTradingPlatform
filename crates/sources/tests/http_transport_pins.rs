//! R-950 (D-252, D-164, S1-X15): `HttpTransport::get` refuses a request without a leading `/`
//! before the secret lookup and before any request, names a missing secret by
//! `sources[].secret`, and sends the request text as written.

use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;

use pt_alpaca::limiter::Sleeper;
use pt_config::secrets::Secret;
use pt_config::sources::{ForEach, Format, IngestCfg, RecordKind, SourceCfg, Transport};
use pt_sources::error::SourcesError;
use pt_sources::transport::{Fetched, HttpTransport, Transport as _};

const KEY: &str = "FAKE-SOURCE-KEY";

struct NoSleep;

impl Sleeper for NoSleep {
    fn sleep(&self, _d: Duration) {}
}

fn source(name: &str, auth_header: &str, secret: &str) -> SourceCfg {
    SourceCfg {
        name: name.to_string(),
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

fn macro_src() -> SourceCfg {
    source("macro", "x-key", "fred")
}

fn open_src() -> SourceCfg {
    source("open", "", "")
}

fn cfg() -> IngestCfg {
    IngestCfg {
        enabled: true,
        user_agent: "pt-test-agent/1.0 (fake@example.invalid)".to_string(),
        timeout_secs: 5,
        max_body_bytes: 1024,
        time_zone_default: "America/New_York".to_string(),
    }
}

fn keys(pairs: &[(&str, &str)]) -> BTreeMap<String, Secret> {
    pairs
        .iter()
        .map(|(k, v)| (k.to_string(), Secret::new(v.to_string())))
        .collect()
}

/// A loopback server and a transport mapping `macro` and `open` to it.
fn setup(secrets: BTreeMap<String, Secret>) -> (Arc<tiny_http::Server>, String, HttpTransport) {
    let server = Arc::new(tiny_http::Server::http("127.0.0.1:0").expect("bind loopback"));
    let port = server.server_addr().to_ip().expect("ip address").port();
    let url = format!("http://127.0.0.1:{port}");
    let bases = BTreeMap::from([
        ("macro".to_string(), url.clone()),
        ("open".to_string(), url.clone()),
    ]);
    let t = HttpTransport::with_base_urls(&cfg(), secrets, Arc::new(NoSleep), bases)
        .expect("loopback base urls");
    (server, url, t)
}

/// Answers one request with `served`; returns its url and its `x-key` header.
fn answer_one(
    server: &Arc<tiny_http::Server>,
) -> std::thread::JoinHandle<(String, Option<String>)> {
    let server = Arc::clone(server);
    std::thread::spawn(move || {
        let req = server.recv().expect("receive");
        let key = req
            .headers()
            .iter()
            .find(|h| h.field.equiv("x-key"))
            .map(|h| h.value.to_string());
        let url = req.url().to_string();
        req.respond(tiny_http::Response::from_data(b"served".to_vec()))
            .expect("respond");
        (url, key)
    })
}

fn nothing_sent(server: &tiny_http::Server) {
    assert!(server.try_recv().expect("try_recv").is_none());
}

#[test]
fn request_without_leading_slash_is_path_error_before_secret_and_send() {
    // R-950 (1), D-252
    let (server, url, t) = setup(BTreeMap::new());
    let full = format!("{url}/x");
    for r in ["series", "", "@other.example/x", "?id=1", full.as_str()] {
        let err = t.get(&macro_src(), r).unwrap_err();
        assert_eq!(err, SourcesError::Path(r.to_string()));
        assert_eq!(err.to_string(), format!("invalid path: {r}"));
        nothing_sent(&server);
    }
}

#[test]
fn missing_secret_is_named_by_secret_key_and_leaks_nothing() {
    // R-950 (2), D-164, S1-X15
    let (server, _url, t) = setup(keys(&[("macro", KEY)]));
    let err = t.get(&macro_src(), "/series").unwrap_err();
    assert_eq!(err, SourcesError::Secret("fred".to_string()));
    assert_eq!(err.to_string(), "missing source secret: fred");
    nothing_sent(&server);
    assert!(!format!("{err:?}").contains(KEY));
    assert!(!format!("{t:?}").contains(KEY));
}

#[test]
fn missing_secret_of_one_source_leaves_the_open_source_served() {
    // R-950 (3)
    let (server, _url, t) = setup(BTreeMap::new());
    assert_eq!(
        t.get(&macro_src(), "/series").unwrap_err(),
        SourcesError::Secret("fred".to_string())
    );
    nothing_sent(&server);
    let h = answer_one(&server);
    let got = t.get(&open_src(), "/open").expect("open source served");
    assert_eq!(got.status, 200);
    assert_eq!(
        h.join().expect("server thread"),
        ("/open".to_string(), None)
    );
}

#[test]
fn new_with_empty_secrets_refuses_before_any_request() {
    // R-950 (3): `new` reaches no host
    let t = HttpTransport::new(&cfg(), BTreeMap::new(), Arc::new(NoSleep)).expect("new");
    assert_eq!(
        t.get(&macro_src(), "/series").unwrap_err(),
        SourcesError::Secret("fred".to_string())
    );
    assert_eq!(
        t.get(&macro_src(), "series").unwrap_err(),
        SourcesError::Path("series".to_string())
    );
}

#[test]
fn request_is_sent_as_written_with_the_key_of_the_secret_name() {
    // R-950 (4), D-252
    let (server, _url, t) = setup(keys(&[("fred", KEY), ("macro", "FAKE-OTHER-KEY")]));
    let h = answer_one(&server);
    let got = t
        .get(&macro_src(), "/series?id=A%20B&from=2024-03-01&n=2")
        .expect("served");
    assert_eq!(
        got,
        Fetched {
            status: 200,
            body: b"served".to_vec()
        }
    );
    let (url, key) = h.join().expect("server thread");
    assert_eq!(url, "/series?id=A%20B&from=2024-03-01&n=2");
    assert_eq!(key.as_deref(), Some(KEY));
}

#[test]
fn fetched_and_transport_have_the_required_derives() {
    // R-950 (5): compile-time
    fn needs_debug<T: std::fmt::Debug>() {}
    fn needs_value_eq<T: Clone + PartialEq + Eq>() {}
    needs_debug::<Fetched>();
    needs_debug::<HttpTransport>();
    needs_value_eq::<Fetched>();
    let f = Fetched {
        status: 200,
        body: vec![1],
    };
    assert_eq!(f.clone(), f);
    assert!(format!("{f:?}").contains("200"));
    let t = HttpTransport::new(&cfg(), BTreeMap::new(), Arc::new(NoSleep)).expect("new");
    assert!(!format!("{t:?}").is_empty());
}
