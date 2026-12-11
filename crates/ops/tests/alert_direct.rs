use chrono::{TimeZone, Utc};
use pt_ops::alert::{Alerter, Level};
use pt_store::db::Store;
use std::net::TcpListener;
use std::sync::Arc;

// R-907 (D-194): with the proxy variables set in upper and lower case and NO_PROXY removed, the
// webhook post reaches the server directly: the call returns true, the server recorded one
// POST, and the proxy listener receives no connection. This file holds this one test, so the
// process environment is not shared with another test.
#[test]
fn webhook_post_ignores_the_proxy_variables() {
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
    let mut previous = Vec::new();
    for name in all_eight {
        previous.push((name, std::env::var_os(name)));
    }
    for name in [
        "HTTP_PROXY",
        "http_proxy",
        "HTTPS_PROXY",
        "https_proxy",
        "ALL_PROXY",
        "all_proxy",
    ] {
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
            seen.push(req.method().to_string());
            req.respond(tiny_http::Response::empty(200))
                .expect("respond");
        }
        seen
    });

    let store = Store::open_in_memory().expect("store");
    let t = Utc.with_ymd_and_hms(2026, 3, 2, 14, 30, 0).unwrap();
    let alerter = Alerter::new(Some(format!("http://127.0.0.1:{port}/hook")), vec![]);
    let sent = alerter.alert(&store, Level::Critical, "halt_set", "msg", Some(2), t);
    server.unblock();
    let seen = handle.join().expect("server thread");
    let proxy_poll = proxy.accept();

    for (name, value) in previous {
        match value {
            Some(value) => std::env::set_var(name, value),
            None => std::env::remove_var(name),
        }
    }

    assert!(sent, "the webhook must be reached directly");
    assert_eq!(seen, vec!["POST".to_string()]);
    match proxy_poll {
        Ok(_) => panic!("the proxy listener received a connection"),
        Err(err) => assert_eq!(
            err.kind(),
            std::io::ErrorKind::WouldBlock,
            "the proxy poll must return WouldBlock"
        ),
    }
}
