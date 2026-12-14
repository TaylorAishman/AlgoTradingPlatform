//! R-960: `load_inputs` writes the cleaned entity of an observation as `series` and counts the
//! three latest per stored entity (D-269, D-158).

use std::collections::{BTreeMap, BTreeSet};

use chrono::{DateTime, Days, NaiveDate, Utc};
use pt_agent::store_view::load_inputs;
use pt_config::config::parse;
use pt_store::db::Store;
use pt_store::pit::{NewRecord, RecordKind};

const CONFIG: &str =
    "[[universe]]\nsymbol = \"SPY\"\nasset_class = \"equity\"\nshortable = true\n\n\
[agent]\ntools = [\"tsmom-v1\"]\n";

fn at(text: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(text)
        .expect("an instant")
        .with_timezone(&Utc)
}

/// Observations of the entities, the value `n` of the `n`th received on the `n`th day.
fn batch(entities: &[&str]) -> Vec<NewRecord> {
    let first = at("2024-02-20T12:00:00Z");
    entities
        .iter()
        .enumerate()
        .map(|(n, entity)| NewRecord {
            source: "fred".into(),
            kind: RecordKind::Observation,
            external_id: format!("x{n}"),
            entity: entity.to_string(),
            published_at: None,
            received_at: first + Days::new(u64::try_from(n).expect("small")),
            payload_sha256: "p".into(),
            fields: BTreeMap::from([("value".to_string(), n.to_string())]),
        })
        .collect()
}

/// The (series, value) pairs listed after storing `entities`, sorted, under `agent_text`.
fn listed(entities: &[&str], agent_text: &str) -> Vec<(String, String)> {
    let store = Store::open_in_memory().expect("a store");
    store.put_records(&batch(entities)).expect("stored");
    let cfg = parse(&format!("{CONFIG}{agent_text}")).expect("the config parses");
    let session = NaiveDate::from_ymd_opt(2024, 3, 1).expect("a date");
    let inputs = load_inputs(
        &store,
        &cfg,
        "agent-0123456789abcdef",
        &BTreeSet::new(),
        session,
        at("2024-03-01T22:30:00Z"),
    )
    .expect("load_inputs succeeds");
    let mut rows: Vec<(String, String)> = inputs
        .macro_rows
        .into_iter()
        .map(|m| (m.series, m.value))
        .collect();
    rows.sort();
    rows
}

#[test]
fn a_control_character_and_outer_white_space_are_removed_from_the_series() {
    // R-960 (1): space, `DG`, U+0007, `S10`, line feed.
    let rows = listed(&[" DG\u{7}S10\n"], "");
    assert_eq!(rows, [("DGS10".to_string(), "0".to_string())]);
}

#[test]
fn a_long_series_is_cut_to_max_text_chars() {
    // R-960 (2): default 400, configured 50.
    let long = "E".repeat(5000);
    let default = listed(&[long.as_str()], "");
    assert_eq!(default, [("E".repeat(400), "0".to_string())]);
    let cut = listed(&[long.as_str()], "max_text_chars = 50\n");
    assert_eq!(cut, [("E".repeat(50), "0".to_string())]);
}

#[test]
fn three_latest_are_counted_per_stored_entity_not_per_cleaned_one() {
    // R-960 (3): `AB` and `A`, U+0007, `B` are two stored entities of one cleaned text.
    let plain = "AB";
    let dirty = "A\u{7}B";
    let entities = [plain, plain, plain, plain, dirty, dirty, dirty, dirty];
    let want: Vec<(String, String)> = ["1", "2", "3", "5", "6", "7"]
        .map(|v| ("AB".to_string(), v.to_string()))
        .to_vec();
    assert_eq!(listed(&entities, ""), want);
}

#[test]
fn a_non_ascii_series_is_kept() {
    // R-960 (4): pin.
    let rows = listed(&["T10Y2Y é"], "");
    assert_eq!(rows, [("T10Y2Y é".to_string(), "0".to_string())]);
}
