//! R-1031: `propose` sends the stored bundle of the session, byte for byte and under its stored
//! hash, to every seed without a stored proposal, and writes no further bundle row (D-341, D-129,
//! D-125; `decisions.md` Q-R45).

mod common;

use std::cell::RefCell;
use std::collections::BTreeSet;

use chrono::{DateTime, Utc};
use common::{at, session, Setup};
use pt_agent::bundle::sha256_hex;
use pt_agent::error::AgentError;
use pt_agent::prompt::initial_messages;
use pt_agent::run::{propose, ProposeReport};
use pt_core::clock::FixedClock;
use pt_store::agent::{BundleRow, NewBundle, NewProposal, ProposalRow};
use pt_store::pit::{NewRecord, RecordKind};
use serde_json::{json, Value};

const VALID_60: &str = r#"{"allocation":{"tsmom-v1":"0.6"},"cash":"0.4"}"#;
const BH_ONLY: &str = r#"{"allocation":{"bh-volscaled-v1":"1"},"cash":"0"}"#;
const BOTH: [&str; 2] = ["tsmom-v1", "bh-volscaled-v1"];
const BOTH_JSON: &str = r#"["bh-volscaled-v1","tsmom-v1"]"#;
const FIRST: &str = r#""created_at":"2024-03-01T22:30:00Z""#;
const EARLIER: &str = r#""created_at":"2024-03-01T22:00:00Z""#;

fn reply(content: &str) -> String {
    json!({
        "choices": [{"message": {"role": "assistant", "content": content}}],
        "usage": {"prompt_tokens": 0, "completion_tokens": 0}
    })
    .to_string()
}

fn list(ids: &[&str]) -> Vec<String> {
    ids.iter().map(|id| id.to_string()).collect()
}

/// The first fixture: `propose` with `allowlist`, `buy SPY` for seed 1 and `VALID_60` for seed 2.
/// Returns its one bundle row `B` and its seed 1 proposal.
fn first_run(allowlist: &[&str]) -> (BundleRow, ProposalRow) {
    let s = Setup::new();
    s.mock.script(&[&reply("buy SPY"), &reply(VALID_60)]);
    let (store, cfg, client) = (&s.store, &s.cfg, &s.client);
    let result = if list(allowlist) == common::allowlist() {
        s.propose(&common::empty_view)
    } else {
        let views = &common::empty_view;
        propose(
            store,
            cfg,
            client,
            views,
            &list(allowlist),
            session(),
            &s.clock,
        )
    };
    result.expect("first propose");
    let mut bundles = stored_bundles(&s);
    assert_eq!(bundles.len(), 1);
    let seed_1 = s.store.proposals(&s.agent_id()).expect("rows").remove(0);
    assert_eq!((seed_1.seed, seed_1.status.as_str()), (1, "invalid"));
    (bundles.remove(0), seed_1)
}

fn put_bundle(s: &Setup, b: &BundleRow) {
    s.store
        .put_bundle(&NewBundle {
            sha256: &b.sha256,
            agent_id: &b.agent_id,
            session: b.session,
            cut_at: b.cut_at,
            created_at: b.created_at,
            version: b.version,
            body: &b.body,
        })
        .expect("put bundle");
}

/// The second fixture of a part-stored session: `B`, the seed 1 proposal and the record.
fn part_stored(b: &BundleRow, p: &ProposalRow) -> Setup {
    let s = bundle_only(b);
    s.store
        .put_proposal(&NewProposal {
            agent_id: &p.agent_id,
            session: p.session,
            seed: p.seed,
            bundle_sha256: &p.bundle_sha256,
            status: &p.status,
            reason: p.reason.as_deref(),
            allocation_json: p.allocation_json.as_deref(),
            allocatable_json: &p.allocatable_json,
            created_at: p.created_at,
        })
        .expect("put proposal");
    s
}

/// A second fixture holding `B` and the record, and no proposal.
fn bundle_only(b: &BundleRow) -> Setup {
    let s = Setup::new();
    assert_eq!(s.agent_id(), b.agent_id);
    put_bundle(&s, b);
    let fields = [("value".to_string(), "1".to_string())].into();
    let record = NewRecord {
        source: "fred".into(),
        kind: RecordKind::Observation,
        external_id: "a".into(),
        entity: "DGS10".into(),
        published_at: None,
        received_at: at("2024-02-29T12:00:00Z"),
        payload_sha256: "p".into(),
        fields,
    };
    s.store.put_records(&[record]).expect("put record");
    s
}

