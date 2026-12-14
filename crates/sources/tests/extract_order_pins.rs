//! R-979 (D-295, D-241, D-130): `json_columns` pointers are read in the rows object,
//! and a row that fails two checks is listed once with the earlier reason.

use std::collections::BTreeMap;

use chrono::{DateTime, TimeZone, Utc};
use pt_config::sources::{ForEach, Format, RecordKind, SourceCfg, Transport};
use pt_sources::error::SourcesError;
use pt_sources::extract::{extract, Extracted, Rejected};

const T1: &str = "2024-03-01T16:05:00-05:00";
const T2: &str = "2024-03-04T08:00:00-05:00";

/// A spec named `name` of `format` and `record_kind` that reads `rows` and maps each
/// `(field, pointer)` pair.
fn spec(
    name: &str,
    format: Format,
    record_kind: RecordKind,
    rows: &str,
    pairs: &[(&str, &str)],
) -> SourceCfg {
    SourceCfg {
        name: name.into(),
        transport: Transport::Http,
        host: "data.example.invalid".into(),
        request: "/sub".into(),
        for_each: ForEach::Once,
        of: String::new(),
        series: Vec::new(),
        format,
        record_kind,
        rows: rows.into(),
        fields: pairs
            .iter()
            .map(|(name, pointer)| (name.to_string(), pointer.to_string()))
            .collect::<BTreeMap<_, _>>(),
        min_interval_minutes: 60,
        max_requests_per_minute: 60,
        auth_header: String::new(),
        secret: String::new(),
        lookback_days: 7,
    }
}

/// The spec of R-773 with `rows` and the pointers of `external_id` and `form` changed.
fn columns(rows: &str, id_pointer: &str, form_pointer: &str) -> SourceCfg {
    let pairs = [
        ("external_id", id_pointer),
        ("published_at", "/accepted"),
        ("form", form_pointer),
    ];
    spec(
        "edgar",
        Format::JsonColumns,
        RecordKind::Filing,
        rows,
        &pairs,
    )
}

/// The body of R-773 with the three arrays given as JSON text.
fn body(acc: &str, accepted: &str, form: &str) -> String {
    format!(r#"{{"synthetic":true,"recent":{{"acc":{acc},"accepted":{accepted},"form":{form}}}}}"#)
}

fn pair(first: &str, second: &str) -> String {
    format!(r#"["{first}","{second}"]"#)
}

fn read(cfg: &SourceCfg, text: &str) -> Result<Extracted, SourcesError> {
    let received: DateTime<Utc> = Utc.with_ymd_and_hms(2024, 3, 5, 12, 0, 0).unwrap();
    extract(cfg, "AAPL", text.as_bytes(), "feedface", received)
}

fn ids(out: &Extracted) -> Vec<&str> {
    out.rows.iter().map(|r| r.external_id.as_str()).collect()
}

fn reject(index: usize, reason: &str) -> Rejected {
    Rejected {
        index,
        reason: reason.to_string(),
    }
}

fn assert_shape(result: Result<Extracted, SourcesError>) {
    assert!(matches!(result, Err(SourcesError::Shape(_))), "{result:?}");
}

#[test]
fn pointer_from_the_body_root_is_shape() {
    // R-979 (1), D-295
    let text = body(&pair("x1", "x2"), &pair(T1, T2), r#"["10-K","10-Q"]"#);
    assert_shape(read(&columns("/recent", "/recent/acc", "/form"), &text));
}

#[test]
fn nested_pointer_is_read_in_the_rows_object() {
    // R-979 (2), D-295
    let text = format!(
        r#"{{"synthetic":true,"recent":{{"cols":{{"acc":["x1","x2"]}},"accepted":{},"form":["10-K","10-Q"]}}}}"#,
        pair(T1, T2)
    );
    let out = read(&columns("/recent", "/cols/acc", "/form"), &text).unwrap();
    assert_eq!(ids(&out), ["x1", "x2"]);
    assert!(out.rejected.is_empty());
}

#[test]
fn empty_rows_pointer_reads_the_root_object() {
    // R-979 (3), D-295
    let text = format!(
        r#"{{"synthetic":true,"acc":["x1","x2"],"accepted":{},"form":["10-K","10-Q"]}}"#,
        pair(T1, T2)
    );
    let out = read(&columns("", "/acc", "/form"), &text).unwrap();
    assert_eq!(ids(&out), ["x1", "x2"]);
    assert_eq!(
        out.rows[1].published_at,
        Some(Utc.with_ymd_and_hms(2024, 3, 4, 13, 0, 0).unwrap())
    );
    assert_eq!(
        out.rows[1].fields.get("form").map(String::as_str),
        Some("10-Q")
    );
    assert!(out.rejected.is_empty());
}

#[test]
fn empty_field_pointer_is_shape() {
    // R-979 (4), D-295
    let text = body(&pair("x1", "x2"), &pair(T1, T2), r#"["10-K","10-Q"]"#);
    assert_shape(read(&columns("/recent", "/acc", ""), &text));
}

#[test]
fn json_columns_row_failing_id_and_time_is_listed_once_as_external_id() {
    // R-979 (5), D-295, D-241
    let text = body(r#"[null,"x2"]"#, &pair("soon", T2), r#"["10-K","10-Q"]"#);
    let out = read(&columns("/recent", "/acc", "/form"), &text).unwrap();
    assert_eq!(ids(&out), ["x2"]);
    assert_eq!(out.rejected, [reject(0, "external_id")]);
}

#[test]
fn json_columns_row_failing_time_and_form_is_listed_once_as_published_at() {
    // R-979 (6), D-295, D-241
    let text = body(&pair("x1", "x2"), &pair("soon", T2), r#"[{"a":1},"10-Q"]"#);
    let out = read(&columns("/recent", "/acc", "/form"), &text).unwrap();
    assert_eq!(ids(&out), ["x2"]);
    assert_eq!(out.rejected, [reject(0, "published_at")]);
}

#[test]
fn csv_record_failing_id_and_time_is_listed_once_as_external_id() {
    // R-979 (7), R-774, D-241
    let pairs = [
        ("external_id", "id"),
        ("published_at", "published"),
        ("name", "name"),
        ("scheduled_at", "scheduled_at"),
    ];
    let text = "# synthetic\nid,published,name,scheduled_at\n\
                ,soon,FOMC,2024-03-20T14:00:00-04:00\n\
                m2,2024-01-05,CPI,2024-03-12T08:30:00-04:00\n";
    let cfg = spec("calendar", Format::Csv, RecordKind::Event, "", &pairs);
    let out = read(&cfg, text).unwrap();
    assert_eq!(ids(&out), ["m2"]);
    assert_eq!(out.rejected, [reject(0, "external_id")]);
}
