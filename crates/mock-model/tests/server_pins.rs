//! R-885: the mock answers a `POST` on any path, refuses other methods with an
//! empty 405, records refused requests and reports zero tokens by default.

use std::io::{Read, Write};
use std::net::TcpStream;

use pt_mock_model::server::MockModel;

const DEFAULT_CONTENT: &str = r#"{"allocation":{},"cash":"1"}"#;

/// Returns the status, the lower-cased header block and the body.
fn send(mock: &MockModel, method: &str, path: &str, body: &str) -> (u16, String, String) {
    let url = mock.url();
    let addr = url.strip_prefix("http://").expect("url is http");
    let mut s = TcpStream::connect(addr).expect("connects");
    let req = format!(
        "{method} {path} HTTP/1.1\r\nHost: {addr}\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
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
    (status, head.to_lowercase(), rest.to_string())
}

fn assert_default_reply(body: &str) {
    let v: serde_json::Value = serde_json::from_str(body).expect("reply is JSON");
    assert_eq!(
        v["choices"][0]["message"]["content"].as_str(),
        Some(DEFAULT_CONTENT)
    );
    assert_eq!(v["usage"]["prompt_tokens"].as_u64(), Some(0));
    assert_eq!(v["usage"]["completion_tokens"].as_u64(), Some(0));
}

#[test]
fn post_to_root_path_gets_the_default_reply_with_zero_tokens() {
    // R-885
    let mock = MockModel::start();
    let (status, _, body) = send(&mock, "POST", "/", "q");
    assert_eq!(status, 200);
    assert_default_reply(&body);
}

#[test]
fn post_to_another_path_gets_the_default_reply_with_zero_tokens() {
    // R-885
    let mock = MockModel::start();
    let (status, _, body) = send(&mock, "POST", "/other/path", "q");
    assert_eq!(status, 200);
    assert_default_reply(&body);
}

#[test]
fn get_is_refused_with_an_empty_405_body() {
    // R-885
    let mock = MockModel::start();
    let (status, _, body) = send(&mock, "GET", "/v1/chat/completions", "g");
    assert_eq!(status, 405);
    assert_eq!(body, "");
}

#[test]
fn refused_get_consumes_no_scripted_reply() {
    // R-885
    let mock = MockModel::start();
    mock.script(&["b1"]);
    let (s1, _, b1) = send(&mock, "GET", "/", "g");
    assert_eq!((s1, b1.as_str()), (405, ""));
    let (s2, _, b2) = send(&mock, "POST", "/", "p");
    assert_eq!((s2, b2.as_str()), (200, "b1"));
}

#[test]
fn refused_request_body_is_recorded_in_order() {
    // R-885, R-844 revision 1
    let mock = MockModel::start();
    send(&mock, "GET", "/", "g");
    send(&mock, "POST", "/", "p");
    assert_eq!(mock.requests(), vec!["g".to_string(), "p".to_string()]);
}

#[test]
fn empty_request_body_is_recorded_as_the_empty_text() {
    // R-885 edge case E
    let mock = MockModel::start();
    let (status, _, body) = send(&mock, "POST", "/", "");
    assert_eq!(status, 200);
    assert_default_reply(&body);
    assert_eq!(mock.requests(), vec![String::new()]);
}

#[test]
fn replies_carry_the_json_content_type() {
    // R-885: the default reply, a refusal and a scripted reply
    let mock = MockModel::start();
    mock.script(&["b1"]);
    let (_, refused, _) = send(&mock, "GET", "/", "g");
    let (_, scripted, _) = send(&mock, "POST", "/", "p");
    let (_, default, _) = send(&mock, "POST", "/x", "p");
    for head in [refused, scripted, default] {
        assert!(
            head.contains("content-type: application/json"),
            "header block: {head}"
        );
    }
}
