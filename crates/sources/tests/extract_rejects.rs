//! R-775 (D-130, D-241, S1-X13): rows that `extract` cannot use are listed in `rejected`.

use std::collections::BTreeMap;

use chrono::{DateTime, TimeZone, Utc};
use pt_config::sources::{ForEach, Format, RecordKind, SourceCfg, Transport};
use pt_sources::extract::{extract, Extracted, Rejected};

const FIRST: &str = r#"{"id":"a1","realtime":"2024-03-01","date":"2024-02-01","value":"3.1"}"#;

fn spec() -> SourceCfg {
    let pointers = [
        ("external_id", "/id"),
        ("published_at", "/realtime"),
        ("date", "/date"),
        ("value", "/value"),
    ];
    SourceCfg {
        name: "fred".into(),
        transport: Transport::Http,
        host: "data.example.invalid".into(),
        request: "/obs".into(),
        for_each: ForEach::Once,
        of: String::new(),
        series: Vec::new(),
        format: Format::JsonRows,
        record_kind: RecordKind::Observation,
        rows: "/observations".into(),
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

/// The second row of the R-772 body, with `id_member` in front of its other members
/// (`"id":7`, or empty text for no `id`).
fn second_row(id_member: &str) -> String {
    let rest = r#""realtime":"2024-03-01","date":"2024-03-01","value":7"#;
    match id_member {
        "" => format!("{{{rest}}}"),
        member => format!("{{{member},{rest}}}"),
    }
}

fn run(first: &str, second: &str) -> Extracted {
    let body = format!(r#"{{"synthetic":true,"observations":[{first},{second}]}}"#);
    extract(&spec(), "GDP", body.as_bytes(), "feedface", received()).unwrap()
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

#[test]
fn a_second_row_without_a_usable_id_is_rejected_and_the_first_is_kept() {
    // R-775 (no id, object, empty text, null)
    let members = ["", r#""id":{"a":1}"#, r#""id":"""#, r#""id":null"#];
    members.iter().for_each(|member| {
        let out = run(FIRST, &second_row(member));
        assert_eq!(ids(&out), ["a1"], "member {member:?}");
        assert_eq!(
            out.rejected,
            [reject(1, "external_id")],
            "member {member:?}"
        );
    });
}

#[test]
fn a_numeric_id_is_kept_as_its_text() {
    // R-775 (`"id":7` gives two rows, no reject)
    let out = run(FIRST, &second_row(r#""id":7"#));
    assert_eq!(ids(&out), ["a1", "7"]);
    assert!(out.rejected.is_empty(), "got {out:?}");
}

#[test]
fn rows_without_ids_are_all_rejected_in_index_order() {
    // R-775 (id removed from both rows)
    let first = r#"{"realtime":"2024-03-01","date":"2024-02-01","value":"3.1"}"#;
    let out = run(first, &second_row(""));
    assert!(out.rows.is_empty(), "got {out:?}");
    assert_eq!(
        out.rejected,
        [reject(0, "external_id"), reject(1, "external_id")]
    );
}
