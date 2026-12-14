//! R-779 (D-130; cards `get_data`, `loopback_client`, `reply_next`): `AlpacaTransport` sends the
//! request through `HttpClient::get_data` and returns the status and body of the reply.
//! Local mock server and fake keys only; the test reads no environment variable.

use std::collections::BTreeMap;

use pt_alpaca::http::loopback_client;
use pt_config::sources::{ForEach, Format, RecordKind, SourceCfg, Transport};
use pt_mock_alpaca::server::MockAlpaca;
use pt_sources::transport::{AlpacaTransport, Fetched, Transport as _};

const NEWS_PATH: &str = "/v1beta1/synthetic-news";
const NEWS_BODY: &str = "{\"news\":[{\"id\":1,\"headline\":\"synthetic\"}]}";

fn news_source(request_path: &str) -> SourceCfg {
    SourceCfg {
        name: "news".to_string(),
        transport: Transport::Alpaca,
        host: String::new(),
        request: request_path.to_string(),
        for_each: ForEach::Once,
        of: String::new(),
        series: vec![],
        format: Format::JsonRows,
        record_kind: RecordKind::Observation,
        rows: String::new(),
        fields: BTreeMap::new(),
        min_interval_minutes: 60,
        max_requests_per_minute: 60,
        auth_header: String::new(),
        secret: String::new(),
        lookback_days: 7,
    }
}

// R-779: status 200 and the body come back, and the mock records one GET of that path.
// The reply is scripted by `reply_next`, which the mock serves before its auth check, so this
// test does not prove the key headers; `get_sends_both_alpaca_key_headers` does.
#[test]
fn get_returns_status_200_and_the_body_and_the_mock_records_one_request() {
    let mock = MockAlpaca::start();
    mock.reply_next("GET", NEWS_PATH, 200, NEWS_BODY);
    let client = loopback_client(&mock.url()).expect("loopback client");
    let transport = AlpacaTransport::new(&client);
    let got = transport
        .get(&news_source(NEWS_PATH), NEWS_PATH)
        .expect("fetched");
    assert_eq!(
        got,
        Fetched {
            status: 200,
            body: NEWS_BODY.as_bytes().to_vec()
        }
    );
    let seen = mock.requests();
    assert_eq!(seen.len(), 1);
    assert_eq!(seen[0].method, "GET");
    assert_eq!(seen[0].path, NEWS_PATH);
    assert_eq!(seen[0].query, "");
}

// R-779: the query of the request text reaches the mock unchanged.
#[test]
fn get_sends_the_query_of_the_request_text() {
    let mock = MockAlpaca::start();
    mock.reply_next("GET", NEWS_PATH, 200, "{}");
    let client = loopback_client(&mock.url()).expect("loopback client");
    let request = format!("{NEWS_PATH}?symbols=AAA&limit=2");
    AlpacaTransport::new(&client)
        .get(&news_source(&request), &request)
        .expect("fetched");
    let seen = mock.requests();
    assert_eq!(seen.len(), 1);
    assert_eq!(seen[0].path, NEWS_PATH);
    assert_eq!(seen[0].query, "symbols=AAA&limit=2");
}

// R-779: a rejected request returns its status in `Fetched`, not an error.
#[test]
fn rejected_request_returns_its_status_in_fetched() {
    let mock = MockAlpaca::start();
    mock.reply_next("GET", NEWS_PATH, 422, "{\"message\":\"bad\"}");
    let client = loopback_client(&mock.url()).expect("loopback client");
    let got = AlpacaTransport::new(&client)
        .get(&news_source(NEWS_PATH), NEWS_PATH)
        .expect("fetched");
    assert_eq!(got.status, 422);
    assert_eq!(mock.requests().len(), 1);
}

/// The value of header `name` on `request`, or None when it is absent.
fn header_value(request: &tiny_http::Request, name: &'static str) -> Option<String> {
    request
        .headers()
        .iter()
        .find(|h| h.field.equiv(name))
        .map(|h| h.value.as_str().to_string())
}

// R-779: the request carries both Alpaca key headers with the fake keys of `loopback_client`.
// A local server records the headers, since `MockAlpaca` serves `reply_next` before its auth check.
#[test]
fn get_sends_both_alpaca_key_headers() {
    let server = tiny_http::Server::http("127.0.0.1:0").expect("bind loopback");
    let port = server
        .server_addr()
        .to_ip()
        .expect("server listens on an IP address")
        .port();
    let worker = std::thread::spawn(move || {
        let request = server.recv().expect("one request");
        let key_id = header_value(&request, "APCA-API-KEY-ID");
        let secret = header_value(&request, "APCA-API-SECRET-KEY");
        request
            .respond(tiny_http::Response::from_string("{}"))
            .expect("respond");
        (key_id, secret)
    });
    let client = loopback_client(&format!("http://127.0.0.1:{port}")).expect("loopback client");
    let got = AlpacaTransport::new(&client)
        .get(&news_source(NEWS_PATH), NEWS_PATH)
        .expect("fetched");
    assert_eq!(got.status, 200);
    let (key_id, secret) = worker.join().expect("server thread");
    assert_eq!(key_id.as_deref(), Some("loopback-key"));
    assert_eq!(secret.as_deref(), Some("loopback-secret"));
}
