//! R-773 (D-130, D-132, D-242, S1-X13): `extract` reads `json_columns` bodies as parallel arrays.

use std::collections::BTreeMap;

use chrono::{DateTime, TimeZone, Utc};
use pt_config::sources::{ForEach, Format, RecordKind, SourceCfg, Transport};
use pt_sources::error::SourcesError;
use pt_sources::extract::{extract, Extracted, Rejected};

const BODY: &str = include_str!("fixtures/sources/filings.json");
const FORMS: &str = r#""form":["10-K","10-Q"]"#;
const ACCEPTED: &str = r#"["2024-03-01T16:05:00-05:00","2024-03-04T08:00:00-05:00"]"#;

fn spec(rows_pointer: &str, form_pointer: &str) -> SourceCfg {
    let pointers = [
        ("external_id", "/acc"),
        ("published_at", "/accepted"),
        ("form", form_pointer),
    ];
    SourceCfg {
        name: "edgar".into(),
        transport: Transport::Http,
        host: "data.example.invalid".into(),
        request: "/sub".into(),
        for_each: ForEach::Once,
        of: String::new(),
        series: Vec::new(),
        format: Format::JsonColumns,
        record_kind: RecordKind::Filing,
        rows: rows_pointer.into(),
        fields: pointers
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

fn received() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2024, 3, 5, 12, 0, 0).unwrap()
}

fn read(cfg: &SourceCfg, body: &str) -> Result<Extracted, SourcesError> {
    extract(cfg, "AAPL", body.as_bytes(), "feedface", received())
}

/// The fixture body with `from` replaced by `to`; the replaced text must be in the fixture.
fn swap(from: &str, to: &str) -> String {
    assert!(BODY.contains(from), "{from:?} is not in the fixture");
    BODY.replace(from, to)
}

fn run(body: &str) -> Extracted {
    read(&spec("/recent", "/form"), body).unwrap()
}

fn ids(out: &Extracted) -> Vec<&str> {
    out.rows.iter().map(|r| r.external_id.as_str()).collect()
}

fn form_of(out: &Extracted, index: usize) -> Option<&str> {
    out.rows[index].fields.get("form").map(String::as_str)
}

fn reject(index: usize, reason: &str) -> Rejected {
    Rejected {
        index,
        reason: reason.to_string(),
    }
}

fn assert_shape(result: Result<Extracted, SourcesError>, what: &str) {
    assert!(
        matches!(result, Err(SourcesError::Shape(_))),
        "{what}: {result:?}"
    );
}

#[test]
fn parallel_arrays_become_one_row_per_index() {
    // R-773 acceptance
    let out = run(BODY);
    assert_eq!(ids(&out), ["x1", "x2"]);
    assert_eq!(
        out.rows[0].published_at,
        Some(Utc.with_ymd_and_hms(2024, 3, 1, 21, 5, 0).unwrap())
    );
    assert_eq!(
        out.rows[1].published_at,
        Some(Utc.with_ymd_and_hms(2024, 3, 4, 13, 0, 0).unwrap())
    );
    assert_eq!(form_of(&out, 0), Some("10-K"));
    assert_eq!(form_of(&out, 1), Some("10-Q"));
    assert!(out.rejected.is_empty());
}

#[test]
fn unequal_array_lengths_are_a_shape_error() {
    // R-773 (D-242)
    let body = swap(r#""form":["10-K","10-Q"]"#, r#""form":["10-K"]"#);
    assert_shape(read(&spec("/recent", "/form"), &body), "unequal");
}

#[test]
fn a_rows_pointer_that_finds_no_object_is_a_shape_error() {
    // R-773 (Revision 9): a boolean, and nothing
    ["/synthetic", "/missing"].iter().for_each(|pointer| {
        assert_shape(read(&spec(pointer, "/form"), BODY), pointer);
    });
}

#[test]
fn a_mapped_pointer_that_finds_no_array_is_a_shape_error() {
    // R-773 (Revision 9): a missing pointer, and a string in place of the array
    assert_shape(read(&spec("/recent", "/nope"), BODY), "nope");
    let body = swap(FORMS, r#""form":"10-K""#);
    assert_shape(read(&spec("/recent", "/form"), &body), "string");
}

#[test]
fn an_unmapped_fourth_array_changes_nothing() {
    // R-773 (Revision 9)
    let body = swap(FORMS, r#""form":["10-K","10-Q"],"extra":[1]"#);
    assert_eq!(run(&body), run(BODY));
}

#[test]
fn empty_mapped_arrays_give_no_rows_and_no_rejects() {
    // R-773 (Revision 9; edge case: empty mapped arrays)
    let body = r#"{"recent":{"acc":[],"accepted":[],"form":[]}}"#;
    let out = run(body);
    assert!(out.rows.is_empty());
    assert!(out.rejected.is_empty());
}

#[test]
fn an_unreadable_time_rejects_its_row_and_keeps_the_other() {
    // R-773 (Revision 9; D-241 published_at)
    let body = swap(ACCEPTED, r#"["soon","2024-03-04T08:00:00-05:00"]"#);
    let out = run(&body);
    assert_eq!(ids(&out), ["x2"]);
    assert_eq!(out.rejected, [reject(0, "published_at")]);
}

#[test]
fn a_null_id_rejects_its_row_and_keeps_the_other() {
    // R-773 (Revision 9; D-241 external_id)
    let body = swap(r#""acc":["x1","x2"]"#, r#""acc":["x1",null]"#);
    let out = run(&body);
    assert_eq!(ids(&out), ["x1"]);
    assert_eq!(out.rejected, [reject(1, "external_id")]);
}

#[test]
fn a_null_form_omits_the_key_and_keeps_the_row() {
    // R-773 (Revision 9; D-241 null field omitted)
    let body = swap(FORMS, r#""form":["10-K",null]"#);
    let out = run(&body);
    assert_eq!(ids(&out), ["x1", "x2"]);
    assert_eq!(form_of(&out, 0), Some("10-K"));
    assert_eq!(form_of(&out, 1), None);
    assert!(out.rejected.is_empty());
}

#[test]
fn an_array_form_is_joined_and_an_object_form_is_rejected() {
    // R-773 (Revision 9; D-241 array joined by commas, object rejected by name)
    let body = swap(FORMS, r#""form":[["10-K","A"],{"a":1}]"#);
    let out = run(&body);
    assert_eq!(ids(&out), ["x1"]);
    assert_eq!(form_of(&out, 0), Some("10-K,A"));
    assert_eq!(out.rejected, [reject(1, "form")]);
}
