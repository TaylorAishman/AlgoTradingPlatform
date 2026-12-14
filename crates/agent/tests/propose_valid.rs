//! R-751: `propose` stores one bundle, one model call and one proposal per seed when the model
//! answers a valid allocation (D-125, D-129, S2-C18; Arch 6.6, 6.9).

mod common;

use std::collections::BTreeSet;

use common::{allowlist, at, empty_view, session, Setup};
use pt_agent::bundle::{build, sha256_hex, BUNDLE_VERSION};
use pt_agent::prompt::{initial_messages, SYSTEM_PROMPT};
use pt_agent::store_view::load_inputs;
use pt_model::wire::Role;
use serde_json::Value;

fn allocatable() -> BTreeSet<String> {
    allowlist().into_iter().collect()
}

const CASH: &str = r#"{"allocation":{"bh-volscaled-v1":"0","tsmom-v1":"0"},"cash":"1"}"#;

#[test]
fn two_seeds_with_a_valid_reply_store_one_bundle_two_calls_two_proposals() {
    let s = Setup::new();
    let id = s.agent_id();
    let created = at("2024-03-01T22:30:00Z");

    let report = s.propose(&empty_view).expect("propose");

    assert_eq!(report.agent_id, id);
    assert_eq!(report.session, session());
    assert_eq!(
        report.outcomes,
        vec![(1, "valid".to_string()), (2, "valid".to_string())]
    );

    let inputs =
        load_inputs(&s.store, &s.cfg, &id, &allocatable(), session(), created).expect("inputs");
    let body = build(&inputs, 60_000);
    let hash = sha256_hex(&body);
    let bundles = s.store.bundles(None).expect("bundles");
    assert_eq!(bundles.len(), 1);
    assert_eq!(bundles[0].sha256, hash);
    assert_eq!(bundles[0].agent_id, id);
    assert_eq!(bundles[0].session, session());
    assert_eq!(bundles[0].cut_at, at("2024-03-01T21:00:00Z"));
    assert_eq!(bundles[0].created_at, created);
    assert_eq!(bundles[0].version, BUNDLE_VERSION);
    assert_eq!(bundles[0].body, body.as_bytes());

    let requests = s.mock.requests();
    assert_eq!(requests.len(), 2);
    let calls = s.store.model_calls(&id).expect("calls");
    assert_eq!(calls.len(), 2);
    let messages = initial_messages(&body, &allocatable());
    for (i, call) in calls.iter().enumerate() {
        let seed = i64::try_from(i).expect("an index") + 1;
        assert_eq!(call.agent_id, id);
        assert_eq!(call.session, session());
        assert_eq!(call.seed, seed);
        assert_eq!(call.turn, 0);
        assert_eq!(call.status, "ok");
        assert_eq!(call.bundle_sha256, hash);
        assert_eq!(call.prompt_sha256, sha256_hex(SYSTEM_PROMPT));
        assert_eq!(call.prompt_tokens, 0);
        assert_eq!(call.completion_tokens, 0);
        assert_eq!(call.request_json, requests[i]);
        let reply: Value =
            serde_json::from_str(call.response_json.as_deref().expect("a reply")).expect("json");
        assert_eq!(
            reply["choices"][0]["message"]["content"],
            r#"{"allocation":{},"cash":"1"}"#
        );

        let request: Value = serde_json::from_str(&requests[i]).expect("json");
        assert_eq!(request["seed"], seed);
        assert_eq!(request["temperature"].to_string(), "0.7");
        assert_eq!(request["model"], "m");
        assert_eq!(request["max_tokens"], 512);
        assert_eq!(request["stream"], false);
        let sent = request["messages"].as_array().expect("messages");
        assert_eq!(sent.len(), 2);
        assert_eq!(messages[0].role, Role::System);
        assert_eq!(sent[0]["role"], "system");
        assert_eq!(sent[0]["content"], SYSTEM_PROMPT);
        assert_eq!(sent[1]["role"], "user");
        assert_eq!(
            sent[1]["content"],
            messages[1].content.as_deref().expect("text")
        );
    }

    let proposals = s.store.proposals(&id).expect("proposals");
    assert_eq!(proposals.len(), 2);
    for (i, p) in proposals.iter().enumerate() {
        assert_eq!(p.agent_id, id);
        assert_eq!(p.session, session());
        assert_eq!(p.seed, i64::try_from(i).expect("an index") + 1);
        assert_eq!(p.bundle_sha256, hash);
        assert_eq!(p.status, "valid");
        assert_eq!(p.reason, None);
        assert_eq!(p.allocation_json.as_deref(), Some(CASH));
        assert_eq!(p.allocatable_json, r#"["bh-volscaled-v1","tsmom-v1"]"#);
    }
}
