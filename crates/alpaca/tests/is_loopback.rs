//! R-690: `pt_alpaca::endpoints::is_loopback` is public with unchanged results.

use pt_alpaca::endpoints::is_loopback;

#[test]
fn is_loopback_accepts_loopback_hosts() {
    // R-690
    assert!(is_loopback("http://127.0.0.1:8080"));
    assert!(is_loopback("http://localhost"));
    assert!(is_loopback("https://localhost:1/x"));
}

#[test]
fn is_loopback_refuses_other_hosts_and_malformed_urls() {
    // R-690 and its edge-case row
    assert!(!is_loopback("https://example.com"));
    assert!(!is_loopback("http://127.0.0.1@evil.example"));
    assert!(!is_loopback("http://127.0.0.1:"));
    assert!(!is_loopback("ftp://localhost"));
    assert!(!is_loopback(""));
}
