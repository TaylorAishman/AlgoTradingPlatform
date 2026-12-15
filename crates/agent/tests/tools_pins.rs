//! R-967: `execute` reads a `records` window of `days` times 24 hours before the cut, writes field
//! names as stored, matches the empty entity exactly and writes a failure as one `error` key
//! (D-275, S157-X09, S157-X10, S65-X02; research-llm-agents-eval and research-llm cards).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Debug;

use chrono::{DateTime, NaiveDate, Utc};
use pt_agent::tools::{execute, ToolEnv};
use pt_agent::toolspec::ToolCall;
use pt_config::config::{parse, Config};
use pt_core::view::MemoryView;
use pt_store::db::Store;
use pt_store::pit::{NewRecord, RecordKind};
use serde_json::Value;

const CONFIG: &str = "[[universe]]\nsymbol = \"SPY\"\nasset_class = \"equity\"\nshortable = true\n";

fn at(text: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(text)
        .expect("an instant")
        .with_timezone(&Utc)
}

fn record(id: &str, entity: &str, received: &str, fields: &[(&str, &str)]) -> NewRecord {
    NewRecord {
        source: "news".into(),
        kind: RecordKind::Headline,
        external_id: id.into(),
        entity: entity.into(),
        published_at: None,
        received_at: at(received),
        payload_sha256: "p".into(),
        fields: fields
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect::<BTreeMap<String, String>>(),
    }
}

fn store_with(rows: &[NewRecord]) -> Store {
    let store = Store::open_in_memory().expect("a store");
    store.put_records(rows).expect("records stored");
    store
}

fn run(store: &Store, call: &ToolCall) -> String {
    let cfg: Config = parse(CONFIG).expect("the config parses");
    let allocatable = BTreeSet::new();
    let view = MemoryView::new();
    let env = ToolEnv {
        store,
        cfg: &cfg,
        view: &view,
        allocatable: &allocatable,
        session: NaiveDate::from_ymd_opt(2024, 3, 11).expect("a date"),
        cut_at: at("2024-03-11T20:00:00Z"),
        created_at: at("2024-03-11T22:30:00Z"),
    };
    execute(call, &env)
}

fn call(entity: Option<&str>, days: u32) -> ToolCall {
    ToolCall::Records {
        kind: RecordKind::Headline,
        entity: entity.map(str::to_string),
        days,
        limit: 50,
    }
}

/// The `external_id` values of a `records` answer, in order.
fn ids(answer: &str) -> Vec<String> {
    let parsed: Value = serde_json::from_str(answer).expect("a JSON answer");
    parsed
        .as_array()
        .expect("an array")
        .iter()
        .map(|r| r["external_id"].as_str().expect("an id").to_string())
        .collect()
}

fn window_store() -> Store {
    store_with(&[
        record("a", "AAPL", "2024-03-08T19:59:59Z", &[]),
        record("b", "AAPL", "2024-03-08T20:00:00Z", &[]),
        record("c", "AAPL", "2024-03-08T20:30:00Z", &[]),
        record("d", "AAPL", "2024-03-11T19:59:59Z", &[]),
        record("e", "AAPL", "2024-03-11T20:00:00Z", &[]),
    ])
}

#[test]
fn a_three_day_window_starts_at_its_first_instant_and_excludes_the_cut() {
    assert_eq!(ids(&run(&window_store(), &call(None, 3))), ["b", "c", "d"]);
}

#[test]
fn a_four_day_window_reaches_back_across_the_new_york_clock_change() {
    assert_eq!(
        ids(&run(&window_store(), &call(None, 4))),
        ["a", "b", "c", "d"]
    );
}

#[test]
fn a_one_day_window_returns_only_the_last_record_before_the_cut() {
    assert_eq!(ids(&run(&window_store(), &call(None, 1))), ["d"]);
}

#[test]
fn a_field_name_is_written_as_stored_and_its_value_is_cleaned() {
    let store = store_with(&[record(
        "h1",
        "AAPL",
        "2024-03-11T12:00:00Z",
        &[("long  name", "x  y"), ("b", " z ")],
    )]);
    assert_eq!(
        run(&store, &call(None, 1)),
        r#"[{"available_at":"2024-03-11T12:00:00Z","entity":"AAPL","external_id":"h1","fields":{"b":"z","long  name":"x y"}}]"#
    );
}

#[test]
fn a_record_without_a_field_has_an_empty_fields_object() {
    let store = store_with(&[record("h1", "AAPL", "2024-03-11T12:00:00Z", &[])]);
    assert_eq!(
        run(&store, &call(None, 1)),
        r#"[{"available_at":"2024-03-11T12:00:00Z","entity":"AAPL","external_id":"h1","fields":{}}]"#
    );
}

#[test]
fn the_empty_entity_matches_only_the_record_with_the_empty_entity() {
    let store = store_with(&[
        record("h1", "", "2024-03-11T12:00:00Z", &[]),
        record("h2", "AAPL", "2024-03-11T13:00:00Z", &[]),
    ]);
    assert_eq!(ids(&run(&store, &call(Some(""), 1))), ["h1"]);
    assert_eq!(ids(&run(&store, &call(None, 1))), ["h1", "h2"]);
}

fn raw_store(kind: &str, fields_json: &str) -> Store {
    let store = Store::open_in_memory().expect("a store");
    store
        .execute_raw(&format!(
            "INSERT INTO records (source, kind, external_id, entity, published_at, received_at, \
             available_at, backfilled, payload_sha256, content_sha256, fields_json) VALUES \
             ('news', '{kind}', 'x1', 'AAPL', NULL, '2024-03-08T12:00:00.000000000Z', \
             '2024-03-08T12:00:00.000000000Z', 0, 'p', 'c', '{fields_json}')"
        ))
        .expect("a raw record");
    store
}

/// The text of the one `error` key of an answer.
fn error_text(answer: &str) -> String {
    let parsed: Value = serde_json::from_str(answer).expect("a JSON answer");
    let object = parsed.as_object().expect("an object");
    assert_eq!(object.keys().collect::<Vec<_>>(), ["error"]);
    object["error"].as_str().expect("a text").to_string()
}

#[test]
fn stored_fields_that_do_not_parse_give_one_error_key_with_the_store_text() {
    let head = "store error: fields of record 1: ";
    ["[1]", r#"{"title":1}"#, "x"].iter().for_each(|text| {
        let error = error_text(&run(&raw_store("headline", text), &call(None, 7)));
        assert!(error.starts_with(head), "{text}: {error}");
        assert!(error.len() > head.len(), "{text}: {error}");
    });
}

#[test]
fn universe_list_with_unparsable_stored_fields_gives_one_error_key() {
    let error = error_text(&run(
        &raw_store("observation", "[1]"),
        &ToolCall::UniverseList,
    ));
    assert!(error.starts_with("store error: "), "{error}");
}

#[test]
fn tool_env_implements_debug() {
    fn needs_debug<T: Debug>() {}
    needs_debug::<ToolEnv<'static>>();
}
