//! R-894: `propose` loads the market view once, through the caller's loader, before it writes a
//! row or sends a request (D-185; Arch 6.6 "The market view").

mod common;

use std::cell::RefCell;

use chrono::{DateTime, Utc};
use common::{at, empty_view, Setup};
use pt_agent::error::AgentError;

#[test]
fn the_loader_is_called_once_with_the_created_at_of_the_stored_bundle() {
    let s = Setup::new();
    let seen: RefCell<Vec<DateTime<Utc>>> = RefCell::new(Vec::new());
    let loader = |created_at| {
        seen.borrow_mut().push(created_at);
        empty_view(created_at)
    };

    let report = s.propose(&loader).expect("propose");

    assert_eq!(report.outcomes.len(), 2);
    let bundles = s.store.bundles(None).expect("bundles");
    assert_eq!(bundles.len(), 1);
    assert_eq!(bundles[0].created_at, at("2024-03-01T22:30:00Z"));
    assert_eq!(*seen.borrow(), vec![bundles[0].created_at]);
}

#[test]
fn a_loader_error_is_returned_with_nothing_sent_or_written_and_the_next_call_succeeds() {
    let s = Setup::new();
    let id = s.agent_id();
    let failing = |_| Err(AgentError::Store("view".into()));

    let failed = s.propose(&failing).err();

    assert_eq!(failed, Some(AgentError::Store("view".into())));
    assert_eq!(s.mock.requests().len(), 0);
    assert_eq!(s.store.bundles(None).expect("bundles").len(), 0);
    assert_eq!(s.store.model_calls(&id).expect("calls").len(), 0);
    assert_eq!(s.store.proposals(&id).expect("proposals").len(), 0);

    let report = s.propose(&empty_view).expect("propose");

    assert_eq!(
        report.outcomes,
        vec![(1, "valid".to_string()), (2, "valid".to_string())]
    );
    assert_eq!(s.store.bundles(None).expect("bundles").len(), 1);
    assert_eq!(s.store.model_calls(&id).expect("calls").len(), 2);
    assert_eq!(s.store.proposals(&id).expect("proposals").len(), 2);
}
