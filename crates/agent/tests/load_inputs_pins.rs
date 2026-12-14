//! R-963: `load_inputs` cuts `date` and `value` to `agent.max_text_chars`, counts records for
//! the latest three, and refuses stored fields that are no JSON object of strings (D-269,
//! S1-R65; Arch 6.9 "`BundleInputs`, filled").

use std::collections::{BTreeMap, BTreeSet};

use chrono::{DateTime, NaiveDate, Utc};
use pt_agent::bundle::MacroRow;
use pt_agent::error::AgentError;
use pt_agent::store_view::load_inputs;
use pt_config::config::parse;
use pt_store::db::Store;
use pt_store::pit::{NewRecord, RecordKind};

fn at(text: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(text)
        .expect("an instant")
        .with_timezone(&Utc)
}

fn observation(id: &str, received: &str, date: &str, value: &str) -> NewRecord {
    NewRecord {
        source: "fred".into(),
        kind: RecordKind::Observation,
        external_id: id.into(),
        entity: "DGS10".into(),
        published_at: None,
        received_at: at(received),
        payload_sha256: "p".into(),
        fields: BTreeMap::from([("date".into(), date.into()), ("value".into(), value.into())]),
    }
}

/// Loads the macro rows; `max_text_chars` is written to the config only when given, so `None`
/// loads the default limit.
fn load(store: &Store, max_text_chars: Option<u32>) -> Result<Vec<MacroRow>, AgentError> {
    let mut text = String::from(
        "[[universe]]\nsymbol = \"SPY\"\nasset_class = \"equity\"\nshortable = true\n\n\
[agent]\ntools = [\"tsmom-v1\"]\n",
    );
    if let Some(limit) = max_text_chars {
        text.push_str(&format!("max_text_chars = {limit}\n"));
    }
    let session = NaiveDate::from_ymd_opt(2024, 3, 1).expect("a date");
    load_inputs(
        store,
        &parse(&text).expect("the config parses"),
        "agent-0123456789abcdef",
        &BTreeSet::new(),
        session,
        at("2024-03-01T22:30:00Z"),
    )
    .map(|inputs| inputs.macro_rows)
}

#[test]
fn a_long_date_and_value_are_cut_to_the_default_and_the_configured_limit() {
    // R-963 (1): 5,000 characters give 400 by default and 50 with max_text_chars = 50.
    let store = Store::open_in_memory().expect("a store");
    let long = "7".repeat(5000);
    store
        .put_records(&[observation("long", "2024-02-29T12:00:00Z", &long, &long)])
        .expect("records stored");
    let cut_to = |n: usize| {
        let text = "7".repeat(n);
        [MacroRow {
            series: "DGS10".into(),
            date: text.clone(),
            value: text,
            available_at: at("2024-02-29T12:00:00Z"),
            backfilled: false,
        }]
    };
    assert_eq!(load(&store, None).expect("loads"), cut_to(400));
    assert_eq!(load(&store, Some(50)).expect("loads"), cut_to(50));
}

#[test]
fn the_latest_three_count_records_so_corrections_of_one_date_fill_them() {
    // R-963 (2), S1-R65: one january record and three corrections of february: the three
    // february records are listed, each with its date, and the january record is not.
    let store = Store::open_in_memory().expect("a store");
    let mut records = vec![observation(
        "jan",
        "2024-02-01T12:00:00Z",
        "2024-01-31",
        "4.0",
    )];
    records.extend(
        [("12", "4.1"), ("13", "4.2"), ("14", "4.3")].map(|(hour, value)| {
            observation(
                "feb",
                &format!("2024-03-01T{hour}:00:00Z"),
                "2024-02-29",
                value,
            )
        }),
    );
    store.put_records(&records).expect("records stored");
    let mut rows = load(&store, Some(400)).expect("loads");
    rows.sort_by(|a, b| a.value.cmp(&b.value));
    let expected = [("4.1", "12"), ("4.2", "13"), ("4.3", "14")].map(|(value, hour)| MacroRow {
        series: "DGS10".into(),
        date: "2024-02-29".into(),
        value: value.into(),
        available_at: at(&format!("2024-03-01T{hour}:00:00Z")),
        backfilled: false,
    });
    assert_eq!(rows, expected);
}

#[test]
fn stored_fields_that_are_no_object_of_strings_give_a_store_error() {
    // R-963 (3), D-269: an array, an object with a number and no JSON are `Store` errors; the
    // message text is not asserted.
    ["[1]", r#"{"value":1}"#, "x"]
        .iter()
        .for_each(|fields_json| {
            let store = Store::open_in_memory().expect("a store");
            let instant = "2024-02-29T12:00:00.000000000Z";
            store
                .execute_raw(&format!(
                    "INSERT INTO records (source, kind, external_id, entity, received_at, \
available_at, backfilled, payload_sha256, content_sha256, fields_json) VALUES ('fred', \
'observation', 'x', 'DGS10', '{instant}', '{instant}', 0, 'p', 'c', '{fields_json}')"
                ))
                .expect("row inserted");
            let result = load(&store, Some(400));
            assert!(
                matches!(result, Err(AgentError::Store(_))),
                "{fields_json}: {result:?}"
            );
        });
}
