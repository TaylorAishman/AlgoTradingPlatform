//! R-723: `put_proposal` stores one row per agent, session and seed;
//! `proposals` lists them by session then seed; instants are stored with
//! nine fractional digits. Cards: D-157, D-191.

use chrono::{DateTime, NaiveDate, Utc};
use pt_store::agent::{NewProposal, ProposalRow};
use pt_store::db::Store;

fn date(s: &str) -> NaiveDate {
    NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap()
}

fn at(s: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(s).unwrap().with_timezone(&Utc)
}

fn proposal<'a>(agent: &'a str, session: &str, seed: i64, status: &'a str) -> NewProposal<'a> {
    NewProposal {
        agent_id: agent,
        session: date(session),
        seed,
        bundle_sha256: "h1",
        status,
        reason: None,
        allocation_json: Some(r#"{"allocation":{},"cash":"1"}"#),
        allocatable_json: r#"["tsmom-v1"]"#,
        created_at: at("2024-03-01T21:05:00Z"),
    }
}

#[test]
fn second_put_for_the_same_key_returns_false_and_keeps_the_first_row() {
    let store = Store::open_in_memory().unwrap();
    assert!(store
        .put_proposal(&proposal("agent-x", "2024-03-01", 1, "valid"))
        .unwrap());
    let mut second = proposal("agent-x", "2024-03-01", 1, "invalid");
    second.reason = Some("not_json");
    assert!(!store.put_proposal(&second).unwrap());
    let rows = store.proposals("agent-x").unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].status, "valid");
    assert_eq!(rows[0].reason, None);
}

#[test]
fn row_carries_every_column_as_put() {
    let store = Store::open_in_memory().unwrap();
    let mut p = proposal("agent-x", "2024-03-01", 7, "error");
    p.reason = Some("http_500");
    p.allocation_json = None;
    assert!(store.put_proposal(&p).unwrap());
    let rows = store.proposals("agent-x").unwrap();
    assert_eq!(rows.len(), 1);
    let want = ProposalRow {
        id: rows[0].id,
        agent_id: "agent-x".to_string(),
        session: date("2024-03-01"),
        seed: 7,
        bundle_sha256: "h1".to_string(),
        status: "error".to_string(),
        reason: Some("http_500".to_string()),
        allocation_json: None,
        allocatable_json: r#"["tsmom-v1"]"#.to_string(),
        created_at: at("2024-03-01T21:05:00Z"),
    };
    assert_eq!(rows[0], want);
}

#[test]
fn proposals_are_ordered_by_session_then_seed_and_filtered_by_agent() {
    let store = Store::open_in_memory().unwrap();
    for (agent, session, seed) in [
        ("agent-x", "2024-03-05", 1),
        ("agent-x", "2024-03-01", 2),
        ("agent-y", "2024-03-02", 1),
        ("agent-x", "2024-03-04", 1),
        ("agent-x", "2024-03-01", 1),
    ] {
        assert!(store
            .put_proposal(&proposal(agent, session, seed, "valid"))
            .unwrap());
    }
    let got: Vec<(NaiveDate, i64)> = store
        .proposals("agent-x")
        .unwrap()
        .iter()
        .map(|r| (r.session, r.seed))
        .collect();
    assert_eq!(
        got,
        vec![
            (date("2024-03-01"), 1),
            (date("2024-03-01"), 2),
            (date("2024-03-04"), 1),
            (date("2024-03-05"), 1),
        ]
    );
    assert!(store.proposals("agent-z").unwrap().is_empty());
}

#[test]
fn created_at_is_stored_with_nine_fractional_digits() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("store.db");
    let store = Store::open(&path).unwrap();
    assert!(store
        .put_proposal(&proposal("agent-x", "2024-03-01", 1, "valid"))
        .unwrap());
    let conn = rusqlite::Connection::open(&path).unwrap();
    let text: String = conn
        .query_row("SELECT created_at FROM proposals", [], |r| r.get(0))
        .unwrap();
    assert_eq!(text, "2024-03-01T21:05:00.000000000Z");
}

#[test]
fn status_ok_is_refused_and_stores_no_row() {
    let store = Store::open_in_memory().unwrap();
    assert!(store
        .put_proposal(&proposal("agent-x", "2024-03-01", 1, "ok"))
        .is_err());
    assert!(store.proposals("agent-x").unwrap().is_empty());
}
