//! R-946 (D-240, D-241, S1-X13): the value rule of `extract`.

use std::collections::BTreeMap;

use chrono::{DateTime, TimeZone, Utc};
use pt_config::sources::{ForEach, Format, RecordKind, SourceCfg, Transport};
use pt_sources::error::SourcesError;
use pt_sources::extract::{extract, Extracted, Rejected};
use pt_store::pit::RecordKind as StoreKind;

const HASH: &str = "cafe01";
const BASE: &str = r#"{"id":"k1","at":"2024-03-01T15:00:00Z"}"#;

fn spec(kind: RecordKind, extra: &[(&str, &str)]) -> SourceCfg {
    let base = [
        ("external_id", "/id"),
        ("published_at", "/at"),
        ("symbols", "/symbols"),
        ("value", "/v"),
    ];
    SourceCfg {
        name: "news".into(),
        transport: Transport::Http,
        host: "data.example.invalid".into(),
        request: "/news".into(),
        for_each: ForEach::Once,
        of: String::new(),
        series: Vec::new(),
        format: Format::JsonRows,
        record_kind: kind,
        rows: "/rows".into(),
        fields: map(&[&base[..], extra].concat()),
        min_interval_minutes: 60,
        max_requests_per_minute: 60,
        auth_header: String::new(),
        secret: String::new(),
        lookback_days: 7,
    }
}

fn received() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2024, 3, 5, 12, 0, 0).unwrap()
}

