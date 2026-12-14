//! R-726: `derive` stores one sanitised document per filing body.
//! Digest items: S165-R34, S165-C013 (markup stripping), strip_markup (text), payload and
//! put_document (store).

use chrono::{DateTime, TimeZone, Utc};
use pt_config::config::{parse, Config};
use pt_data::derive::derive;
use pt_store::db::Store;
use pt_store::pit::{DocumentQuery, DocumentRow, NewPayload, NewRecord, RecordKind};

const MARKUP: &str = "<p>Risk &amp; return</p><table><tr><td>123 456</td><td>78</td></tr></table>\
<table><tr><td>Segment note only</td></tr></table><script>x()</script><style>p{}</style>";
const MARKUP_TEXT: &str = "Risk & return Segment note only";
const MARKUP_TEXT_SHA256: &str = "07d1f5b32119a1b02e6bb192989ecd5bd0c4fe0800b526540455b0759fe4a881";

fn config(tools_section: &str) -> Config {
    parse(&format!(
        "[[universe]]\nsymbol = \"SPY\"\nasset_class = \"equity\"\nshortable = true\n\n{tools_section}"
    ))
    .expect("config parses")
}

fn instant(text: &str) -> DateTime<Utc> {
    text.parse().expect("instant")
}

/// A store holding one `document` record of source `docs` whose payload is `body`.
fn store_with_body(body: &str) -> Store {
    let store = Store::open_in_memory().expect("store");
    let sha256 = "b".repeat(64);
    let received_at = instant("2024-03-01T10:00:00Z");
    store
        .put_payload(&NewPayload {
            sha256: &sha256,
            source: "docs",
            request_key: "k1",
            received_at,
            body: body.as_bytes(),
        })
        .expect("payload");
    store
        .put_records(&[NewRecord {
            source: "docs".to_string(),
            kind: RecordKind::Document,
            external_id: "f1".to_string(),
            entity: "AAPL".to_string(),
            published_at: None,
            received_at,
            payload_sha256: sha256,
            fields: Default::default(),
        }])
        .expect("records");
    store
}

fn documents(store: &Store) -> Vec<DocumentRow> {
    let query = DocumentQuery {
        cut: Utc.with_ymd_and_hms(2030, 1, 1, 0, 0, 0).unwrap(),
        known_by: None,
    };
    store.documents_before(&query).expect("documents")
}

#[test]
fn filing_body_gets_one_sanitised_document_and_a_second_derive_adds_none() {
    let store = store_with_body(MARKUP);
    let now = instant("2024-03-02T00:00:00Z");

    let first = derive(&store, &config(""), now).expect("derive");
    assert_eq!(
        (
            first.documents,
            first.duplicates,
            first.features,
            first.skipped
        ),
        (1, 0, 0, 0)
    );
    let stored = documents(&store);
    assert_eq!(stored.len(), 1);
    assert_eq!(stored[0].text, MARKUP_TEXT);
    assert_eq!(stored[0].text_sha256, MARKUP_TEXT_SHA256);
    assert_eq!(stored[0].sanitizer_version, 1);
    assert!(!stored[0].truncated);
    assert_eq!(stored[0].available_at, instant("2024-03-01T10:00:00Z"));
    assert_eq!(stored[0].computed_at, now);

    let second = derive(&store, &config(""), instant("2024-03-03T00:00:00Z")).expect("derive");
    assert_eq!(second.documents, 0);
    assert_eq!(documents(&store).len(), 1);
}

#[test]
fn body_over_doc_max_chars_is_stored_cut_and_truncated() {
    // tools.doc_max_chars is 1000 (the minimum), so 1001 characters are cut to 1000.
    let store = store_with_body(&format!("<p>{}</p>", "y".repeat(1001)));
    let tools = "[tools]\ndoc_max_chars = 1000\n";

    let report = derive(&store, &config(tools), instant("2024-03-02T00:00:00Z")).expect("derive");

    assert_eq!(report.documents, 1);
    let stored = documents(&store);
    assert_eq!(stored.len(), 1);
    assert_eq!(stored[0].text, "y".repeat(1000));
    assert!(stored[0].truncated);
}
