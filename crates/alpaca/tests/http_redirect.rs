mod common;

use std::sync::Arc;

use chrono::NaiveDate;
use pt_alpaca::auth::Credentials;
use pt_alpaca::endpoints::Endpoints;
use pt_alpaca::error::AlpacaError;
use pt_alpaca::http::HttpClient;
use pt_alpaca::limiter::{MonoClock, RateLimiter, Sleeper};
use pt_alpaca::orders_write::{cancel_order, submit_order, NewOrder};
use pt_gate::gate::{AuthContext, Gate, OrderPermit, OrderSummary};
use pt_gate::owner::{OwnerFile, Stage};

use common::{Fake, Seen};

const STATUSES: [u16; 5] = [301, 302, 303, 307, 308];

/// A loopback server that records every request and answers each with `reply`
/// (status, optional location). It runs until `stop`.
struct Server {
    url: String,
    server: Arc<tiny_http::Server>,
    handle: std::thread::JoinHandle<Vec<Seen>>,
}

impl Server {
    fn start(status: u16, location: Option<String>) -> Server {
        let server = Arc::new(tiny_http::Server::http("127.0.0.1:0").expect("bind loopback"));
        let port = server.server_addr().to_ip().expect("ip address").port();
        let worker = server.clone();
        let handle = std::thread::spawn(move || {
            let mut seen = Vec::new();
            for mut req in worker.incoming_requests() {
                let mut text = String::new();
                std::io::Read::read_to_string(req.as_reader(), &mut text).expect("read body");
                seen.push(Seen {
                    method: req.method().to_string(),
                    url: req.url().to_string(),
                    headers: req
                        .headers()
                        .iter()
                        .map(|h| (h.field.to_string(), h.value.to_string()))
                        .collect(),
                    body: text,
                });
                let mut resp = tiny_http::Response::from_string("moved").with_status_code(status);
                if let Some(loc) = &location {
                    resp = resp.with_header(
                        tiny_http::Header::from_bytes(&b"Location"[..], loc.as_bytes())
                            .expect("header"),
                    );
                }
                req.respond(resp).expect("respond");
            }
            seen
        });
        Server {
            url: format!("http://127.0.0.1:{port}"),
            server,
            handle,
        }
    }

    fn stop(self) -> Vec<Seen> {
        self.server.unblock();
        self.handle.join().expect("server thread")
    }
}

/// A redirecting server and the second server its `location` names.
fn pair(status: u16) -> (Server, Server) {
    let second = Server::start(200, None);
    let first = Server::start(status, Some(format!("{}/elsewhere", second.url)));
    (first, second)
}

fn client(url: &str, fake: &Arc<Fake>) -> HttpClient {
    let mono: Arc<dyn MonoClock> = fake.clone();
    let sleeper: Arc<dyn Sleeper> = fake.clone();
    let limiter = RateLimiter::new(200, mono, sleeper.clone()).expect("a limit of 200 is accepted");
    let endpoints = Endpoints::with_overrides(Some(url), Some(url)).expect("loopback");
    HttpClient::new(
        endpoints,
        Credentials::new("FAKEKEYID".to_string(), "FAKESECRET".to_string()),
        limiter,
        sleeper,
    )
}

fn day(d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 12, d).unwrap()
}

fn permit() -> OrderPermit {
    let gate = Gate::new(OwnerFile {
        stage: Stage::Paper,
        strategy_allowlist: vec!["fake-strategy".to_string()],
        account_flat_confirmed_on: Some(day(1)),
        ..OwnerFile::default()
    });
    let summary = OrderSummary {
        client_order_id: "pt-a-1".to_string(),
        symbol: "SPY".to_string(),
        side: "buy".to_string(),
        qty: 10,
    };
    let ctx = AuthContext {
        strategy_id: "fake-strategy".to_string(),
        today: day(2),
        halted: false,
        risk_reducing: false,
        is_first_order: false,
        first_order_already_sent: false,
    };
    gate.authorize(&summary, &ctx).expect("permit")
}

