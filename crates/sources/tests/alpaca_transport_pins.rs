//! R-982 (D-300, D-195, D-294): `AlpacaTransport::get` refuses a request without a leading `/`,
//! and returns each reply of `get_data` as Arch 6.4 "`AlpacaTransport`, exact" states.
//! Local mock servers and fake keys only; the test reads no environment variable.

use std::collections::BTreeMap;
use std::io::ErrorKind;
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use pt_alpaca::http::loopback_client;
use pt_config::sources::{ForEach, Format, RecordKind, SourceCfg, Transport};
use pt_mock_alpaca::server::MockAlpaca;
use pt_sources::error::SourcesError;
use pt_sources::transport::{AlpacaTransport, Fetched, Transport as _};

const P: &str = "/v1beta1/synthetic-news";

fn source_with(auth_header: &str, secret: &str, requests_per_minute: u32) -> SourceCfg {
    SourceCfg {
        name: "news".to_string(),
        transport: Transport::Alpaca,
        host: String::new(),
        request: P.to_string(),
        for_each: ForEach::Once,
        of: String::new(),
        series: vec![],
        format: Format::JsonRows,
        record_kind: RecordKind::Observation,
        rows: String::new(),
        fields: BTreeMap::new(),
        min_interval_minutes: 60,
        max_requests_per_minute: requests_per_minute,
        auth_header: auth_header.to_string(),
        secret: secret.to_string(),
        lookback_days: 7,
    }
}

fn source() -> SourceCfg {
    source_with("", "", 60)
}

fn fetched(status: u16, body: &str) -> Fetched {
    Fetched {
        status,
        body: body.as_bytes().to_vec(),
    }
}

// R-982 (1): a rejected 422 returns its status and the body bytes, after one request.
#[test]
fn rejected_422_returns_status_and_body_after_one_request() {
    let mock = MockAlpaca::start();
    mock.reply_next("GET", P, 422, "{\"message\":\"bad\"}");
    let client = loopback_client(&mock.url()).expect("loopback client");
    let got = AlpacaTransport::new(&client).get(&source(), P);
    assert_eq!(got.expect("fetched"), fetched(422, "{\"message\":\"bad\"}"));
    assert_eq!(mock.requests().len(), 1);
}

// R-982 (2): 401, 404 and 302 each return their status and body after one request.
#[test]
fn other_rejected_statuses_return_status_and_body_after_one_request() {
    let cases = [
        (401, "{\"message\":\"denied\"}"),
        (404, "{\"message\":\"none\"}"),
        (302, "moved"),
    ];
    for (status, body) in cases {
        let mock = MockAlpaca::start();
        mock.reply_next("GET", P, status, body);
        let client = loopback_client(&mock.url()).expect("loopback client");
        let got = AlpacaTransport::new(&client).get(&source(), P);
        assert_eq!(
            got.expect("fetched"),
            fetched(status, body),
            "status {status}"
        );
        assert_eq!(mock.requests().len(), 1, "status {status}");
    }
}

// R-982 (3): any 2xx is returned as status 200.
#[test]
fn status_201_is_returned_as_200_with_the_body() {
    let mock = MockAlpaca::start();
    mock.reply_next("GET", P, 201, "{\"synthetic\":true}");
    let client = loopback_client(&mock.url()).expect("loopback client");
    let got = AlpacaTransport::new(&client).get(&source(), P);
    assert_eq!(got.expect("fetched"), fetched(200, "{\"synthetic\":true}"));
}

// R-982 (4): a 500 or a 429 left after the retries returns its status, an empty body, five requests.
#[test]
fn exhausted_500_and_429_return_status_with_empty_body_after_five_requests() {
    for status in [500, 429] {
        let mock = MockAlpaca::start();
        mock.fail_next(5, status);
        let client = loopback_client(&mock.url()).expect("loopback client");
        let got = AlpacaTransport::new(&client).get(&source(), P);
        assert_eq!(
            got.expect("fetched"),
            fetched(status, ""),
            "status {status}"
        );
        assert_eq!(mock.requests().len(), 5, "status {status}");
    }
}

