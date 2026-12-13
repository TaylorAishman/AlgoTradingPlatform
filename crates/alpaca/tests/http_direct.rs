use std::net::TcpListener;
use std::sync::Arc;
use std::time::Duration;

use pt_alpaca::auth::Credentials;
use pt_alpaca::endpoints::Endpoints;
use pt_alpaca::http::HttpClient;
use pt_alpaca::limiter::{MonoClock, RateLimiter, Sleeper, SystemClock};

struct NoSleep;

impl Sleeper for NoSleep {
    fn sleep(&self, _d: Duration) {}
}

fn client(url: &str) -> HttpClient {
    let sleeper: Arc<dyn Sleeper> = Arc::new(NoSleep);
    let mono: Arc<dyn MonoClock> = Arc::new(SystemClock::new());
    let limiter = RateLimiter::new(u32::MAX, mono, sleeper.clone()).expect("limiter");
    let endpoints = Endpoints::with_overrides(Some(url), Some(url)).expect("loopback");
    HttpClient::with_timeout(
        endpoints,
        Credentials::new("FAKEKEYID".to_string(), "FAKESECRET".to_string()),
        limiter,
        sleeper,
        Duration::from_secs(2),
    )
}

// R-906 (D-194): with the proxy variables set in upper and lower case and NO_PROXY removed, a
// GET reaches the server directly: Ok("{}"), one request with both key headers, and the proxy
// listener receives no connection. This file holds this one test, so the process environment
// is not shared with another test.
#[test]
fn get_trading_ignores_the_proxy_variables() {
    let proxy = TcpListener::bind("127.0.0.1:0").expect("bind proxy");
    proxy.set_nonblocking(true).expect("nonblocking");
    let proxy_url = format!("http://127.0.0.1:{}", proxy.local_addr().unwrap().port());
    let all_eight = [
        "HTTP_PROXY",
        "http_proxy",
        "HTTPS_PROXY",
        "https_proxy",
        "ALL_PROXY",
        "all_proxy",
        "NO_PROXY",
        "no_proxy",
    ];
    let previous: Vec<_> = all_eight
        .iter()
        .map(|name| (*name, std::env::var_os(name)))
        .collect();
    for name in &all_eight[..6] {
        std::env::set_var(name, &proxy_url);
    }
    std::env::remove_var("NO_PROXY");
    std::env::remove_var("no_proxy");

    let server = Arc::new(tiny_http::Server::http("127.0.0.1:0").expect("bind loopback"));
    let port = server.server_addr().to_ip().expect("ip address").port();
    let worker = server.clone();
    let handle = std::thread::spawn(move || {
        let mut seen = Vec::new();
        for req in worker.incoming_requests() {
            let header = |name: &'static str| {
                req.headers()
                    .iter()
                    .find(|h| h.field.equiv(name))
                    .map(|h| h.value.to_string())
            };
            seen.push((
                req.url().to_string(),
                header("APCA-API-KEY-ID"),
                header("APCA-API-SECRET-KEY"),
            ));
            req.respond(tiny_http::Response::from_string("{}"))
                .expect("respond");
        }
        seen
    });

    let http = client(&format!("http://127.0.0.1:{port}"));
    let result = http.get_trading("/v2/account");
    server.unblock();
    let seen = handle.join().expect("server thread");
    let proxy_poll = proxy.accept();

    for (name, value) in previous {
        match value {
            Some(value) => std::env::set_var(name, value),
            None => std::env::remove_var(name),
        }
    }

    assert_eq!(result.expect("direct reply"), "{}");
    assert_eq!(
        seen,
        vec![(
            "/v2/account".to_string(),
            Some("FAKEKEYID".to_string()),
            Some("FAKESECRET".to_string())
        )]
    );
    match proxy_poll {
        Ok(_) => panic!("the proxy listener received a connection"),
        Err(err) => assert_eq!(
            err.kind(),
            std::io::ErrorKind::WouldBlock,
            "the proxy poll must return WouldBlock"
        ),
    }
}
