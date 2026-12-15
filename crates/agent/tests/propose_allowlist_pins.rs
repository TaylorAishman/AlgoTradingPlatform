//! R-1034: the `strategies` section of the bundle that `propose` stores marks as `allocatable`
//! exactly the `agent.tools` entries that the allowlist of the run holds (D-343, D-127, S2-R27;
//! owner-scope card). The fragment is compared as text: keys in byte order, rows in id order.

mod common;

use common::{empty_view, session, Setup};
use pt_agent::run::{propose, verify_bundles};

const BOTH_FALSE: &str = r#""strategies":[{"allocatable":false,"id":"bh-volscaled-v1"},{"allocatable":false,"id":"tsmom-v1"}]"#;

/// Run `propose` with the allowlist on a fresh store and return the text of the one stored body.
fn stored_body(s: &Setup, allowlist: &[&str]) -> String {
    s.store
        .put_sessions(&[session()])
        .expect("the calendar is stored");
    let allowlist: Vec<String> = allowlist.iter().map(|id| id.to_string()).collect();
    propose(
        &s.store,
        &s.cfg,
        &s.client,
        &empty_view,
        &allowlist,
        session(),
        &s.clock,
    )
    .expect("propose");
    let rows = s.store.bundles(Some(&s.agent_id())).expect("bundles");
    assert_eq!(rows.len(), 1);
    String::from_utf8(rows[0].body.clone()).expect("a text body")
}

#[test]
fn one_allowlisted_tool_is_the_only_allocatable_row() {
    // R-1034 (1)
    let s = Setup::new();
    let body = stored_body(&s, &["tsmom-v1"]);
    let fragment = r#""strategies":[{"allocatable":false,"id":"bh-volscaled-v1"},{"allocatable":true,"id":"tsmom-v1"}]"#;
    assert!(body.contains(fragment), "{body}");
    assert_eq!(verify_bundles(&s.store, &s.cfg), Ok(Vec::new()));
}

#[test]
fn the_empty_allowlist_marks_both_rows_not_allocatable() {
    // R-1034 (2)
    let s = Setup::new();
    let body = stored_body(&s, &[]);
    assert!(body.contains(BOTH_FALSE), "{body}");
    assert!(!body.contains(r#""allocatable":true"#), "{body}");
    assert_eq!(verify_bundles(&s.store, &s.cfg), Ok(Vec::new()));
}

#[test]
fn an_allowlist_entry_outside_agent_tools_gets_no_row() {
    // R-1034 (3)
    let s = Setup::new();
    let mut allowed: Vec<String> = common::allowlist();
    allowed.push("sma10-v1".to_string());
    let allowed: Vec<&str> = allowed.iter().map(String::as_str).collect();
    let body = stored_body(&s, &allowed);
    let fragment = r#""strategies":[{"allocatable":true,"id":"bh-volscaled-v1"},{"allocatable":true,"id":"tsmom-v1"}]"#;
    assert!(body.contains(fragment), "{body}");
    assert!(!body.contains("sma10-v1"), "{body}");
    assert_eq!(verify_bundles(&s.store, &s.cfg), Ok(Vec::new()));
}

#[test]
fn the_default_allowlist_marks_both_rows_allocatable_after_both_seeds() {
    // R-1034 (3) without the outside entry: `common::allowlist()` holds both config tools.
    let s = Setup::new();
    s.store
        .put_sessions(&[session()])
        .expect("the calendar is stored");

    s.propose(&empty_view).expect("propose");

    assert_eq!(s.mock.requests().len(), 2);
    let rows = s.store.bundles(Some(&s.agent_id())).expect("bundles");
    assert_eq!(rows.len(), 1);
    let body = String::from_utf8(rows[0].body.clone()).expect("a text body");
    let fragment = r#""strategies":[{"allocatable":true,"id":"bh-volscaled-v1"},{"allocatable":true,"id":"tsmom-v1"}]"#;
    assert!(body.contains(fragment), "{body}");
    assert_eq!(verify_bundles(&s.store, &s.cfg), Ok(Vec::new()));
}
