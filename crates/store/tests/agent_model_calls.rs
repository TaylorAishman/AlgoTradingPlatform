//! R-722: `log_model_call` stores one row per request; `model_calls` returns
//! them in id order with every field as logged; instants carry nine
//! fractional digits; `latency_ms` above `i64::MAX` is `StoreError::Invalid`;
//! a status outside the listed values is refused. Cards: S154-X08, D-191.

use chrono::{DateTime, NaiveDate, Utc};
use pt_store::agent::{ModelCallRow, NewModelCall};
use pt_store::db::Store;
use pt_store::error::StoreError;

fn date(s: &str) -> NaiveDate {
    NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap()
}

fn at(s: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(s).unwrap().with_timezone(&Utc)
}

fn call<'a>(turn: u32, status: &'a str, response: Option<&'a str>) -> NewModelCall<'a> {
    NewModelCall {
        agent_id: "agent-x",
        session: date("2024-03-01"),
        seed: 1,
        turn,
        bundle_sha256: "b1",
        prompt_sha256: "p1",
        request_json: r#"{"model":"m"}"#,
        response_json: response,
        status,
        prompt_tokens: 120,
        completion_tokens: 30,
        latency_ms: 250,
        created_at: at("2024-03-01T21:05:00Z"),
    }
}

#[test]
fn two_calls_are_returned_in_id_order_with_every_field_as_logged() {
    let store = Store::open_in_memory().unwrap();
    let first = call(0, "ok", Some(r#"{"choices":[]}"#));
    let mut second = call(1, "timeout", None);
    second.prompt_tokens = 0;
    second.completion_tokens = 0;
    second.latency_ms = 30_000;
    second.created_at = at("2024-03-01T21:05:31.250Z");
    store.log_model_call(&first).unwrap();
    store.log_model_call(&second).unwrap();
    let rows = store.model_calls("agent-x").unwrap();
    assert_eq!(rows.len(), 2);
    assert!(rows[0].id < rows[1].id);
    let want = vec![
        ModelCallRow {
            id: rows[0].id,
            agent_id: "agent-x".to_string(),
            session: date("2024-03-01"),
            seed: 1,
            turn: 0,
            bundle_sha256: "b1".to_string(),
            prompt_sha256: "p1".to_string(),
            request_json: r#"{"model":"m"}"#.to_string(),
            response_json: Some(r#"{"choices":[]}"#.to_string()),
            status: "ok".to_string(),
            prompt_tokens: 120,
            completion_tokens: 30,
            latency_ms: 250,
            created_at: at("2024-03-01T21:05:00Z"),
        },
        ModelCallRow {
            id: rows[1].id,
            agent_id: "agent-x".to_string(),
            session: date("2024-03-01"),
            seed: 1,
            turn: 1,
            bundle_sha256: "b1".to_string(),
            prompt_sha256: "p1".to_string(),
            request_json: r#"{"model":"m"}"#.to_string(),
            response_json: None,
            status: "timeout".to_string(),
            prompt_tokens: 0,
            completion_tokens: 0,
            latency_ms: 30_000,
            created_at: at("2024-03-01T21:05:31.250Z"),
        },
    ];
    assert_eq!(rows, want);
}

#[test]
fn model_calls_are_filtered_by_agent() {
    let store = Store::open_in_memory().unwrap();
    store.log_model_call(&call(0, "ok", Some("{}"))).unwrap();
    let mut other = call(0, "ok", Some("{}"));
    other.agent_id = "agent-y";
    store.log_model_call(&other).unwrap();
    assert_eq!(store.model_calls("agent-x").unwrap().len(), 1);
    assert!(store.model_calls("agent-z").unwrap().is_empty());
}

#[test]
fn created_at_is_stored_with_nine_fractional_digits_and_read_back() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("store.db");
    let store = Store::open(&path).unwrap();
    let mut c = call(0, "ok", Some("{}"));
    c.created_at = at("2024-03-01T21:05:00.5Z");
    store.log_model_call(&c).unwrap();
    let conn = rusqlite::Connection::open(&path).unwrap();
    let text: String = conn
        .query_row("SELECT created_at FROM model_calls", [], |r| r.get(0))
        .unwrap();
    assert_eq!(text, "2024-03-01T21:05:00.500000000Z");
    let rows = store.model_calls("agent-x").unwrap();
    assert_eq!(rows[0].created_at, at("2024-03-01T21:05:00.5Z"));
}

#[test]
fn latency_above_i64_max_is_invalid_and_stores_no_row() {
    let store = Store::open_in_memory().unwrap();
    let mut c = call(0, "ok", Some("{}"));
    c.latency_ms = u64::MAX;
    let err = store.log_model_call(&c).unwrap_err();
    assert!(matches!(err, StoreError::Invalid(_)), "got {err:?}");
    assert!(store.model_calls("agent-x").unwrap().is_empty());
}

#[test]
fn status_done_is_refused_and_stores_no_row() {
    let store = Store::open_in_memory().unwrap();
    assert!(store.log_model_call(&call(0, "done", Some("{}"))).is_err());
    assert!(store.model_calls("agent-x").unwrap().is_empty());
}
