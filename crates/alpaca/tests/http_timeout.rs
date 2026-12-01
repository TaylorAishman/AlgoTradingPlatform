use std::net::TcpListener;
use std::sync::Arc;
use std::time::Duration;

use pt_alpaca::auth::Credentials;
use pt_alpaca::endpoints::Endpoints;
use pt_alpaca::error::AlpacaError;
use pt_alpaca::http::{HttpClient, REQUEST_TIMEOUT};
use pt_alpaca::limiter::{MonoClock, RateLimiter, Sleeper, SystemClock};
use pt_alpaca::orders_write::cancel_order;

struct NoSleep;

impl Sleeper for NoSleep {
    fn sleep(&self, _d: Duration) {}
}

/// A listener that accepts connections and never answers.
fn silent_listener() -> (TcpListener, String) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind loopback");
    listener.set_nonblocking(true).expect("nonblocking");
    let url = format!("http://127.0.0.1:{}", listener.local_addr().unwrap().port());
    (listener, url)
}

/// Connections waiting on the listener; they are kept open so nothing answers.
fn count_connections(listener: &TcpListener, held: &mut Vec<std::net::TcpStream>) -> usize {
    let mut n = 0;
    while let Ok((stream, _)) = listener.accept() {
        held.push(stream);
        n += 1;
    }
    n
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
        Duration::from_millis(200),
    )
}

// R-573: the default timeout is 30 seconds.
#[test]
fn request_timeout_is_thirty_seconds() {
    assert_eq!(REQUEST_TIMEOUT, Duration::from_secs(30));
}

// R-573: a GET that gets no answer fails with Transport, with one connection (no retry).
#[test]
fn get_without_answer_is_transport_error_and_not_retried() {
    let (listener, url) = silent_listener();
    let http = client(&url);
    let result = http.get_trading("/v2/clock");
    assert!(
        matches!(result, Err(AlpacaError::Transport(_))),
        "got {result:?}"
    );
    let mut held = Vec::new();
    assert_eq!(count_connections(&listener, &mut held), 1);
}

// R-573: a cancel that gets no answer fails with Transport, with one connection (no retry).
#[test]
fn cancel_order_without_answer_is_transport_error_and_not_retried() {
    let (listener, url) = silent_listener();
    let http = client(&url);
    let result = cancel_order(&http, "x");
    assert!(
        matches!(result, Err(AlpacaError::Transport(_))),
        "got {result:?}"
    );
    let mut held = Vec::new();
    assert_eq!(count_connections(&listener, &mut held), 1);
}

// R-573 edge: a listener that accepts and closes the connection at once gives Transport.
#[test]
fn get_on_connection_closed_at_once_is_transport_error() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind loopback");
    let url = format!("http://127.0.0.1:{}", listener.local_addr().unwrap().port());
    let closer = std::thread::spawn(move || {
        let (stream, _) = listener.accept().expect("accept");
        drop(stream);
        // The listener is dropped here too, so a retry would be refused, not hang.
    });
    let http = client(&url);
    let result = http.get_trading("/v2/clock");
    closer.join().expect("closer thread");
    assert!(
        matches!(result, Err(AlpacaError::Transport(_))),
        "got {result:?}"
    );
}
