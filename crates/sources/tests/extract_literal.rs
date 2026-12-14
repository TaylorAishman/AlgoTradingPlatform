//! R-991 (D-307): a `sources[].fields` value that starts with `=` is stored as the text after the
//! first `=` in every kept row, for `json_rows`, `json_columns` and `csv`.

use std::collections::BTreeMap;

use chrono::{DateTime, TimeZone, Utc};
use pt_config::config::parse;
use pt_config::sources::{ForEach, Format, RecordKind, SourceCfg, Transport as TransportKind};
use pt_core::clock::FixedClock;
use pt_sources::error::SourcesError;
use pt_sources::extract::{extract, Extracted, Rejected};
use pt_sources::tick::{tick, Transports};
use pt_sources::transport::{Fetched, Transport};
use pt_store::db::Store;
use pt_store::pit::{RecordKind as StoreKind, RecordQuery};

const BODY_J: &str = r#"{"synthetic":true,"rows":[{"id":"k1","at":"2024-03-01T15:00:00Z","v":100},{"id":"k2","at":"2024-03-01T15:00:00Z","v":110}]}"#;
const BODY_C: &str =
    r#"{"synthetic":true,"cols":{"id":["k1","k2"],"at":["2024-03-01","2024-03-02"]}}"#;
const BODY_V: &str = "# synthetic\nid,at,v\nk1,2024-03-01,60\n";

fn spec(format: Format, rows: &str, pairs: &[(&str, &str)]) -> SourceCfg {
    SourceCfg {
        name: "xbrl".into(),
        transport: TransportKind::Http,
        host: "data.example.invalid".into(),
        request: "/x".into(),
        for_each: ForEach::Once,
        of: String::new(),
        series: Vec::new(),
        format,
        record_kind: RecordKind::Fundamental,
        rows: rows.into(),
        fields: pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect::<BTreeMap<_, _>>(),
        min_interval_minutes: 60,
        max_requests_per_minute: 60,
        auth_header: String::new(),
        secret: String::new(),
        lookback_days: 7,
    }
}

fn spec_j(extra: &[(&str, &str)]) -> SourceCfg {
    let mut pairs = vec![
        ("external_id", "/id"),
        ("published_at", "/at"),
        ("value", "/v"),
    ];
    pairs.extend_from_slice(extra);
    spec(Format::JsonRows, "/rows", &pairs)
}

fn spec_c() -> SourceCfg {
    spec(
        Format::JsonColumns,
        "/cols",
        &[
            ("external_id", "/id"),
            ("published_at", "/at"),
            ("concept", "=assets"),
        ],
    )
}

fn spec_v(concept: &str) -> SourceCfg {
    spec(
        Format::Csv,
        "",
        &[
            ("external_id", "id"),
            ("published_at", "at"),
            ("value", "v"),
            ("concept", concept),
        ],
    )
}

fn at() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2024, 3, 5, 12, 0, 0).unwrap()
}

fn call(spec: &SourceCfg, body: &str) -> Result<Extracted, SourcesError> {
    extract(spec, "AAPL", body.as_bytes(), "feedface", at())
}

fn field<'a>(out: &'a Extracted, index: usize, name: &str) -> Option<&'a str> {
    out.rows[index].fields.get(name).map(String::as_str)
}

fn ids(out: &Extracted) -> Vec<&str> {
    out.rows.iter().map(|r| r.external_id.as_str()).collect()
}

#[test]
fn json_rows_literal_is_stored_on_every_row_beside_the_pointer_fields() {
    // R-991 case (1)
    let out = call(&spec_j(&[("concept", "=revenue")]), BODY_J).unwrap();
    assert_eq!(ids(&out), ["k1", "k2"]);
    assert!(out.rejected.is_empty());
    assert_eq!(field(&out, 0, "concept"), Some("revenue"));
    assert_eq!(field(&out, 1, "concept"), Some("revenue"));
    assert_eq!(field(&out, 0, "value"), Some("100"));
    assert_eq!(field(&out, 1, "value"), Some("110"));
}

#[test]
fn literal_keeps_text_after_the_first_equals_exactly() {
    // R-991 case (2) and edge row: `==` stores `=`, spaces kept, `=/id` is the text `/id`
    let cases = [("==", "="), ("=", ""), ("= a b ", " a b "), ("=/id", "/id")];
    let got: Vec<Option<String>> = cases
        .iter()
        .map(|(mapped, _)| {
            let out = call(&spec_j(&[("concept", mapped)]), BODY_J).unwrap();
            assert_eq!(out.rows.len(), 2);
            field(&out, 0, "concept").map(str::to_string)
        })
        .collect();
    let want: Vec<Option<String>> = cases
        .iter()
        .map(|(_, text)| Some(text.to_string()))
        .collect();
    assert_eq!(got, want);
}

#[test]
fn rejected_row_stays_rejected_and_the_other_row_carries_the_literal() {
    // R-991 case (3)
    let body = BODY_J.replace(
        r#""at":"2024-03-01T15:00:00Z","v":110"#,
        r#""at":"nope","v":110"#,
    );
    assert_ne!(body, BODY_J);
    let out = call(&spec_j(&[("concept", "=revenue")]), &body).unwrap();
    assert_eq!(ids(&out), ["k1"]);
    assert_eq!(field(&out, 0, "concept"), Some("revenue"));
    assert_eq!(
        out.rejected,
        vec![Rejected {
            index: 1,
            reason: "published_at".into()
        }]
    );
}

