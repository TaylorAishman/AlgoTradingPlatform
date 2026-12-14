//! R-774 (D-130, D-132, D-242): `extract` reads `csv` bodies by column name.

use std::collections::BTreeMap;

use chrono::{DateTime, TimeZone, Utc};
use pt_config::sources::{ForEach, Format, RecordKind, SourceCfg, Transport};
use pt_sources::error::SourcesError;
use pt_sources::extract::{extract, Extracted, Rejected};

const BODY: &str = include_str!("fixtures/sources/events.csv");
const HEADER: &str = "# synthetic\nid,published,name,scheduled_at\n";

fn spec(id_column: &str) -> SourceCfg {
    let columns = [
        ("external_id", id_column),
        ("published_at", "published"),
        ("name", "name"),
        ("scheduled_at", "scheduled_at"),
    ];
    SourceCfg {
        name: "calendar".into(),
        transport: Transport::File,
        host: String::new(),
        request: "events.csv".into(),
        for_each: ForEach::Once,
        of: String::new(),
        series: Vec::new(),
        format: Format::Csv,
        record_kind: RecordKind::Event,
        rows: String::new(),
        fields: columns
            .iter()
            .map(|(name, column)| (name.to_string(), column.to_string()))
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

fn read(cfg: &SourceCfg, body: &[u8]) -> Result<Extracted, SourcesError> {
    extract(cfg, "FED", body, "feedface", received())
}

fn run(body: &str) -> Extracted {
    read(&spec("id"), body.as_bytes()).unwrap()
}

/// The header of the fixture followed by `records`.
fn with_records(records: &str) -> String {
    format!("{HEADER}{records}")
}

fn ids(out: &Extracted) -> Vec<&str> {
    out.rows.iter().map(|r| r.external_id.as_str()).collect()
}

fn name_of(out: &Extracted, index: usize) -> Option<&str> {
    out.rows[index].fields.get("name").map(String::as_str)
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
fn a_record_is_read_by_column_name_and_the_comment_line_is_skipped() {
    // R-774 acceptance
    let out = run(BODY);
    assert_eq!(ids(&out), ["m1"]);
    assert_eq!(name_of(&out, 0), Some("FOMC"));
    assert_eq!(
        out.rows[0].published_at,
        Some(Utc.with_ymd_and_hms(2024, 1, 6, 4, 59, 59).unwrap())
    );
    assert_eq!(
        out.rows[0].fields.get("scheduled_at").map(String::as_str),
        Some("2024-03-20T14:00:00-04:00")
    );
    assert!(out.rejected.is_empty());
}

#[test]
fn a_missing_mapped_column_is_a_shape_error() {
    // R-774
    assert_shape(read(&spec("ident"), BODY.as_bytes()), "no ident column");
}

#[test]
fn a_body_that_is_not_utf8_or_has_no_header_is_a_shape_error() {
    // R-774 (Revision 9)
    let bodies: [&[u8]; 3] = [b"\xff", b"", b"# synthetic\n"];
    bodies
        .iter()
        .for_each(|body| assert_shape(read(&spec("id"), body), &format!("{body:?}")));
}

#[test]
fn a_header_with_no_record_gives_no_rows_and_no_rejects() {
    // R-774 (Revision 9)
    let out = run(HEADER);
    assert!(out.rows.is_empty());
    assert!(out.rejected.is_empty());
}

#[test]
fn quoted_cells_keep_commas_and_doubled_quotes() {
    // R-774 (Revision 9)
    let out = run(&with_records(
        "m1,2024-01-05,\"a,b\",x\nm2,2024-01-05,\"say \"\"hi\"\"\",x\n",
    ));
    assert_eq!(name_of(&out, 0), Some("a,b"));
    assert_eq!(name_of(&out, 1), Some("say \"hi\""));
}

#[test]
fn an_empty_name_cell_is_kept_as_the_empty_text() {
    // R-774 (Revision 9)
    let out = run(&with_records("m1,2024-01-05,,x\n"));
    assert_eq!(name_of(&out, 0), Some(""));
}

#[test]
fn unusable_cells_reject_the_record_by_mapped_name() {
    // R-774 (Revision 9): empty id, empty published, unparseable published
    let out = run(&with_records(
        ",2024-01-05,n,x\nm2,,n,x\nm3,soon,n,x\nm4,2024-01-05,n,x\n",
    ));
    assert_eq!(ids(&out), ["m4"]);
    assert_eq!(
        out.rejected,
        [
            reject(0, "external_id"),
            reject(1, "published_at"),
            reject(2, "published_at")
        ]
    );
}

#[test]
fn a_record_of_three_or_five_cells_is_rejected_as_columns_even_with_an_empty_id() {
    // R-774 (Revision 9)
    let out = run(&with_records(
        "m1,2024-01-05,n\n,2024-01-05,n\nm3,2024-01-05,n,x,extra\nm4,2024-01-05,n,x\n",
    ));
    assert_eq!(ids(&out), ["m4"]);
    assert_eq!(
        out.rejected,
        [
            reject(0, "columns"),
            reject(1, "columns"),
            reject(2, "columns")
        ]
    );
}

#[test]
fn crlf_line_ends_and_a_missing_last_line_end_give_the_same_row() {
    // R-774 (Revision 9)
    let expected = run(BODY);
    assert_eq!(run(&BODY.replace('\n', "\r\n")), expected);
    assert_eq!(run(BODY.trim_end_matches('\n')), expected);
}

#[test]
fn an_empty_line_is_no_record_and_a_hash_line_after_the_header_is_a_record() {
    // R-774 (Revision 9): indexes count data records from 0
    let out = run(&with_records(
        "m1,2024-01-05,n,x\n\n#x,2024-01-05,N,2024-03-20T14:00:00-04:00\nm3,soon,n,x\n",
    ));
    assert_eq!(ids(&out), ["m1", "#x"]);
    assert_eq!(out.rejected, [reject(2, "published_at")]);
}