fn order() -> NewOrder {
    NewOrder {
        client_order_id: "pt-a-1".to_string(),
        symbol: "SPY".to_string(),
        side: "buy".to_string(),
        qty: 10,
    }
}

fn assert_rejected(result: Result<impl std::fmt::Debug, AlpacaError>, status: u16, msg: &str) {
    match result {
        Err(AlpacaError::Rejected {
            status: got,
            message,
        }) => {
            assert_eq!(got, status);
            assert_eq!(message, msg);
        }
        other => panic!("status {status}: got {other:?}"),
    }
}

// R-905: a 3xx on a trading GET is Rejected with the reply body, after one request that carries
// both key headers; the server named by `location` sees nothing; no wait.
#[test]
fn get_trading_does_not_follow_a_redirect() {
    for status in STATUSES {
        let (first, second) = pair(status);
        let fake = Fake::new();
        let http = client(&first.url, &fake);
        let result = http.get_trading("/v2/account");
        assert_rejected(result, status, "moved");
        let seen = first.stop();
        assert_eq!(seen.len(), 1, "status {status}");
        assert_eq!(seen[0].method, "GET");
        assert_eq!(seen[0].path(), "/v2/account");
        assert_eq!(seen[0].header("APCA-API-KEY-ID"), Some("FAKEKEYID"));
        assert_eq!(seen[0].header("APCA-API-SECRET-KEY"), Some("FAKESECRET"));
        assert_eq!(second.stop().len(), 0, "status {status}");
        assert_eq!(fake.sleeps(), Vec::new(), "status {status}");
    }
}

// R-905: the data base URL is not followed either (status 302).
#[test]
fn get_data_does_not_follow_a_redirect() {
    let (first, second) = pair(302);
    let fake = Fake::new();
    let http = client(&first.url, &fake);
    let result = http.get_data("/v2/stocks/bars?symbols=SPY");
    assert_rejected(result, 302, "moved");
    let seen = first.stop();
    assert_eq!(seen.len(), 1);
    assert_eq!(seen[0].method, "GET");
    assert_eq!(seen[0].path(), "/v2/stocks/bars");
    assert_eq!(seen[0].header("APCA-API-KEY-ID"), Some("FAKEKEYID"));
    assert_eq!(seen[0].header("APCA-API-SECRET-KEY"), Some("FAKESECRET"));
    assert_eq!(second.stop().len(), 0);
    assert_eq!(fake.sleeps(), Vec::new());
}

// R-905: a cancel answered 307 is Rejected with status 307 after one DELETE, none at the second.
#[test]
fn cancel_order_does_not_follow_a_redirect() {
    let (first, second) = pair(307);
    let fake = Fake::new();
    let http = client(&first.url, &fake);
    let result = cancel_order(&http, "x");
    match result {
        Err(AlpacaError::Rejected { status, .. }) => assert_eq!(status, 307),
        other => panic!("got {other:?}"),
    }
    let seen = first.stop();
    assert_eq!(seen.len(), 1);
    assert_eq!(seen[0].method, "DELETE");
    assert_eq!(seen[0].path(), "/v2/orders/x");
    assert_eq!(second.stop().len(), 0);
    assert_eq!(fake.sleeps(), Vec::new());
}

// R-905: an order POST answered 307 or 308 is Rejected with that status after one POST, none at
// the second, and is not an order reject.
#[test]
fn submit_order_does_not_follow_a_redirect() {
    for status in [307, 308] {
        let (first, second) = pair(status);
        let fake = Fake::new();
        let http = client(&first.url, &fake);
        let err = submit_order(&http, permit(), &order()).unwrap_err();
        assert!(!err.is_order_reject(), "status {status}");
        match err {
            AlpacaError::Rejected { status: got, .. } => assert_eq!(got, status),
            other => panic!("got {other:?}"),
        }
        let seen = first.stop();
        assert_eq!(seen.len(), 1, "status {status}");
        assert_eq!(seen[0].method, "POST");
        assert_eq!(seen[0].path(), "/v2/orders");
        assert_eq!(second.stop().len(), 0, "status {status}");
        assert_eq!(fake.sleeps(), Vec::new(), "status {status}");
    }
}