/// A row beside `b`: its body with `from` replaced by `to`, stored under the hash of that text.
fn variant(b: &BundleRow, from: &str, to: &str, created_at: DateTime<Utc>) -> BundleRow {
    let text = String::from_utf8(b.body.clone()).expect("utf-8 body");
    assert!(text.contains(from), "the body holds {from}");
    let text = text.replacen(from, to, 1);
    let sha256 = sha256_hex(&text);
    let body = text.into_bytes();
    BundleRow {
        sha256,
        created_at,
        body,
        ..b.clone()
    }
}

type Run = (Result<ProposeReport, AgentError>, Vec<DateTime<Utc>>);

/// The second run: 2024-03-01 with `allowlist`, a clock a day later and a recording view loader.
fn second_run(s: &Setup, allowlist: &[&str]) -> Run {
    let loaded = RefCell::new(Vec::new());
    let views = |created_at: DateTime<Utc>| {
        loaded.borrow_mut().push(created_at);
        common::empty_view(created_at)
    };
    let clock = FixedClock(at("2024-03-02T09:00:00Z"));
    let (store, cfg, client) = (&s.store, &s.cfg, &s.client);
    let result = propose(
        store,
        cfg,
        client,
        &views,
        &list(allowlist),
        session(),
        &clock,
    );
    (result, loaded.into_inner())
}

/// The user message of a bundle row sent with the allocatable set `ids`.
fn user_message(b: &BundleRow, ids: &[&str]) -> String {
    let text = String::from_utf8(b.body.clone()).expect("utf-8 body");
    let set: BTreeSet<String> = ids.iter().map(|id| id.to_string()).collect();
    initial_messages(&text, &set)[1]
        .content
        .clone()
        .expect("user text")
}

/// The `seed` and the user message of each request the mock received, oldest first.
fn requests(s: &Setup) -> Vec<(i64, String)> {
    let parse = |body: &String| {
        let v: Value = serde_json::from_str(body).expect("a JSON request");
        let user = v["messages"][1]["content"].as_str().expect("user text");
        (v["seed"].as_i64().expect("a seed"), user.to_string())
    };
    s.mock.requests().iter().map(parse).collect()
}

fn stored_bundles(s: &Setup) -> Vec<BundleRow> {
    s.store.bundles(Some(&s.agent_id())).expect("bundles")
}

/// The `bundle_sha256` of the `proposals` rows and of the `model_calls` rows.
fn hashes(s: &Setup) -> (Vec<String>, Vec<String>) {
    let id = s.agent_id();
    let proposals = s.store.proposals(&id).expect("proposals");
    let calls = s.store.model_calls(&id).expect("calls");
    (
        proposals.into_iter().map(|p| p.bundle_sha256).collect(),
        calls.into_iter().map(|c| c.bundle_sha256).collect(),
    )
}

fn outcomes(report: Result<ProposeReport, AgentError>) -> Vec<(i64, String)> {
    report.expect("second propose").outcomes
}

fn expected(pairs: &[(i64, &str)]) -> Vec<(i64, String)> {
    pairs.iter().map(|(n, st)| (*n, st.to_string())).collect()
}

#[test]
fn the_missing_seed_gets_the_stored_body_and_hash_and_no_second_row_is_written() {
    // R-1031 (1): a changed store (the record) does not change the bundle sent.
    let (b, seed_1) = first_run(&BOTH);
    let s = part_stored(&b, &seed_1);
    s.mock.script(&[&reply(VALID_60)]);

    let (result, loaded) = second_run(&s, &BOTH);

    assert_eq!(outcomes(result), expected(&[(1, "invalid"), (2, "valid")]));
    assert_eq!(requests(&s), vec![(2, user_message(&b, &BOTH))]);
    assert_eq!(stored_bundles(&s), vec![b.clone()]);
    assert_eq!(hashes(&s).0[1], b.sha256);
    assert_eq!(hashes(&s).1, vec![b.sha256.clone()]);
    assert_eq!(loaded, vec![b.created_at]);
}

#[test]
fn a_narrowed_allowlist_does_not_change_the_allocatable_set_of_the_stored_bundle() {
    // R-1031 (2): the set is read from the stored flags, not from the allowlist of the run.
    let (b, seed_1) = first_run(&BOTH);
    let s = part_stored(&b, &seed_1);
    s.mock.script(&[&reply(BH_ONLY)]);

    let (result, _) = second_run(&s, &["tsmom-v1"]);

    assert_eq!(outcomes(result), expected(&[(1, "invalid"), (2, "valid")]));
    let rows = s.store.proposals(&b.agent_id).expect("proposals");
    assert_eq!(rows[1].allocatable_json, BOTH_JSON);
    assert_eq!(stored_bundles(&s), vec![b]);
}

