//! R-845: `stall_next` delays only the next reply.

use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::{Duration, Instant};

use pt_mock_model::server::MockModel;

/// An unstalled reply must return in under half the 300 ms stall, so a stall
/// that is not taken (and so delays every later reply) fails the test.
const UNSTALLED_LIMIT: Duration = Duration::from_millis(150);

fn post(mock: &MockModel, body: &str) -> (u16, String) {
    let url = mock.url();
    let addr = url.strip_prefix("http://").expect("url is http");
    let mut s = TcpStream::connect(addr).expect("connects");
    let req = format!(
        "POST /v1/chat/completions HTTP/1.1\r\nHost: {addr}\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
        body.len()
    );
    s.write_all(req.as_bytes()).expect("writes");
    let mut raw = String::new();
    s.read_to_string(&mut raw).expect("reads");
    let (head, rest) = raw.split_once("\r\n\r\n").expect("header end");
    let status = head
        .split_whitespace()
        .nth(1)
        .expect("status")
        .parse()
        .expect("number");
    (status, rest.to_string())
}

fn content(body: &str) -> String {
    let v: serde_json::Value = serde_json::from_str(body).expect("reply is JSON");
    v["choices"][0]["message"]["content"]
        .as_str()
        .expect("content")
        .to_string()
}

#[test]
#[ignore]
fn stall_next_delays_only_the_first_reply() {
    // R-845
    let mock = MockModel::start();
    mock.stall_next(300);

    let t = Instant::now();
    let (status, body) = post(&mock, "one");
    assert!(t.elapsed() >= Duration::from_millis(300));
    assert_eq!(status, 200);
    assert_eq!(content(&body), r#"{"allocation":{},"cash":"1"}"#);

    let t = Instant::now();
    let (status, body) = post(&mock, "two");
    assert!(
        t.elapsed() < UNSTALLED_LIMIT,
        "second reply took {:?}, the stall applies only to the next reply",
        t.elapsed()
    );
    assert_eq!(status, 200);
    assert_eq!(content(&body), r#"{"allocation":{},"cash":"1"}"#);
    assert_eq!(mock.requests(), vec!["one".to_string(), "two".to_string()]);
}
