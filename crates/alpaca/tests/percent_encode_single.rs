//! R-572 (D-59, AF-22): the crate holds exactly one `fn percent_encode`,
//! in `orders_read.rs`, and its callers send values through it.

mod common;

use std::fs;
use std::path::Path;
use std::sync::Arc;

use chrono::NaiveDate;
use pt_alpaca::auth::Credentials;
use pt_alpaca::data::daily_bars;
use pt_alpaca::endpoints::Endpoints;
use pt_alpaca::http::HttpClient;
use pt_alpaca::limiter::{MonoClock, RateLimiter, Sleeper};
use pt_alpaca::orders_read::order_by_client_id;

use common::{Fake, Listener};

#[test]
fn percent_encode_is_defined_only_in_orders_read() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut found: Vec<String> = Vec::new();
    for entry in fs::read_dir(&src).expect("read src dir") {
        let path = entry.expect("dir entry").path();
        if path.extension().and_then(|e| e.to_str()) != Some("rs") {
            continue;
        }
        let text = fs::read_to_string(&path).expect("read source file");
        if text.contains("fn percent_encode") {
            found.push(path.file_name().unwrap().to_string_lossy().into_owned());
        }
    }
    found.sort();
    assert_eq!(found, vec!["orders_read.rs".to_string()]);
}

/// Both hosts point at one loopback listener.
fn client(url: &str) -> HttpClient {
    let fake = Fake::new();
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

/// One bar on 2024-01-02; `token` is a JSON string literal or `null`.
fn page(token_json: &str) -> String {
    format!(
        r#"{{"bars":{{"SPY":[{{"t":"2024-01-02T05:00:00Z","o":1.5,"h":2.5,"l":1.25,"c":2.0,"v":10}}]}},"next_page_token":{token_json}}}"#
    )
}

/// Serve a first page whose next token is `token_json`, then a last page, and return
/// the `page_token=` parameter of the second request.
fn second_page_token_param(token_json: &str) -> String {
    let l = Listener::serve(vec![(200, page(token_json)), (200, page("null"))]);
    let http = client(&l.url);
    let symbols = vec!["SPY".to_string()];
    let start = NaiveDate::from_ymd_opt(2024, 1, 2).unwrap();
    let end = NaiveDate::from_ymd_opt(2024, 1, 31).unwrap();
    let result = daily_bars(&http, &symbols, start, end, "all", "sip");
    // Check the result before finish(): a client that stops early must fail, not hang.
    assert_eq!(result.expect("two pages are followed").len(), 2);
    let seen = l.finish();
    assert_eq!(seen.len(), 2);
    let params: Vec<&str> = seen[1]
        .query()
        .split('&')
        .filter(|p| p.starts_with("page_token="))
        .collect();
    assert_eq!(params.len(), 1, "{}", seen[1].url);
    params[0].to_string()
}

// R-572: a page token `a b/c` is sent as `a%20b%2Fc`.
#[test]
fn page_token_with_space_and_slash_is_percent_encoded() {
    assert_eq!(
        second_page_token_param(r#""a b/c""#),
        "page_token=a%20b%2Fc"
    );
}

// R-572 edge: non-ASCII bytes are percent-encoded per byte (`é` is C3 A9 in UTF-8).
#[test]
fn page_token_with_non_ascii_is_encoded_per_byte() {
    assert_eq!(second_page_token_param(r#""xé""#), "page_token=x%C3%A9");
}

// R-572 edge: an empty string encodes to empty. `daily_bars` treats an empty
// next_page_token as the last page (R-090), so the empty case is reached through the
// other caller of the encoder, the client-order-id lookup.
#[test]
fn empty_client_order_id_encodes_to_empty() {
    let l = Listener::serve(vec![(404, r#"{"message":"not found"}"#.to_string())]);
    let http = client(&l.url);
    let result = order_by_client_id(&http, "");
    assert_eq!(result, Ok(None));
    let seen = l.finish();
    assert_eq!(seen.len(), 1);
    assert_eq!(seen[0].query(), "client_order_id=");
}
