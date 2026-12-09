//! R-889, GR-53, D-177: `pt_alpaca::endpoints::is_loopback` is the `pt-core`
//! function, re-exported, with no second definition.

use pt_alpaca::endpoints::Endpoints;
use pt_alpaca::error::AlpacaError;

/// Every URL of R-888, true and false.
const R888_URLS: &[&str] = &[
    "http://127.0.0.1:8080",
    "http://localhost",
    "https://localhost:1/x",
    "http://127.0.0.1",
    "http://localhost?x",
    "http://localhost#x",
    "http://localhost:99999",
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
];

fn endpoints_source() -> String {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/src/endpoints.rs");
    std::fs::read_to_string(path).expect("crates/alpaca/src/endpoints.rs is readable")
}

#[test]
fn endpoints_source_re_exports_the_core_function() {
    // R-889, GR-53
    let text = endpoints_source();
    assert!(text.contains("pub use pt_core::loopback::is_loopback;"));
}

#[test]
fn endpoints_source_holds_no_definition_of_is_loopback() {
    // R-889, GR-53
    let text = endpoints_source();
    assert!(!text.contains("fn is_loopback"));
}

#[test]
fn alpaca_is_loopback_equals_core_for_every_r888_url() {
    // R-889, R-888
    for url in R888_URLS {
        assert_eq!(
            pt_alpaca::endpoints::is_loopback(url),
            pt_core::loopback::is_loopback(url),
            "url {url:?}"
        );
    }
}

#[test]
fn with_overrides_refuses_a_non_loopback_host() {
    // R-889
    let err = Endpoints::with_overrides(Some("https://example.com"), None).unwrap_err();
    assert!(matches!(
        err,
        AlpacaError::EndpointNotAllowed(ref u) if u == "https://example.com"
    ));
}

#[test]
fn with_overrides_accepts_a_loopback_host() {
    // R-889
    assert!(Endpoints::with_overrides(Some("http://127.0.0.1:9"), None).is_ok());
}
