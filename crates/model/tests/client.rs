//! Tests of `ModelClient`: R-836, R-838 (D-159, D-131, S154-X08).
//! The content-type check uses a raw loopback listener, because the model
//! mock records bodies only.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::time::Duration;

use pt_mock_model::server::MockModel;
use pt_model::client::ModelClient;
use pt_model::error::ModelError;
use pt_model::wire::{request_json, ChatRequest, Message, Role};
use rust_decimal::Decimal;
use serde_json::json;

const PATH: &str = "/v1/chat/completions";
const T: Duration = Duration::from_secs(5);

fn user_message() -> Message {
    Message {
        role: Role::User,
        content: Some("hello".to_string()),
        tool_calls: Vec::new(),
        tool_call_id: None,
    }
}

fn with_request<R>(f: impl FnOnce(&ChatRequest, String) -> R) -> R {
    let messages = [user_message()];
    let tools = json!([]);
    let req = ChatRequest {
        model: "local",
        messages: &messages,
        tools: &tools,
        temperature: Decimal::ZERO,
        seed: 7,
        max_tokens: 64,
    };
    let body = request_json(&req);
    f(&req, body)
}

const OK_BODY: &str = r#"{"choices":[{"message":{"role":"assistant","content":"hi"}}],"usage":{"prompt_tokens":5,"completion_tokens":2}}"#;

fn refused(endpoint: &str) -> bool {
    match ModelClient::new(endpoint, PATH, T) {
        Err(ModelError::EndpointNotAllowed(_)) => true,
        Err(other) => panic!("expected EndpointNotAllowed for {endpoint:?}, got {other:?}"),
        Ok(_) => false,
    }
}

// R-836: a non-loopback host is refused.
#[test]
fn remote_https_endpoint_is_refused() {
    assert!(refused("https://api.example.com"));
}

// R-836: a loopback lookalike with userinfo is refused.
#[test]
fn userinfo_lookalike_endpoint_is_refused() {
    assert!(refused("http://127.0.0.1@evil.example"));
}

// R-836: the empty string is refused.
#[test]
fn empty_endpoint_is_refused() {
    assert!(refused(""));
}

fn refused_path(path: &str) -> bool {
    match ModelClient::new("http://localhost", path, T) {
        Err(ModelError::EndpointNotAllowed(_)) => true,
        Err(other) => panic!("expected EndpointNotAllowed for path {path:?}, got {other:?}"),
        Ok(_) => false,
    }
}

// R-836 (CWE-918): a path that adds userinfo moves the host off loopback.
#[test]
fn path_with_userinfo_host_is_refused() {
    assert!(refused_path("@evil.example/v1"));
}

// R-836: a path that does not start with `/` is refused.
#[test]
fn path_without_leading_slash_is_refused() {
    assert!(refused_path("v1/chat/completions"));
}

// R-836: an empty path and a path starting with `/` are accepted.
#[test]
fn empty_and_slash_paths_are_accepted() {
    assert!(!refused_path(""));
    assert!(!refused_path(PATH));
}

// R-836: loopback literal and the mock URL are accepted.
#[test]
fn loopback_and_mock_endpoints_are_accepted() {
    assert!(!refused("http://127.0.0.1:9"));
    let mock = MockModel::start();
    assert!(!refused(&mock.url()));
}

// R-838: body equals request_json, reply raw equals the served body.
#[test]
fn chat_posts_request_json_and_returns_raw_body() {
    let mock = MockModel::start();
    mock.script(&[OK_BODY]);
    let client = ModelClient::new(&mock.url(), PATH, T).unwrap();
    with_request(|req, body| {
        let reply = client.chat(req).unwrap();
        assert_eq!(reply.raw, OK_BODY);
        assert_eq!(reply.message.content.as_deref(), Some("hi"));
        assert_eq!((reply.prompt_tokens, reply.completion_tokens), (5, 2));
        assert_eq!(mock.requests(), vec![body]);
    });
}