#[test]
fn json_columns_literal_is_stored_on_every_row() {
    // R-991 case (4)
    let out = call(&spec_c(), BODY_C).unwrap();
    assert_eq!(ids(&out), ["k1", "k2"]);
    assert_eq!(field(&out, 0, "concept"), Some("assets"));
    assert_eq!(field(&out, 1, "concept"), Some("assets"));
}

#[test]
fn csv_literal_is_stored_and_a_column_named_like_it_is_not_read() {
    // R-991 case (5) and edge row "a CSV column `=x` is not read"
    let out = call(&spec_v("=cost_of_revenue"), BODY_V).unwrap();
    assert_eq!(ids(&out), ["k1"]);
    assert_eq!(field(&out, 0, "concept"), Some("cost_of_revenue"));
    assert_eq!(field(&out, 0, "value"), Some("60"));
    let body = "# synthetic\nid,at,v,=x\nk1,2024-03-01,60,cell\n";
    let out = call(&spec_v("=x"), body).unwrap();
    assert_eq!(field(&out, 0, "concept"), Some("x"));
}

#[test]
fn literal_external_id_is_a_shape_error_in_every_format() {
    // R-991 case (6)
    let mut j = spec_j(&[]);
    j.fields.insert("external_id".into(), "=k".into());
    let mut c = spec_c();
    c.fields.insert("external_id".into(), "=k".into());
    let mut v = spec_v("=x");
    v.fields.insert("external_id".into(), "=k".into());
    assert!(matches!(call(&j, BODY_J), Err(SourcesError::Shape(_))));
    assert!(matches!(call(&c, BODY_C), Err(SourcesError::Shape(_))));
    assert!(matches!(call(&v, BODY_V), Err(SourcesError::Shape(_))));
}

#[test]
fn literal_published_at_is_a_shape_error() {
    // R-991 case (6)
    let mut j = spec_j(&[]);
    j.fields.insert("published_at".into(), "=2024-03-01".into());
    assert!(matches!(call(&j, BODY_J), Err(SourcesError::Shape(_))));
}

#[test]
fn literal_entity_stays_in_fields_and_the_argument_stays_the_record_entity() {
    // R-991 case (7)
    let out = call(&spec_j(&[("entity", "=MSFT")]), BODY_J).unwrap();
    assert_eq!(out.rows.len(), 2);
    assert_eq!(out.rows[0].entity, "AAPL");
    assert_eq!(out.rows[1].entity, "AAPL");
    assert_eq!(field(&out, 0, "entity"), Some("MSFT"));
    assert_eq!(field(&out, 1, "entity"), Some("MSFT"));
}

#[test]
fn literal_results_are_equal_across_two_calls() {
    // R-991 edge row: pure
    let s = spec_j(&[("concept", "=revenue")]);
    assert_eq!(call(&s, BODY_J).unwrap(), call(&s, BODY_J).unwrap());
}

struct Canned;

impl Transport for Canned {
    fn get(&self, _source: &SourceCfg, _request: &str) -> Result<Fetched, SourcesError> {
        Ok(Fetched {
            status: 200,
            body: BODY_J.as_bytes().to_vec(),
        })
    }
}

#[test]
fn tick_stores_the_literal_entity_and_the_literal_concept() {
    // R-991 case (8)
    let text = "[ingest]\nuser_agent = \"pt-test/1.0\"\n\n[[universe]]\nsymbol = \"SPY\"\nasset_class = \"equity\"\nshortable = true\n\n[[sources]]\nname = \"one\"\ntransport = \"http\"\nhost = \"https://data.example.invalid\"\nrequest = \"/x\"\nformat = \"json_rows\"\nrecord_kind = \"fundamental\"\nrows = \"/rows\"\nfields = { external_id = \"/id\", published_at = \"/at\", value = \"/v\", entity = \"=MSFT\", concept = \"=revenue\" }\n";
    let cfg = parse(text).expect("the fixture config parses");
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("pit.db")).unwrap();
    let http = Canned;
    let transports = Transports {
        http: Some(&http),
        alpaca: None,
        file: None,
    };
    let clock = FixedClock(Utc.with_ymd_and_hms(2024, 3, 5, 10, 0, 0).unwrap());
    let reports = tick(&store, &cfg, &transports, &clock).unwrap();
    assert_eq!(reports.len(), 1);
    let r = &reports[0];
    assert_eq!((r.records_new, r.rejected, r.errors), (2, 0, 0));
    let q = RecordQuery {
        kind: StoreKind::Fundamental,
        entity: None,
        cut: Utc.with_ymd_and_hms(2024, 3, 6, 0, 0, 0).unwrap(),
        available_from: None,
        limit: 10,
    };
    let got = store.records_before(&q).unwrap();
    assert_eq!(got.len(), 2);
    assert_eq!(got[0].entity, "MSFT");
    assert_eq!(got[1].entity, "MSFT");
    assert!(got[0].fields_json.contains(r#""concept":"revenue""#));
    assert!(got[1].fields_json.contains(r#""concept":"revenue""#));
}
