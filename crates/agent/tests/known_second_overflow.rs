//! R-1104 and R-1105: a `created_at` whose bound one second later `chrono` cannot hold is
//! refused by `load_inputs` and answered as an error object by the `features` tool; one
//! second below the maximum is accepted (D-391, D-274, D-381; Arch 6.9 "Overflow", 8.4).
//! Each call has its own `Store::open_in_memory()` with no row.

use std::collections::BTreeSet;

use chrono::{DateTime, NaiveDate, TimeDelta, Utc};
use pt_agent::error::AgentError;
use pt_agent::store_view::load_inputs;
use pt_agent::tools::{execute, ToolEnv};
use pt_agent::toolspec::ToolCall;
use pt_config::config::{parse, Config};
use pt_core::types::Symbol;
use pt_core::view::{FeatureName, MemoryView};
use pt_store::db::Store;
use serde_json::Value;

const CONFIG: &str =
    "[[universe]]\nsymbol = \"SPY\"\nasset_class = \"equity\"\nshortable = true\n\n\
[agent]\ntools = [\"tsmom-v1\"]\n";
/// The base config of "The tool fixture" (R-1098): SPY, TLT and AAPL in the universe.
const TOOL_CONFIG: &str =
    "[[universe]]\nsymbol = \"SPY\"\nasset_class = \"equity\"\nshortable = true\n\n\
[[universe]]\nsymbol = \"TLT\"\nasset_class = \"equity\"\nshortable = true\n\n\
[[universe]]\nsymbol = \"AAPL\"\nasset_class = \"equity\"\nshortable = true\n\n\
[[stocks]]\nsymbol = \"AAPL\"\ncik = \"320193\"\nsic = 3571\n\n\
[agent]\ntools = [\"tsmom-v1\"]\n";
const PREFIX: &str = "no bound one second after ";

fn session() -> NaiveDate {
    "2024-03-01".parse::<NaiveDate>().expect("a date")
}

fn load(created_at: DateTime<Utc>) -> Result<(), AgentError> {
    let store = Store::open_in_memory().expect("a store");
    let cfg: Config = parse(CONFIG).expect("the config parses");
    let empty = BTreeSet::new();
    load_inputs(
        &store,
        &cfg,
        "agent-0123456789abcdef",
        &empty,
        session(),
        created_at,
    )
    .map(|_| ())
}

fn answer(created_at: DateTime<Utc>) -> String {
    let store = Store::open_in_memory().expect("a store");
    let cfg = parse(TOOL_CONFIG).expect("the tool config parses");
    let (allocatable, view) = (BTreeSet::new(), MemoryView::new());
    let env = ToolEnv {
        store: &store,
        cfg: &cfg,
        view: &view,
        allocatable: &allocatable,
        session: session(),
        cut_at: "2024-03-01T21:00:00Z"
            .parse::<DateTime<Utc>>()
            .expect("an instant"),
        created_at,
    };
    let call = ToolCall::Features {
        symbol: Symbol::new("AAPL").expect("a symbol"),
        name: FeatureName::new("gpa").expect("a name"),
    };
    execute(&call, &env)
}

fn assert_refused(created_at: DateTime<Utc>) {
    match load(created_at) {
        Err(AgentError::Invalid(t)) => {
            assert!(t.starts_with(PREFIX), "text was {t:?}");
            assert_eq!(t, format!("{PREFIX}{created_at}"));
        }
        other => panic!("want Invalid, got {other:?}"),
    }
}

#[test]
fn load_inputs_refuses_the_maximum_instant() {
    // R-1104 (1), D-391
    assert_refused(DateTime::<Utc>::MAX_UTC);
}

#[test]
fn load_inputs_refuses_one_nanosecond_below_the_maximum() {
    // R-1104 (2): the bound is exact to the nanosecond.
    assert_refused(DateTime::<Utc>::MAX_UTC - TimeDelta::nanoseconds(1));
}

#[test]
fn load_inputs_accepts_one_second_below_the_maximum() {
    // R-1104 (3)
    let result = load(DateTime::<Utc>::MAX_UTC - TimeDelta::seconds(1));
    assert!(result.is_ok(), "got {result:?}");
}

#[test]
fn the_features_tool_answers_the_error_object_at_the_maximum() {
    // R-1105 (1), D-274: an object with the one key `error`.
    let created_at = DateTime::<Utc>::MAX_UTC;
    let value: Value = serde_json::from_str(&answer(created_at)).expect("the answer is JSON");
    let object = value.as_object().expect("an object");
    assert_eq!(object.keys().collect::<Vec<_>>(), ["error"]);
    let text = object["error"].as_str().expect("text");
    assert_eq!(text, format!("invalid input: {PREFIX}{created_at}"));
}

#[test]
fn the_features_tool_answers_an_empty_list_one_second_below_the_maximum() {
    // R-1105 (2)
    let created_at = DateTime::<Utc>::MAX_UTC - TimeDelta::seconds(1);
    assert_eq!(answer(created_at), "[]");
}
