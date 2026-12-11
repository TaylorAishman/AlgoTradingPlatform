//! R-724: `effective_allocation` returns the latest `valid` proposal of the
//! agent and seed with session on or before `asof`. Cards: D-125, D-157.

use chrono::{DateTime, NaiveDate, Utc};
use pt_store::agent::NewProposal;
use pt_store::db::Store;

fn date(s: &str) -> NaiveDate {
    NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap()
}

fn at(s: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(s).unwrap().with_timezone(&Utc)
}

fn put(store: &Store, agent: &str, session: &str, seed: i64, status: &str, alloc: &str) {
    let p = NewProposal {
        agent_id: agent,
        session: date(session),
        seed,
        bundle_sha256: "h1",
        status,
        reason: None,
        allocation_json: Some(alloc),
        allocatable_json: r#"["tsmom-v1"]"#,
        created_at: at("2024-03-01T21:05:00Z"),
    };
    assert!(store.put_proposal(&p).unwrap());
}

fn fixture() -> Store {
    let store = Store::open_in_memory().unwrap();
    put(&store, "agent-x", "2024-03-01", 1, "valid", "a-0301");
    put(&store, "agent-x", "2024-03-04", 1, "invalid", "a-0304");
    put(&store, "agent-x", "2024-03-05", 1, "valid", "a-0305");
    put(&store, "agent-x", "2024-03-05", 2, "valid", "b-0305");
    store
}

fn alloc_of(store: &Store, agent: &str, seed: i64, asof: &str) -> Option<(NaiveDate, i64, String)> {
    store
        .effective_allocation(agent, seed, date(asof))
        .unwrap()
        .map(|r| (r.session, r.seed, r.allocation_json.unwrap()))
}

#[test]
fn invalid_row_is_skipped_and_the_earlier_valid_row_is_returned() {
    let store = fixture();
    assert_eq!(
        alloc_of(&store, "agent-x", 1, "2024-03-04"),
        Some((date("2024-03-01"), 1, "a-0301".to_string()))
    );
}

#[test]
fn session_equal_to_asof_counts() {
    let store = fixture();
    assert_eq!(
        alloc_of(&store, "agent-x", 1, "2024-03-05"),
        Some((date("2024-03-05"), 1, "a-0305".to_string()))
    );
}

#[test]
fn asof_before_every_session_gives_none() {
    let store = fixture();
    assert_eq!(alloc_of(&store, "agent-x", 1, "2024-02-29"), None);
}

#[test]
fn another_agent_gives_none() {
    let store = fixture();
    assert_eq!(alloc_of(&store, "agent-y", 1, "2024-03-05"), None);
}

#[test]
fn seeds_are_independent() {
    let store = fixture();
    assert_eq!(
        alloc_of(&store, "agent-x", 2, "2024-03-05"),
        Some((date("2024-03-05"), 2, "b-0305".to_string()))
    );
    assert_eq!(alloc_of(&store, "agent-x", 2, "2024-03-04"), None);
    assert_eq!(alloc_of(&store, "agent-x", 3, "2024-03-05"), None);
}

#[test]
fn empty_store_gives_none() {
    let store = Store::open_in_memory().unwrap();
    assert_eq!(alloc_of(&store, "agent-x", 1, "2024-03-05"), None);
}

#[test]
fn error_status_rows_are_skipped_and_later_valid_row_wins() {
    let store = Store::open_in_memory().unwrap();
    put(&store, "agent-x", "2024-03-01", 1, "valid", "a-0301");
    put(&store, "agent-x", "2024-03-04", 1, "error", "a-0304");
    assert_eq!(
        alloc_of(&store, "agent-x", 1, "2024-03-06"),
        Some((date("2024-03-01"), 1, "a-0301".to_string()))
    );
    put(&store, "agent-x", "2024-03-05", 1, "valid", "a-0305");
    assert_eq!(
        alloc_of(&store, "agent-x", 1, "2024-03-06"),
        Some((date("2024-03-05"), 1, "a-0305".to_string()))
    );
}