#[test]
fn a_widened_allowlist_does_not_add_a_tool_the_stored_bundle_did_not_allow() {
    // R-1031 (3): the stored flags allow only `tsmom-v1`.
    let (b, seed_1) = first_run(&["tsmom-v1"]);
    let s = part_stored(&b, &seed_1);
    s.mock.script(&[&reply(BH_ONLY)]);

    let (result, _) = second_run(&s, &BOTH);

    assert_eq!(
        outcomes(result),
        expected(&[(1, "invalid"), (2, "invalid")])
    );
    let rows = s.store.proposals(&b.agent_id).expect("proposals");
    assert_eq!(rows[1].reason.as_deref(), Some("unknown_strategy"));
    assert_eq!(rows[1].allocatable_json, r#"["tsmom-v1"]"#);
    assert_eq!(stored_bundles(&s), vec![b]);
}

#[test]
fn a_stored_bundle_without_a_proposal_is_sent_to_every_seed() {
    // R-1031 (4): the rule follows the stored bundle, not the stored proposals.
    let (b, _) = first_run(&BOTH);
    let s = bundle_only(&b);
    s.mock.script(&[&reply(VALID_60), &reply(VALID_60)]);

    let (result, _) = second_run(&s, &BOTH);

    assert_eq!(outcomes(result), expected(&[(1, "valid"), (2, "valid")]));
    let user = user_message(&b, &BOTH);
    assert_eq!(requests(&s), vec![(1, user.clone()), (2, user)]);
    assert_eq!(stored_bundles(&s), vec![b.clone()]);
    assert_eq!(hashes(&s).0, vec![b.sha256.clone(), b.sha256]);
}

#[test]
fn of_two_rows_the_earliest_created_at_is_the_stored_bundle() {
    // R-1031 (5)
    let (b, seed_1) = first_run(&BOTH);
    let b0 = variant(&b, FIRST, EARLIER, at("2024-03-01T22:00:00Z"));
    let s = part_stored(&b, &seed_1);
    put_bundle(&s, &b0);
    s.mock.script(&[&reply(VALID_60)]);

    let (result, loaded) = second_run(&s, &BOTH);

    result.expect("second propose");
    assert_eq!(loaded, vec![at("2024-03-01T22:00:00Z")]);
    assert_eq!(requests(&s), vec![(2, user_message(&b0, &BOTH))]);
    assert_eq!(hashes(&s).0[1], b0.sha256);
    assert_eq!(hashes(&s).1, vec![b0.sha256.clone()]);
    let mut both = vec![b, b0];
    both.sort_by(|x, y| x.sha256.cmp(&y.sha256));
    assert_eq!(stored_bundles(&s), both);
}

#[test]
fn of_two_rows_of_one_created_at_the_lowest_sha256_is_the_stored_bundle() {
    // R-1031 (6)
    let (b, seed_1) = first_run(&BOTH);
    let b1 = variant(&b, r#""truncated":0"#, r#""truncated":1"#, b.created_at);
    let s = part_stored(&b, &seed_1);
    put_bundle(&s, &b1);
    s.mock.script(&[&reply(VALID_60)]);
    let lower = if b.sha256 < b1.sha256 { &b } else { &b1 };

    let (result, _) = second_run(&s, &BOTH);

    result.expect("second propose");
    assert_eq!(requests(&s), vec![(2, user_message(lower, &BOTH))]);
    assert_eq!(hashes(&s).0[1], lower.sha256);
    assert_eq!(stored_bundles(&s).len(), 2);
}

#[test]
fn a_stored_body_that_cannot_be_read_is_refused_before_any_request() {
    // R-1031 (7): negative case; nothing is sent, loaded or written.
    let (b, _) = first_run(&BOTH);
    let s = Setup::new();
    let sha256 = sha256_hex("not json");
    let bad = BundleRow {
        sha256,
        body: b"not json".to_vec(),
        ..b
    };
    put_bundle(&s, &bad);

    let (result, loaded) = second_run(&s, &BOTH);

    assert!(matches!(result, Err(AgentError::Invalid(_))), "{result:?}");
    assert!(loaded.is_empty());
    assert!(s.mock.requests().is_empty());
    assert_eq!(hashes(&s), (Vec::new(), Vec::new()));
    assert_eq!(stored_bundles(&s), vec![bad]);
}