// R-982 (5): a 500 twice, then 200, returns 200 and the body after three requests.
#[test]
fn two_500s_then_200_return_200_with_the_body_after_three_requests() {
    let mock = MockAlpaca::start();
    mock.fail_next(2, 500);
    mock.reply_next("GET", P, 200, "{\"synthetic\":true}");
    let client = loopback_client(&mock.url()).expect("loopback client");
    let got = AlpacaTransport::new(&client).get(&source(), P);
    assert_eq!(got.expect("fetched"), fetched(200, "{\"synthetic\":true}"));
    assert_eq!(mock.requests().len(), 3);
}

// R-982 (6): a request without a leading `/` is `Path` before any request is sent.
#[test]
fn request_without_leading_slash_is_a_path_error_and_sends_nothing() {
    let mock = MockAlpaca::start();
    let client = loopback_client(&mock.url()).expect("loopback client");
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind loopback");
    listener.set_nonblocking(true).expect("non-blocking");
    let port = listener.local_addr().expect("local addr").port();
    let at_form = format!("@127.0.0.1:{port}/x");
    let transport = AlpacaTransport::new(&client);
    for bad in ["v1beta1/x", "", at_form.as_str()] {
        let err = transport.get(&source(), bad).expect_err("refused");
        assert!(matches!(&err, SourcesError::Path(r) if r == bad), "{err:?}");
        assert_eq!(err.to_string(), format!("invalid path: {bad}"));
    }
    assert!(mock.requests().is_empty());
    let accepted = listener
        .accept()
        .expect_err("nothing was sent to the listener");
    assert_eq!(accepted.kind(), ErrorKind::WouldBlock);
}

// R-982 (7): a connection closed without a byte is `Transport`, and no key is in the error text.
#[test]
fn closed_connection_is_a_transport_error_without_the_keys() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind loopback");
    let port = listener.local_addr().expect("local addr").port();
    let accepting = listener.try_clone().expect("clone listener");
    let stop = Arc::new(AtomicBool::new(false));
    let stop_seen = Arc::clone(&stop);
    let closer = std::thread::spawn(move || {
        while let Ok((conn, _)) = accepting.accept() {
            drop(conn);
            if stop_seen.load(Ordering::SeqCst) {
                break;
            }
        }
    });
    let client = loopback_client(&format!("http://127.0.0.1:{port}")).expect("loopback client");
    let got = AlpacaTransport::new(&client).get(&source(), P);
    stop.store(true, Ordering::SeqCst);
    drop(TcpStream::connect(("127.0.0.1", port)).expect("wake the closer"));
    closer.join().expect("closer thread");
    let err = got.expect_err("transport failure");
    assert!(matches!(err, SourcesError::Transport(_)), "{err:?}");
    for text in [err.to_string(), format!("{err:?}")] {
        assert!(!text.contains("loopback-key"), "{text}");
        assert!(!text.contains("loopback-secret"), "{text}");
    }
    drop(listener);
}

// R-982 (8): `max_requests_per_minute` and the auth fields of the source take no slot.
#[test]
fn three_gets_send_three_requests_whatever_the_source_rate_limit() {
    let mock = MockAlpaca::start();
    mock.reply_next("GET", P, 200, "{}");
    mock.reply_next("GET", P, 200, "{}");
    mock.reply_next("GET", P, 200, "{}");
    let client = loopback_client(&mock.url()).expect("loopback client");
    let limited = source_with("x-key", "fred", 1);
    let transport = AlpacaTransport::new(&client);
    let statuses = [0, 1, 2].map(|_| transport.get(&limited, P).expect("fetched").status);
    assert_eq!(statuses, [200, 200, 200]);
    assert_eq!(mock.requests().len(), 3);
}