// R-838: the content type is application/json.
#[test]
fn chat_sends_json_content_type() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let server = std::thread::spawn(move || {
        let (mut s, _) = listener.accept().unwrap();
        let mut buf = Vec::new();
        let mut chunk = [0u8; 4096];
        loop {
            let n = s.read(&mut chunk).unwrap();
            buf.extend_from_slice(&chunk[..n]);
            let text = String::from_utf8_lossy(&buf).into_owned();
            if let Some((head, rest)) = text.split_once("\r\n\r\n") {
                let len = head
                    .lines()
                    .find_map(|l| {
                        let (k, v) = l.split_once(':')?;
                        k.eq_ignore_ascii_case("content-length")
                            .then(|| v.trim().parse::<usize>().unwrap())
                    })
                    .unwrap_or(0);
                if rest.len() >= len {
                    break;
                }
            }
            if n == 0 {
                break;
            }
        }
        let resp = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            OK_BODY.len(),
            OK_BODY
        );
        s.write_all(resp.as_bytes()).unwrap();
        String::from_utf8_lossy(&buf).into_owned()
    });
    let client = ModelClient::new(&format!("http://127.0.0.1:{port}"), PATH, T).unwrap();
    with_request(|req, _| {
        client.chat(req).unwrap();
    });
    let head = server.join().unwrap().to_ascii_lowercase();
    assert!(head.starts_with(&format!("post {PATH} ")), "{head}");
    assert!(head.contains("content-type: application/json"), "{head}");
}

// R-838: status 500 gives Http { status: 500 }; exactly one request.
#[test]
fn status_500_is_http_error_after_one_request() {
    let mock = MockModel::start();
    mock.reply_next(500, "x");
    let client = ModelClient::new(&mock.url(), PATH, T).unwrap();
    with_request(|req, _| {
        assert_eq!(
            client.chat(req).unwrap_err(),
            ModelError::Http { status: 500 }
        );
    });
    assert_eq!(mock.requests().len(), 1);
}

// R-838: a 200 with a non-JSON body is Malformed; exactly one request.
#[test]
fn non_json_body_is_malformed_after_one_request() {
    let mock = MockModel::start();
    mock.reply_next(200, "not json");
    let client = ModelClient::new(&mock.url(), PATH, T).unwrap();
    with_request(|req, _| match client.chat(req) {
        Err(ModelError::Malformed(_)) => {}
        other => panic!("expected Malformed, got {other:?}"),
    });
    assert_eq!(mock.requests().len(), 1);
}

// R-838: a closed port is Transport.
#[test]
fn closed_port_is_transport_error() {
    let port = TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let client = ModelClient::new(&format!("http://127.0.0.1:{port}"), PATH, T).unwrap();
    with_request(|req, _| match client.chat(req) {
        Err(ModelError::Transport(_)) => {}
        other => panic!("expected Transport, got {other:?}"),
    });
}

// R-838, R-836: a 302 is not followed; it is Http { status: 302 } and the
// Location host gets no connection.
#[test]
fn redirect_is_http_error_and_not_followed() {
    let target = TcpListener::bind("127.0.0.1:0").unwrap();
    let target_port = target.local_addr().unwrap().port();
    target.set_nonblocking(true).unwrap();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let server = std::thread::spawn(move || {
        let (mut s, _) = listener.accept().unwrap();
        let mut buf = Vec::new();
        let mut chunk = [0u8; 4096];
        loop {
            let n = s.read(&mut chunk).unwrap();
            buf.extend_from_slice(&chunk[..n]);
            let text = String::from_utf8_lossy(&buf).into_owned();
            if let Some((head, rest)) = text.split_once("\r\n\r\n") {
                let len = head
                    .lines()
                    .find_map(|l| {
                        let (k, v) = l.split_once(':')?;
                        k.eq_ignore_ascii_case("content-length")
                            .then(|| v.trim().parse::<usize>().unwrap())
                    })
                    .unwrap_or(0);
                if rest.len() >= len {
                    break;
                }
            }
            if n == 0 {
                break;
            }
        }
        let resp = format!(
            "HTTP/1.1 302 Found\r\nLocation: http://127.0.0.1:{target_port}/elsewhere\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
        );
        s.write_all(resp.as_bytes()).unwrap();
    });
    let client = ModelClient::new(&format!("http://127.0.0.1:{port}"), PATH, T).unwrap();
    with_request(|req, _| {
        assert_eq!(
            client.chat(req).unwrap_err(),
            ModelError::Http { status: 302 }
        );
    });
    server.join().unwrap();
    match target.accept() {
        Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {}
        Err(e) => panic!("unexpected accept error: {e}"),
        Ok((_, from)) => panic!("redirect target got a connection from {from}"),
    }
}

