//! R-888: `pt_core::loopback::is_loopback` accepts exactly an `http` or `https`
//! URL whose host is `127.0.0.1` or `localhost` (D-177, D-159).

use pt_core::loopback::is_loopback;

#[test]
fn is_loopback_accepts_every_listed_loopback_url() {
    // R-888, true row
    for url in [
        "http://127.0.0.1:8080",
        "http://localhost",
        "https://localhost:1/x",
        "http://127.0.0.1",
        "http://localhost?x",
        "http://localhost#x",
        "http://localhost:99999",
    ] {
        assert!(is_loopback(url), "expected loopback: {url:?}");
    }
}

#[test]
fn is_loopback_refuses_every_listed_non_loopback_or_malformed_url() {
    // R-888, false row
    for url in [
        "https://example.com",
        "http://127.0.0.1@evil.example",
        "http://user@localhost",
        "http://127.0.0.1:",
        "http://localhost:8a",
        "http://localhost:80:90",
        "ftp://localhost",
        "localhost",
        "HTTP://localhost",
        "http://LOCALHOST",
        "http://localhost.example",
        "http://127.0.0.2",
        "http://[::1]",
        "",
    ] {
        assert!(!is_loopback(url), "expected refusal: {url:?}");
    }
}
