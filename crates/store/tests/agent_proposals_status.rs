//! R-913: `put_proposal` refuses a status outside `valid`, `invalid`, `error`
//! with `StoreError::Sql` and stores no row. Cards: D-200, D-171.

use chrono::{DateTime, NaiveDate, Utc};
use pt_store::agent::NewProposal;
use pt_store::db::Store;
use pt_store::error::StoreError;

fn proposal(status: &str) -> NewProposal<'_> {
    NewProposal {
        agent_id: "agent-x",
        session: NaiveDate::parse_from_str("2024-03-01", "%Y-%m-%d").unwrap(),
        seed: 1,
        bundle_sha256: "h1",
        status,
        reason: None,
        allocation_json: None,
        allocatable_json: r#"["tsmom-v1"]"#,
        created_at: DateTime::parse_from_rfc3339("2024-03-01T21:05:00Z")
            .unwrap()
            .with_timezone(&Utc),
    }
}

#[test]
fn statuses_outside_the_list_are_refused_and_store_no_row() {
    let store = Store::open_in_memory().unwrap();
    // `ok`: not in the list; ``: empty; `VALID`: the list is case-sensitive.
    for status in ["ok", "", "VALID"] {
        let got = store.put_proposal(&proposal(status));
        assert!(
            matches!(got, Err(StoreError::Sql(_))),
            "status {status:?} gave {got:?}"
        );
    }
    assert!(store.proposals("agent-x").unwrap().is_empty());
}

#[test]
fn a_refused_put_leaves_the_key_free_for_a_valid_put() {
    let store = Store::open_in_memory().unwrap();
    assert!(matches!(
        store.put_proposal(&proposal("ok")),
        Err(StoreError::Sql(_))
    ));
    assert!(store.put_proposal(&proposal("valid")).unwrap());
    let rows = store.proposals("agent-x").unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].status, "valid");
}
