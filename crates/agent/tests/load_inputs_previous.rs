//! R-973: `load_inputs` takes `previous_allocation` only from a proposal stored before the
//! `created_at` of the bundle plus one second (D-285, S65-F03; Arch 6.9 "`BundleInputs`, filled",
//! row `previous_allocation`).

use std::collections::BTreeSet;

use chrono::{DateTime, NaiveDate, Utc};
use pt_agent::bundle::{build, BundleInputs};
use pt_agent::proposal::{from_json, Allocation};
use pt_agent::store_view::load_inputs;
use pt_config::config::parse;
use pt_store::agent::NewProposal;
use pt_store::db::Store;

const CONFIG: &str =
    "[[universe]]\nsymbol = \"SPY\"\nasset_class = \"equity\"\nshortable = true\n\n\
[agent]\ntools = [\"tsmom-v1\"]\n\n[model]\nseeds = [7, 8]\n";
const AGENT_ID: &str = "agent-0123456789abcdef";
const OTHER_AGENT: &str = "agent-ffffffffffffffff";
const A: &str = r#"{"allocation":{"tsmom-v1":"0.6"},"cash":"0.4"}"#;
const B: &str = r#"{"allocation":{"tsmom-v1":"0.1"},"cash":"0.9"}"#;

fn at(text: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(text)
        .expect("an instant")
        .with_timezone(&Utc)
}

fn day(text: &str) -> NaiveDate {
    text.parse().expect("a date")
}

fn store() -> Store {
    let store = Store::open_in_memory().expect("a store");
    store
        .put_sessions(&[day("2024-02-28"), day("2024-02-29"), day("2024-03-01")])
        .expect("sessions stored");
    store
}

fn put(store: &Store, agent: &str, seed: i64, session: &str, json: &str, created: &str) {
    let stored = store
        .put_proposal(&NewProposal {
            agent_id: agent,
            session: day(session),
            seed,
            bundle_sha256: "b",
            status: "valid",
            reason: None,
            allocation_json: Some(json),
            allocatable_json: "[]",
            created_at: at(created),
        })
        .expect("proposal stored");
    assert!(stored, "the row {agent} {seed} {session} is new");
}

fn load(store: &Store) -> BundleInputs {
    let allocatable: BTreeSet<String> = BTreeSet::new();
    load_inputs(
        store,
        &parse(CONFIG).expect("the config parses"),
        AGENT_ID,
        &allocatable,
        day("2024-03-01"),
        at("2024-03-01T22:30:00Z"),
    )
    .expect("load_inputs succeeds")
}

fn previous(store: &Store) -> Option<Allocation> {
    load(store).previous_allocation
}

fn expected(json: &str) -> Option<Allocation> {
    Some(from_json(json).expect("a stored allocation"))
}

#[test]
fn a_row_created_one_second_after_the_bundle_is_not_read() {
    // R-973 (1): created at the bound, 22:30:01Z.
    let store = store();
    put(&store, AGENT_ID, 7, "2024-02-29", A, "2024-03-01T22:30:01Z");
    assert_eq!(previous(&store), None);
}

#[test]
fn a_row_created_one_nanosecond_before_the_bound_is_read() {
    // R-973 (2): 22:30:00.999999999Z is before the bound.
    let store = store();
    put(
        &store,
        AGENT_ID,
        7,
        "2024-02-29",
        A,
        "2024-03-01T22:30:00.999999999Z",
    );
    assert_eq!(previous(&store), expected(A));
}

#[test]
fn a_later_stored_row_of_the_latest_session_is_skipped_for_the_earlier_one() {
    // R-973 (3): the row of 02-29 stored 03-02 is not read; the row of 02-28 is.
    let store = store();
    put(&store, AGENT_ID, 7, "2024-02-28", A, "2024-02-28T22:30:00Z");
    put(&store, AGENT_ID, 7, "2024-02-29", B, "2024-03-02T10:00:00Z");
    assert_eq!(previous(&store), expected(A));
}

#[test]
fn a_row_of_the_latest_session_stored_in_time_is_read() {
    // R-973 (4): the row of 02-29 created 02-29T22:30:00Z wins over the row of 02-28.
    let store = store();
    put(&store, AGENT_ID, 7, "2024-02-28", A, "2024-02-28T22:30:00Z");
    put(&store, AGENT_ID, 7, "2024-02-29", B, "2024-02-29T22:30:00Z");
    assert_eq!(previous(&store), expected(B));
}

#[test]
fn a_rebuild_after_a_later_stored_row_gives_the_same_inputs_and_text() {
    // R-973 (5): storing the row of 02-29 (created 03-02) changes neither the value nor the text.
    let store = store();
    put(&store, AGENT_ID, 7, "2024-02-28", A, "2024-02-28T22:30:00Z");
    let before = load(&store);
    put(&store, AGENT_ID, 7, "2024-02-29", B, "2024-03-02T10:00:00Z");
    let after = load(&store);
    assert_eq!(after.previous_allocation, before.previous_allocation);
    assert_eq!(before.previous_allocation, expected(A));
    assert_eq!(build(&after, 1_000_000), build(&before, 1_000_000));
}

#[test]
fn only_the_primary_seed_of_the_agent_is_read() {
    // R-973 (6): seed 8 of the agent and seed 7 of another agent are not read.
    let store = store();
    put(&store, AGENT_ID, 8, "2024-02-29", B, "2024-02-29T22:30:00Z");
    put(
        &store,
        OTHER_AGENT,
        7,
        "2024-02-29",
        B,
        "2024-02-29T22:30:00Z",
    );
    assert_eq!(previous(&store), None);
}
