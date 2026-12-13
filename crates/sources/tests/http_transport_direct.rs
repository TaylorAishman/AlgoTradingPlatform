//! R-910 (D-194): `HttpTransport` ignores the proxy environment variables. This file holds this
//! one test, so the process environment is not shared with another test (Arch section 10).

use std::collections::BTreeMap;
use std::net::TcpListener;
use std::sync::Arc;
use std::time::Duration;

use pt_alpaca::limiter::Sleeper;
use pt_config::secrets::Secret;
use pt_config::sources::{ForEach, Format, IngestCfg, RecordKind, SourceCfg, Transport};
use pt_sources::transport::{Fetched, HttpTransport, Transport as _};

struct NoSleep;

impl Sleeper for NoSleep {
    fn sleep(&self, _d: Duration) {}
}

const BODY: &[u8] = b"{\"synthetic\": true}";

fn source() -> SourceCfg {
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
        auth_header: "x-key".to_string(),
        secret: "fred".to_string(),
        lookback_days: 7,
    }
}

// R-910: with the eight proxy variables set as the rule states, `get` reaches the source
// server directly: status 200, the body served, one request recorded, and the proxy listener
// receives nothing (one `accept` returns `WouldBlock`).
#[test]
fn get_ignores_the_proxy_variables() {
    let proxy = TcpListener::bind("127.0.0.1:0").expect("bind proxy");
    proxy.set_nonblocking(true).expect("nonblocking");
    let proxy_url = format!(
        "http://127.0.0.1:{}",
        proxy.local_addr().expect("addr").port()
    );
    let set = [
        "ALL_PROXY",
        "all_proxy",
        "HTTPS_PROXY",
        "https_proxy",
        "HTTP_PROXY",
        "http_proxy",
    ];
    let unset = ["NO_PROXY", "no_proxy"];
    let previous: Vec<_> = set
        .iter()
        .chain(unset.iter())
        .map(|name| (*name, std::env::var_os(name)))
        .collect();
    for name in set {
        std::env::set_var(name, &proxy_url);
    }
    for name in unset {
        std::env::remove_var(name);
    }

    let server = Arc::new(tiny_http::Server::http("127.0.0.1:0").expect("bind loopback"));
    let port = server.server_addr().to_ip().expect("ip address").port();
    let worker = server.clone();
    let handle = std::thread::spawn(move || {
        let mut seen = Vec::new();
        for req in worker.incoming_requests() {
            seen.push(req.url().to_string());
            req.respond(tiny_http::Response::from_data(BODY.to_vec()))
                .expect("respond");
        }
        seen
    });

    let cfg = IngestCfg {
        enabled: true,
        user_agent: "pt-test-agent/1.0 (fake@example.invalid)".to_string(),
        timeout_secs: 5,
        max_body_bytes: 1000,
        time_zone_default: "America/New_York".to_string(),
    };
    let secrets = BTreeMap::from([(
        "fred".to_string(),
        Secret::new("FAKE-SOURCE-KEY".to_string()),
    )]);
    let urls = BTreeMap::from([("fred".to_string(), format!("http://127.0.0.1:{port}"))]);
    let sleeper: Arc<dyn Sleeper> = Arc::new(NoSleep);
    let t = HttpTransport::with_base_urls(&cfg, secrets, sleeper, urls).expect("transport");
    let got = t.get(&source(), "/series");
    server.unblock();
    let recorded = handle.join().expect("server thread");
    let proxy_poll = proxy.accept();

    for (name, value) in previous {
        match value {
            Some(value) => std::env::set_var(name, value),
            None => std::env::remove_var(name),
        }
    }

    assert_eq!(
        got.expect("fetched"),
        Fetched {
            status: 200,
            body: BODY.to_vec()
        }
    );
    assert_eq!(recorded, vec!["/series".to_string()]);
    match proxy_poll {
        Ok(_) => panic!("the proxy listener received a connection"),
        Err(err) => assert_eq!(err.kind(), std::io::ErrorKind::WouldBlock),
    }
}
