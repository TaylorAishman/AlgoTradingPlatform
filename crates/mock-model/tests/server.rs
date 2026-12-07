//! R-843, R-844: the scripted mock model server answers in order and records
//! every request body. Requests go over a raw loopback socket.

use std::io::{Read, Write};
use std::net::TcpStream;

use pt_mock_model::server::MockModel;

const DEFAULT_CONTENT: &str = r#"{"allocation":{},"cash":"1"}"#;

fn send(mock: &MockModel, method: &str, body: &str) -> (u16, String) {
    let url = mock.url();
    let addr = url.strip_prefix("http://").expect("url is http");
    let mut s = TcpStream::connect(addr).expect("connects");
    let req = format!(
        "{method} /v1/chat/completions HTTP/1.1\r\nHost: {addr}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
        body.len()
    );
    s.write_all(req.as_bytes()).expect("writes");
    let mut raw = String::new();
    s.read_to_string(&mut raw).expect("reads");
    let (head, rest) = raw.split_once("\r\n\r\n").expect("header end");
    let status: u16 = head
        .split_whitespace()
        .nth(1)
        .expect("status")
        .parse()
        .expect("number");
    (status, rest.to_string())
}

fn post(mock: &MockModel, body: &str) -> (u16, String) {
    send(mock, "POST", body)
}

fn default_content(body: &str) -> String {
    let v: serde_json::Value = serde_json::from_str(body).expect("reply is JSON");
    v["choices"][0]["message"]["content"]
        .as_str()
        .expect("content is a string")
        .to_string()
}

#[test]
fn script_answers_bodies_in_order_then_the_default_reply() {
    // R-843
    let mock = MockModel::start();
    mock.script(&["b1", "b2"]);
    assert_eq!(post(&mock, "q1"), (200, "b1".to_string()));
    assert_eq!(post(&mock, "q2"), (200, "b2".to_string()));
    let (status, body) = post(&mock, "q3");
    assert_eq!(status, 200);
    assert_eq!(default_content(&body), DEFAULT_CONTENT);
}

#[test]
fn empty_script_answers_the_default_reply() {
    // R-843 edge: empty script
    let mock = MockModel::start();
    let (status, body) = post(&mock, "q");
    assert_eq!(status, 200);
    assert_eq!(default_content(&body), DEFAULT_CONTENT);
}

#[test]
fn reply_next_is_served_before_the_script() {
    // R-843
    let mock = MockModel::start();
    mock.script(&["b1"]);
    mock.reply_next(503, "x");
    assert_eq!(post(&mock, "q1"), (503, "x".to_string()));
    assert_eq!(post(&mock, "q2"), (200, "b1".to_string()));
}

#[test]
fn get_is_refused_with_405() {
    // R-843 edge: GET gives 405
    let mock = MockModel::start();
    let (status, _) = send(&mock, "GET", "");
    assert_eq!(status, 405);
}

#[test]
fn requests_lists_bodies_verbatim_in_order() {
    // R-844
    let mock = MockModel::start();
    post(&mock, "first {\"a\":1}");
    post(&mock, " second\n");
    assert_eq!(
        mock.requests(),
        vec!["first {\"a\":1}".to_string(), " second\n".to_string()]
    );
}

#[test]
fn new_mock_has_no_requests() {
    // R-844
    let mock = MockModel::start();
    assert!(mock.requests().is_empty());
}

#[test]
fn two_mocks_have_different_urls() {
    // R-844
    let a = MockModel::start();
    let b = MockModel::start();
    assert_ne!(a.url(), b.url());
}
