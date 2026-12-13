//! R-746: `execute` answers `records` and `universe` as of the bundle (S157-X09, S157-X10,
//! S65-X02, D-158, D-261, D-269; research-llm-agents-eval and research-llm cards).

use std::collections::{BTreeMap, BTreeSet};

use chrono::{DateTime, NaiveDate, Utc};
use pt_agent::tools::{execute, ToolEnv};
use pt_agent::toolspec::ToolCall;
use pt_config::config::{parse, Config};
use pt_core::view::MemoryView;
use pt_store::db::Store;
use pt_store::pit::{NewRecord, RecordKind};

const CONFIG: &str =
    "[[universe]]\nsymbol = \"TLT\"\nasset_class = \"treasury\"\nshortable = false\n\n\
[[universe]]\nsymbol = \"SPY\"\nasset_class = \"equity\"\nshortable = true\n\n\
[agent]\ntools = [\"xsmom-v1\", \"tsmom-v1\"]\n";

fn at(text: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(text)
        .expect("an instant")
        .with_timezone(&Utc)
}

fn headline(id: &str, entity: &str, available: &str, title: &str) -> NewRecord {
    NewRecord {
        source: "news".into(),
        kind: RecordKind::Headline,
        external_id: id.into(),
        entity: entity.into(),
        published_at: None,
        received_at: at(available),
        payload_sha256: "p".into(),
        fields: BTreeMap::from([("title".to_string(), title.to_string())]),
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
        session: NaiveDate::from_ymd_opt(2024, 3, 1).expect("a date"),
        cut_at: at("2024-03-01T21:00:00Z"),
        created_at: at("2024-03-01T22:30:00Z"),
    };
    execute(call, &env)
}

fn records(entity: Option<&str>, days: u32, limit: u32) -> ToolCall {
    ToolCall::Records {
        kind: RecordKind::Headline,
        entity: entity.map(str::to_string),
        days,
        limit,
    }
}

fn three() -> Store {
    store_with(&[
        headline("h1", "AAPL", "2024-02-27T15:00:00Z", "one"),
        headline("h2", "AAPL", "2024-03-01T20:59:59Z", "two"),
        headline("h3", "AAPL", "2024-03-01T21:00:00Z", "three"),
    ])
}

const FIRST: &str = r#"{"available_at":"2024-02-27T15:00:00Z","entity":"AAPL","external_id":"h1","fields":{"title":"one"}}"#;
const SECOND: &str = r#"{"available_at":"2024-03-01T20:59:59Z","entity":"AAPL","external_id":"h2","fields":{"title":"two"}}"#;

#[test]
fn records_lists_those_before_the_cut_oldest_first_with_sorted_keys() {
    assert_eq!(
        run(&three(), &records(None, 7, 50)),
        format!("[{FIRST},{SECOND}]")
    );
}

#[test]
fn records_days_one_keeps_only_the_second() {
    assert_eq!(run(&three(), &records(None, 1, 50)), format!("[{SECOND}]"));
}

#[test]
fn records_limit_one_keeps_the_latest() {
    assert_eq!(run(&three(), &records(None, 7, 1)), format!("[{SECOND}]"));
}

#[test]
fn records_of_an_entity_with_no_record_is_an_empty_array() {
    assert_eq!(run(&three(), &records(Some("MSFT"), 7, 50)), "[]");
}

#[test]
fn a_long_field_value_is_cleaned_and_cut_to_max_text_chars() {
    let value = format!("a\u{7}{}", "b".repeat(4998));
    let store = store_with(&[headline("h1", "AAPL", "2024-03-01T20:00:00Z", &value)]);
    let expected = format!(
        r#"[{{"available_at":"2024-03-01T20:00:00Z","entity":"AAPL","external_id":"h1","fields":{{"title":"a{}"}}}}]"#,
        "b".repeat(399)
    );
    assert_eq!(run(&store, &records(None, 7, 50)), expected);
}

#[test]
fn entity_and_external_id_are_cleaned_but_the_argument_matches_the_stored_entity() {
    let store = store_with(&[headline(
        "h\u{7}1",
        "MS\u{7}FT",
        "2024-03-01T20:00:00Z",
        "x",
    )]);
    let expected = r#"[{"available_at":"2024-03-01T20:00:00Z","entity":"MSFT","external_id":"h1","fields":{"title":"x"}}]"#;
    assert_eq!(run(&store, &records(Some("MS\u{7}FT"), 7, 50)), expected);
    assert_eq!(run(&store, &records(Some("MSFT"), 7, 50)), "[]");
}

#[test]
fn universe_list_equals_the_bundle_universe() {
    assert_eq!(
        run(&three(), &ToolCall::UniverseList),
        r#"[{"kind":"etf","symbol":"SPY"},{"kind":"etf","symbol":"TLT"}]"#
    );
}

#[test]
fn records_with_days_u32_max_is_an_error_result() {
    assert_eq!(
        run(&three(), &records(None, u32::MAX, 50)),
        r#"{"error":"tool call refused: days is out of range"}"#
    );
}