fn run_with(spec: &SourceCfg, rows: &str) -> Extracted {
    let body = format!(r#"{{"synthetic":true,"rows":[{rows}]}}"#);
    extract(spec, "AAPL", body.as_bytes(), HASH, received()).unwrap()
}

fn run(rows: &str) -> Extracted {
    run_with(&spec(RecordKind::Headline, &[]), rows)
}

/// The base row with `extra` members appended, e.g. `,"v":3.1`.
fn base_with(extra: &str) -> String {
    format!("{},{}}}", &BASE[..BASE.len() - 1], &extra[1..])
}

fn fields_of(out: &Extracted) -> BTreeMap<String, String> {
    assert_eq!(out.rows.len(), 1, "one row expected, got {out:?}");
    assert!(out.rejected.is_empty(), "no reject expected, got {out:?}");
    out.rows[0].fields.clone()
}

fn map(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
    pairs
        .iter()
        .map(|(k, v)| ((*k).to_string(), (*v).to_string()))
        .collect()
}

fn rejects(pairs: &[(usize, &str)]) -> Vec<Rejected> {
    let make = |(index, reason): &(usize, &str)| Rejected {
        index: *index,
        reason: reason.to_string(),
    };
    pairs.iter().map(make).collect()
}

/// Every row in `rows`, alone in a body, gives no record and exactly `expected`.
fn assert_rejected(rows: &[&str], expected: &[(usize, &str)]) {
    rows.iter().for_each(|row| {
        let out = run(row);
        assert!(out.rows.is_empty(), "row {row}");
        assert_eq!(out.rejected, rejects(expected), "row {row}");
    });
}

/// Each `(json, text)`: a row with `"<key>":<json>` stores `text` under the mapped `field`.
fn assert_stored(key: &str, cases: &[(&str, &str)], field: &str) {
    cases.iter().for_each(|(json, text)| {
        let out = run(&base_with(&format!(r#","{key}":{json}"#)));
        assert_eq!(fields_of(&out), map(&[(field, *text)]), "{key} {json}");
    });
}

#[test]
fn scalars_are_stored_as_their_text() {
    // R-946 (1)
    let cases = [
        (r#""3.1""#, "3.1"),
        ("3.1", "3.1"),
        ("7", "7"),
        ("7.0", "7.0"),
        ("1e2", "100.0"),
        ("true", "true"),
        ("false", "false"),
        (r#"" a b ""#, " a b "),
        (r#""""#, ""),
    ];
    assert_stored("v", &cases, "value");
}

#[test]
fn missing_and_null_fields_are_omitted() {
    // R-946 (2)
    assert_eq!(fields_of(&run(BASE)), map(&[]));
    assert_eq!(fields_of(&run(&base_with(r#","v":null"#))), map(&[]));
}

#[test]
fn arrays_of_scalars_are_joined_with_commas() {
    // R-946 (3)
    let cases = [
        (r#"["AAPL","MSFT"]"#, "AAPL,MSFT"),
        (r#"["AAPL"]"#, "AAPL"),
        ("[]", ""),
        (r#"["A",7,true]"#, "A,7,true"),
        (r#"["A,B","C"]"#, "A,B,C"),
    ];
    assert_stored("symbols", &cases, "symbols");
}

#[test]
fn an_object_or_a_bad_array_rejects_the_row_by_field() {
    // R-946 (4)
    let rows = [
        r#"{"a":1}"#,
        r#"["A",null]"#,
        r#"["A",["B"]]"#,
        r#"["A",{"b":1}]"#,
    ]
    .map(|json| base_with(&format!(r#","symbols":{json}"#)));
    assert_rejected(&rows.each_ref().map(String::as_str), &[(0, "symbols")]);
}

#[test]
fn external_id_takes_a_scalar_and_rejects_an_array() {
    // R-946 (5)
    let at = r#""at":"2024-03-01T15:00:00Z""#;
    let ids = |json: &str| run(&format!(r#"{{"id":{json},{at}}}"#));
    assert_eq!(ids("7").rows[0].external_id, "7");
    assert_eq!(ids("true").rows[0].external_id, "true");
    assert_rejected(
        &[&format!(r#"{{"id":["k1"],{at}}}"#)],
        &[(0, "external_id")],
    );
}

#[test]
fn published_at_that_is_not_a_text_instant_rejects_the_row() {
    // R-946 (6)
    assert_rejected(
        &[
            r#"{"id":"k1","at":20240301}"#,
            r#"{"id":"k1","at":true}"#,
            r#"{"id":"k1","at":null}"#,
            r#"{"id":"k1"}"#,
            r#"{"id":"k1","at":["2024-03-01"]}"#,
            r#"{"id":"k1","at":{"t":1}}"#,
        ],
        &[(0, "published_at")],
    );
}

#[test]
fn the_first_failing_check_names_the_reject() {
    // R-946 (7)
    assert_rejected(&[r#"{"at":"soon","symbols":{}}"#], &[(0, "external_id")]);
    assert_rejected(
        &[r#"{"id":"k1","at":"soon","symbols":{}}"#],
        &[(0, "published_at")],
    );
    assert_rejected(&[&base_with(r#","symbols":{},"v":{}"#)], &[(0, "symbols")]);
    assert_rejected(&["5", r#""x""#, "[1]", "null"], &[(0, "external_id")]);
}

#[test]
fn rejects_are_one_per_row_and_the_other_rows_keep_their_order() {
    // R-946 (8)
    let rows =
        format!(r#"{BASE},{{"id":"k2","at":"soon"}},{{"id":"k3","at":"2024-03-01T15:00:00Z"}}"#);
    let out = run(&rows);
    let ids: Vec<&str> = out.rows.iter().map(|r| r.external_id.as_str()).collect();
    assert_eq!(ids, ["k1", "k3"]);
    assert_eq!(out.rejected, rejects(&[(1, "published_at")]));
    let out = run(&format!(r#"5,{BASE},{{"id":"k2"}}"#));
    assert_eq!(out.rows.len(), 1);
    assert_eq!(out.rows[0].external_id, "k1");
    assert_eq!(
        out.rejected,
        rejects(&[(0, "external_id"), (2, "published_at")])
    );
}

#[test]
fn identity_fields_stay_out_of_fields_and_entity_is_a_plain_field() {
    // R-946 (9)
    let spec = spec(RecordKind::Headline, &[("entity", "/who")]);
    let out = run_with(&spec, &base_with(r#","who":"MSFT""#));
    assert_eq!(out.rows[0].entity, "AAPL");
    assert_eq!(fields_of(&out), map(&[("entity", "MSFT")]));
}

#[test]
fn nested_pointers_are_followed_and_a_missing_one_omits_the_key() {
    // R-946 (10)
    let row = base_with(r#","meta":{"v":"x"}"#);
    let found = spec(RecordKind::Headline, &[("value", "/meta/v")]);
    assert_eq!(fields_of(&run_with(&found, &row)), map(&[("value", "x")]));
    let absent = spec(RecordKind::Headline, &[("value", "/meta/w")]);
    assert_eq!(fields_of(&run_with(&absent, &row)), map(&[]));
}

#[test]
fn each_record_carries_source_kind_hash_and_receive_time() {
    // R-946 (11)
    use {RecordKind as C, StoreKind as S};
    let kinds = [
        (C::Headline, S::Headline),
        (C::Observation, S::Observation),
        (C::Filing, S::Filing),
        (C::Fundamental, S::Fundamental),
        (C::Event, S::Event),
    ];
    kinds.iter().for_each(|(config, store)| {
        let out = run_with(&spec(*config, &[]), BASE);
        let record = &out.rows[0];
        assert_eq!(record.source, "news");
        assert_eq!(record.kind, *store);
        assert_eq!(record.payload_sha256, HASH);
        assert_eq!(record.received_at, received());
    });
}

#[test]
fn a_document_format_is_a_shape_error() {
    // R-946 (12)
    let mut cfg = spec(RecordKind::Headline, &[]);
    cfg.format = Format::Document;
    let result = extract(&cfg, "AAPL", b"{}", HASH, received());
    assert!(matches!(result, Err(SourcesError::Shape(_))));
}

#[test]
fn extracted_and_rejected_are_debug_clone_eq() {
    // R-946 (13)
    fn needs<T: std::fmt::Debug + Clone + PartialEq + Eq>() {}
    needs::<Extracted>();
    needs::<Rejected>();
}
