//! R-754: `propose` does not call the model, or the view loader, for a seed that has a stored
//! proposal (D-125); a seed that ended `error` is not retried.

mod common;

use std::cell::Cell;

use chrono::{DateTime, Utc};
use common::{at, session, Setup};
use pt_agent::error::AgentError;
use pt_agent::run::{propose, ProposeReport};
use pt_core::clock::FixedClock;
use pt_core::view::HistoryView;
use pt_store::agent::{NewBundle, NewProposal, ProposalRow};
use serde_json::json;

const VALID_60: &str = r#"{"allocation":{"tsmom-v1":"0.6"},"cash":"0.4"}"#;

fn reply(content: &str) -> String {
    json!({
        "choices": [{"message": {"role": "assistant", "content": content}}],
        "usage": {"prompt_tokens": 0, "completion_tokens": 0}
    })
    .to_string()
}

/// A loader that must not be called: it fails with a distinct message when it is.
fn forbidden_view(_created_at: DateTime<Utc>) -> Result<Box<dyn HistoryView>, AgentError> {
    Err(AgentError::Invalid(
        "the view loader was called".to_string(),
    ))
}

/// A second `propose` for the same session, one day of wall clock later, with `views`.
fn again(s: &Setup, views: &pt_agent::run::ViewLoader) -> Result<ProposeReport, AgentError> {
    let clock = FixedClock(at("2024-03-02T09:00:00Z"));
    propose(
        &s.store,
        &s.cfg,
        &s.client,
        views,
        &common::allowlist(),
        session(),
        &clock,
    )
}

fn proposals(s: &Setup) -> Vec<ProposalRow> {
    s.store.proposals(&s.agent_id()).expect("proposals")
}

fn assert_bundle_is_the_first_run(s: &Setup) {
    let bundles = s.store.bundles(Some(&s.agent_id())).expect("bundles");
    assert_eq!(bundles.len(), 1);
    assert_eq!(bundles[0].created_at, at("2024-03-01T22:30:00Z"));
}

#[test]
fn a_second_propose_sends_nothing_and_returns_the_stored_statuses() {
    let s = Setup::new();
    s.mock.script(&[&reply(VALID_60), &reply("buy SPY")]);
    let first = s.propose(&common::empty_view).expect("first propose");
    let stored = proposals(&s);
    let sent = s.mock.requests().len();
    assert_eq!(sent, 2);
    let calls = Cell::new(0);
    let counting = |_: DateTime<Utc>| {
        calls.set(calls.get() + 1);
        common::empty_view(at("2024-03-02T09:00:00Z"))
    };

    let second = again(&s, &counting).expect("second propose");

    assert_eq!(
        second.outcomes,
        vec![(1, "valid".to_string()), (2, "invalid".to_string())]
    );
    assert_eq!(second, first);
    assert_eq!(s.mock.requests().len(), sent);
    assert_eq!(proposals(&s), stored);
    assert_eq!(s.store.model_calls(&s.agent_id()).expect("calls").len(), 2);
    assert_bundle_is_the_first_run(&s);
    assert_eq!(calls.get(), 0);
}

#[test]
fn a_seed_that_ended_error_is_not_retried() {
    let s = Setup::new();
    // Seed 1 takes the valid reply; seed 2 takes a reply that is not JSON and ends `error`.
    s.mock.script(&[&reply(VALID_60), "not json"]);
    let first = s.propose(&common::empty_view).expect("first propose");
    assert_eq!(
        first.outcomes,
        vec![(1, "valid".to_string()), (2, "error".to_string())]
    );
    let stored = proposals(&s);
    let errored: Vec<i64> = stored
        .iter()
        .filter(|p| p.status == "error")
        .map(|p| p.seed)
        .collect();
    assert_eq!(errored, vec![2]);
    let sent = s.mock.requests().len();
    assert_eq!(sent, 2);
    s.mock.script(&[&reply(VALID_60), &reply(VALID_60)]);

    let second = again(&s, &forbidden_view).expect("second propose");

    assert_eq!(second, first);
    assert_eq!(s.mock.requests().len(), sent);
    assert_eq!(proposals(&s), stored);
    assert_bundle_is_the_first_run(&s);
}

