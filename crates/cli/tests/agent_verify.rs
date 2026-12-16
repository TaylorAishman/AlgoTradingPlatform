//! R-860 (D-153, D-343): `trader agent verify` reports the stored bundles whose body differs from
//! its rebuild, one hash per line after the counts.

mod common;

use common::agent::{setup, AgentEnv};
use common::{stderr, stdout};
use pt_agent::bundle::sha256_hex;
use pt_store::agent::{BundleRow, NewBundle};
use pt_store::db::Store;

/// Runs `propose` for 2024-03-01 and returns the stored bundle row.
fn proposed(e: &AgentEnv) -> BundleRow {
    let out = e.trader(&["agent", "propose", "--session", "2024-03-01"]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    let mut rows = Store::open(&e.db).unwrap().bundles(None).unwrap();
    assert_eq!(rows.len(), 1);
    rows.remove(0)
}

/// Stores a copy of `row` with the body `body` under the SHA-256 of that body, for `agent_id`.
fn put_copy(e: &AgentEnv, row: &BundleRow, agent_id: &str, body: &str) -> String {
    let sha = sha256_hex(body);
    let stored = Store::open(&e.db)
        .unwrap()
        .put_bundle(&NewBundle {
            sha256: &sha,
            agent_id,
            session: row.session,
            cut_at: row.cut_at,
            created_at: row.created_at,
            version: row.version,
            body: body.as_bytes(),
        })
        .unwrap();
    assert!(stored);
    sha
}

#[test]
fn verify_after_propose_prints_one_bundle_and_no_mismatch() {
    // R-860: after R-859 the line is `bundles=1 mismatches=0`, exit 0.
    let e = setup("dry_run", true, None);
    proposed(&e);
    let out = e.trader(&["agent", "verify"]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert_eq!(stdout(&out), "bundles=1 mismatches=0\n");
}

#[test]
fn verify_lists_the_hash_of_a_bundle_whose_body_changed_and_exits_one() {
    // R-860: a second connection inserts a row with a changed body: `bundles=2 mismatches=1`,
    // the hash on the next line, exit 1.
    let e = setup("dry_run", true, None);
    let row = proposed(&e);
    let body = format!("{} ", String::from_utf8(row.body.clone()).unwrap());
    let sha = put_copy(&e, &row, &row.agent_id, &body);
    let out = e.trader(&["agent", "verify"]);
    assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
    assert_eq!(stdout(&out), format!("bundles=2 mismatches=1\n{sha}\n"));
}

#[test]
fn verify_counts_a_body_that_is_not_json_as_a_mismatch() {
    // R-860 with D-343: a body that cannot be read is listed by its hash, and the intact
    // bundle is not.
    let e = setup("dry_run", true, None);
    let row = proposed(&e);
    let sha = put_copy(&e, &row, &row.agent_id, "not json");
    let out = e.trader(&["agent", "verify"]);
    assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
    assert_eq!(stdout(&out), format!("bundles=2 mismatches=1\n{sha}\n"));
}

#[test]
fn verify_ignores_a_bundle_of_another_agent_id() {
    // R-860 with D-343: only the rows of the current agent ID are read.
    let e = setup("dry_run", true, None);
    let row = proposed(&e);
    put_copy(&e, &row, "agent-0000000000000000", "not json");
    let out = e.trader(&["agent", "verify"]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert_eq!(stdout(&out), "bundles=1 mismatches=0\n");
}

#[test]
fn verify_on_a_store_without_bundles_prints_zero_and_exits_zero() {
    // R-860: no stored bundle, no mismatch.
    let e = setup("dry_run", true, None);
    let out = e.trader(&["agent", "verify"]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert_eq!(stdout(&out), "bundles=0 mismatches=0\n");
}