// R-836 (CWE-918): proxy environment variables do not route the loopback
// request through a proxy; the fake proxy gets no connection.
#[test]
fn proxy_environment_is_ignored() {
    let proxy = TcpListener::bind("127.0.0.1:0").unwrap();
    proxy.set_nonblocking(true).unwrap();
    let proxy_url = format!("http://127.0.0.1:{}", proxy.local_addr().unwrap().port());
    let set_names = ["HTTP_PROXY", "http_proxy", "ALL_PROXY", "all_proxy"];
    let cleared_names = ["NO_PROXY", "no_proxy"];
    let mut saved = Vec::new();
    for name in set_names.iter().chain(cleared_names.iter()) {
        saved.push((*name, std::env::var_os(name)));
    }
    for name in set_names {
        std::env::set_var(name, &proxy_url);
    }
    for name in cleared_names {
        std::env::remove_var(name);
    }

    let mock = MockModel::start();
    mock.script(&[OK_BODY]);
    let client = ModelClient::new(&mock.url(), PATH, T).unwrap();
    let result = with_request(|req, _| client.chat(req));
    let accepted = proxy.accept();

    for (name, value) in saved {
        match value {
            Some(v) => std::env::set_var(name, v),
            None => std::env::remove_var(name),
        }
    }

    let reply = result.unwrap();
    assert_eq!(reply.raw, OK_BODY);
    match accepted {
        Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {}
        Err(e) => panic!("unexpected accept error: {e}"),
        Ok((_, from)) => panic!("fake proxy got a connection from {from}"),
    }
}

// Arch 6.7: a status other than 200 is Http even when the body read fails;
// the server promises 1000 bytes, sends a few, then closes.
#[test]
fn status_500_with_truncated_body_is_http_error() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let server = std::thread::spawn(move || {
        let (mut s, _) = listener.accept().unwrap();
        let mut buf = Vec::new();
        let mut chunk = [0u8; 4096];
        loop {
            let n = s.read(&mut chunk).unwrap();
            buf.extend_from_slice(&chunk[..n]);
            let text = String::from_utf8_lossy(&buf).into_owned();
            if let Some((head, rest)) = text.split_once("\r\n\r\n") {
                let len = head
                    .lines()
                    .find_map(|l| {
                        let (k, v) = l.split_once(':')?;
                        k.eq_ignore_ascii_case("content-length")
                            .then(|| v.trim().parse::<usize>().unwrap())
                    })
                    .unwrap_or(0);
                if rest.len() >= len {
                    break;
                }
            }
            if n == 0 {
                break;
            }
        }
        let resp = "HTTP/1.1 500 Internal Server Error\r\nContent-Type: application/json\r\nContent-Length: 1000\r\nConnection: close\r\n\r\nshort";
        s.write_all(resp.as_bytes()).unwrap();
    });
    let client = ModelClient::new(&format!("http://127.0.0.1:{port}"), PATH, T).unwrap();
    with_request(|req, _| {
        assert_eq!(
            client.chat(req).unwrap_err(),
            ModelError::Http { status: 500 }
        );
    });
    server.join().unwrap();
}
