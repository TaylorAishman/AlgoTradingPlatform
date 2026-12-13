//! R-772 (D-130, D-132, S1-X13): `extract` reads `json_rows` bodies through the configured pointers.

use std::collections::BTreeMap;

use chrono::{DateTime, TimeZone, Utc};
use pt_config::sources::{ForEach, Format, RecordKind, SourceCfg, Transport};
use pt_sources::error::SourcesError;
use pt_sources::extract::extract;
use pt_store::pit::{NewRecord, RecordKind as StoreKind};

const BODY: &[u8] = include_bytes!("fixtures/sources/observations.json");
const HASH: &str = "feedface";

fn spec(rows: &str, pointers: &[(&str, &str)]) -> SourceCfg {
    SourceCfg {
        name: "fred".into(),
        transport: Transport::Http,
        host: "data.example.invalid".into(),
        request: "/series".into(),
        for_each: ForEach::Once,
        of: String::new(),
        series: Vec::new(),
        format: Format::JsonRows,
        record_kind: RecordKind::Observation,
        rows: rows.into(),
        fields: pointers
            .iter()
            .map(|(k, v)| ((*k).to_string(), (*v).to_string()))
            .collect(),
        min_interval_minutes: 60,
        max_requests_per_minute: 60,
        auth_header: String::new(),
        secret: String::new(),
        lookback_days: 7,
    }
}

fn observation_spec() -> SourceCfg {
    spec(
        "/observations",
        &[
            ("external_id", "/id"),
            ("published_at", "/realtime"),
            ("date", "/date"),
            ("value", "/value"),
        ],
    )
}

fn received() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2024, 3, 5, 12, 0, 0).unwrap()
}

fn published() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2024, 3, 2, 4, 59, 59).unwrap()
}

fn fields(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
    pairs
        .iter()
        .map(|(k, v)| ((*k).to_string(), (*v).to_string()))
        .collect()
}

fn record(id: &str, published_at: DateTime<Utc>, pairs: &[(&str, &str)]) -> NewRecord {
    NewRecord {
        source: "fred".into(),
        kind: StoreKind::Observation,
        external_id: id.into(),
        entity: "GDP".into(),
        published_at: Some(published_at),
        received_at: received(),
        payload_sha256: HASH.into(),
        fields: fields(pairs),
    }
}

#[test]
fn json_rows_body_gives_two_records_through_the_pointers() {
    let out = extract(&observation_spec(), "GDP", BODY, HASH, received()).unwrap();
    assert_eq!(
        out.rows,
        vec![
            record(
                "a1",
                published(),
                &[("date", "2024-02-01"), ("value", "3.1")]
            ),
            record("a2", published(), &[("date", "2024-03-01"), ("value", "7")]),
        ]
    );
    assert!(out.rejected.is_empty());
}

#[test]
fn empty_rows_pointer_reads_a_top_level_array() {
    let spec = spec(
        "",
        &[
            ("external_id", "/id"),
            ("published_at", "/realtime"),
            ("value", "/value"),
        ],
    );
    let body = br#"[{"id":"t1","realtime":"2024-03-01T10:00:00-05:00","value":"1"}]"#;
    let out = extract(&spec, "GDP", body, HASH, received()).unwrap();
    let at = Utc.with_ymd_and_hms(2024, 3, 1, 15, 0, 0).unwrap();
    assert_eq!(out.rows, vec![record("t1", at, &[("value", "1")])]);
    assert!(out.rejected.is_empty());
}

#[test]
fn empty_rows_array_gives_no_rows_and_no_rejections() {
    let body = br#"{"synthetic":true,"observations":[]}"#;
    let out = extract(&observation_spec(), "GDP", body, HASH, received()).unwrap();
    assert!(out.rows.is_empty());
    assert!(out.rejected.is_empty());
}

#[test]
fn body_that_is_not_json_is_a_shape_error() {
    let err = extract(&observation_spec(), "GDP", b"not json", HASH, received()).unwrap_err();
    assert!(matches!(err, SourcesError::Shape(_)), "{err:?}");
}

#[test]
fn rows_pointer_that_finds_nothing_is_a_shape_error() {
    let spec = spec("/missing", &[("external_id", "/id")]);
    let err = extract(&spec, "GDP", BODY, HASH, received()).unwrap_err();
    assert!(matches!(err, SourcesError::Shape(_)), "{err:?}");
}

#[test]
fn rows_pointer_that_finds_a_non_array_is_a_shape_error() {
    let spec = spec("/synthetic", &[("external_id", "/id")]);
    let err = extract(&spec, "GDP", BODY, HASH, received()).unwrap_err();
    assert!(matches!(err, SourcesError::Shape(_)), "{err:?}");
}

#[test]
fn string_values_with_escapes_are_kept_verbatim() {
    let body = br#"{"observations":[{"id":"e1","realtime":"2024-03-01","date":"2024-02-01","value":"a\"b\n\\c"}]}"#;
    let out = extract(&observation_spec(), "GDP", body, HASH, received()).unwrap();
    assert_eq!(out.rows.len(), 1);
    assert_eq!(
        out.rows[0].fields.get("value").map(String::as_str),
        Some("a\"b\n\\c")
    );
}

#[test]
fn two_rows_with_one_id_and_equal_fields_are_both_returned() {
    let body = br#"{"observations":[{"id":"d1","realtime":"2024-03-01","date":"2024-02-01","value":"1"},{"id":"d1","realtime":"2024-03-01","date":"2024-02-01","value":"1"}]}"#;
    let out = extract(&observation_spec(), "GDP", body, HASH, received()).unwrap();
    assert_eq!(out.rows.len(), 2);
    assert_eq!(out.rows[0], out.rows[1]);
}

#[test]
fn row_with_an_unreadable_published_at_is_rejected_and_the_others_kept() {
    // R-775: the second row's `realtime` is "soon".
    let body = br#"{"observations":[{"id":"a1","realtime":"2024-03-01","date":"2024-02-01","value":"3.1"},{"id":"a2","realtime":"soon","date":"2024-03-01","value":7}]}"#;
    let out = extract(&observation_spec(), "GDP", body, HASH, received()).unwrap();
    assert_eq!(
        out.rows,
        vec![record(
            "a1",
            published(),
            &[("date", "2024-02-01"), ("value", "3.1")]
        )]
    );
    assert_eq!(out.rejected.len(), 1);
    assert_eq!(out.rejected[0].index, 1);
    assert_eq!(out.rejected[0].reason, "published_at");
}