/// The `seed` field of each request the mock received, oldest first.
fn sent_seeds(s: &Setup) -> Vec<i64> {
    let mut seeds = Vec::new();
    for body in s.mock.requests() {
        let parsed: serde_json::Value = serde_json::from_str(&body).expect("a JSON request");
        seeds.push(parsed["seed"].as_i64().expect("a seed"));
    }
    seeds
}

#[test]
fn a_partly_stored_session_sends_only_the_missing_seed_and_keeps_the_first_bundle() {
    // A first run in another store, whose bundle and seed 1 proposal are copied, gives a session
    // in which seed 1 is stored and seed 2 is not.
    let first = Setup::new();
    first.mock.script(&[&reply("buy SPY"), &reply(VALID_60)]);
    first.propose(&common::empty_view).expect("first propose");
    let id = first.agent_id();
    let first_bundles = first.store.bundles(Some(&id)).expect("bundles");
    assert_eq!(first_bundles.len(), 1);
    let bundle = &first_bundles[0];
    let seed_1: Vec<ProposalRow> = proposals(&first)
        .into_iter()
        .filter(|p| p.seed == 1)
        .collect();
    assert_eq!(seed_1.len(), 1);
    assert_eq!(seed_1[0].status, "invalid");

    let s = Setup::new();
    assert_eq!(s.agent_id(), id);
    s.store
        .put_bundle(&NewBundle {
            sha256: &bundle.sha256,
            agent_id: &bundle.agent_id,
            session: bundle.session,
            cut_at: bundle.cut_at,
            created_at: bundle.created_at,
            version: bundle.version,
            body: &bundle.body,
        })
        .expect("put bundle");
    s.store
        .put_proposal(&NewProposal {
            agent_id: &seed_1[0].agent_id,
            session: seed_1[0].session,
            seed: seed_1[0].seed,
            bundle_sha256: &seed_1[0].bundle_sha256,
            status: &seed_1[0].status,
            reason: seed_1[0].reason.as_deref(),
            allocation_json: seed_1[0].allocation_json.as_deref(),
            allocatable_json: &seed_1[0].allocatable_json,
            created_at: seed_1[0].created_at,
        })
        .expect("put proposal");
    // Both replies are valid: a seed 1 that were sent again would report `valid`.
    s.mock.script(&[&reply(VALID_60), &reply(VALID_60)]);
    let loaded_at: Cell<Option<DateTime<Utc>>> = Cell::new(None);
    let recording = |created_at: DateTime<Utc>| {
        loaded_at.set(Some(created_at));
        common::empty_view(created_at)
    };

    let second = again(&s, &recording).expect("second propose");

    assert_eq!(
        second.outcomes,
        vec![(1, "invalid".to_string()), (2, "valid".to_string())]
    );
    assert_eq!(sent_seeds(&s), vec![2]);
    assert_eq!(loaded_at.get(), Some(at("2024-03-01T22:30:00Z")));
    let stored = proposals(&s);
    assert_eq!(stored.len(), 2);
    assert_eq!(stored[0].seed, 1);
    assert_eq!(stored[0].status, "invalid");
    assert_eq!(stored[1].seed, 2);
    assert_eq!(stored[1].status, "valid");
    assert_eq!(s.store.bundles(Some(&id)).expect("bundles"), first_bundles);
    assert_bundle_is_the_first_run(&s);
}

#[test]
fn a_session_with_no_stored_proposal_still_calls_the_model_and_the_loader() {
    let s = Setup::new();
    s.mock.script(&[&reply(VALID_60), &reply(VALID_60)]);
    s.propose(&common::empty_view).expect("first propose");
    s.mock.script(&[&reply(VALID_60), &reply(VALID_60)]);
    let clock = FixedClock(at("2024-03-04T22:30:00Z"));

    let next = propose(
        &s.store,
        &s.cfg,
        &s.client,
        &forbidden_view,
        &common::allowlist(),
        "2024-03-04".parse().expect("a date"),
        &clock,
    );

    assert_eq!(
        next,
        Err(AgentError::Invalid(
            "the view loader was called".to_string()
        ))
    );
    assert_eq!(s.mock.requests().len(), 2);
    assert_eq!(proposals(&s).len(), 2);
}
