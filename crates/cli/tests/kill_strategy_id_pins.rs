//! R-1039 (D-345, D-140): `cancel-open` and `flatten` accept every `strategy.id`.
//! `run` still refuses an ID outside the registry (R-764), and the kill switch
//! works after that refusal. Digest items: `pt_strategy::registry::IDS`.

mod common;

use common::live::{env, posts, run, Env};
use common::{stderr, stdout};

const IDS: [&str; 3] = ["nope", "agent-0000000000000000", "sma10-v1"];

fn set_id(e: &Env, id: &str) {
    let text = std::fs::read_to_string(&e.cfg).unwrap();
    assert!(text.contains("[strategy]\n"));
    let text = text.replacen("[strategy]\n", &format!("[strategy]\nid = \"{id}\"\n"), 1);
    std::fs::write(&e.cfg, text).unwrap();
}

fn count(e: &Env, method: &str) -> usize {
    e.mock
        .requests()
        .into_iter()
        .filter(|r| r.method == method)
        .count()
}

#[test]
fn cancel_open_with_yes_exits_zero_and_prints_zero_for_every_strategy_id() {
    // R-1039 (1): no open order, so `0`; no DELETE and no POST.
    for id in IDS {
        let e = env();
        set_id(&e, id);
        let out = run(&e, &["cancel-open", "--yes"]);
        assert_eq!(out.status.code(), Some(0), "{id}: {}", stderr(&out));
        assert_eq!(stdout(&out).trim_end(), "0", "{id}");
        assert_eq!(count(&e, "DELETE"), 0, "{id}: {:?}", e.mock.requests());
        assert_eq!(count(&e, "POST"), 0, "{id}: {:?}", e.mock.requests());
    }
}

#[test]
fn flatten_with_yes_posts_one_flatten_order_for_every_strategy_id() {
    // R-1039 (2): one position of SPY, one POST holding `pt-flatten-` and `SPY`.
    for id in IDS {
        let e = env();
        set_id(&e, id);
        e.mock.seed_position("SPY", 10);
        let out = run(&e, &["flatten", "--yes"]);
        assert_eq!(out.status.code(), Some(0), "{id}: {}", stderr(&out));
        let sent = posts(&e);
        assert_eq!(sent.len(), 1, "{id}: {sent:?}");
        assert!(sent[0].body.contains("pt-flatten-"), "{id}: {sent:?}");
        assert!(sent[0].body.contains("SPY"), "{id}: {sent:?}");
    }
}

#[test]
fn cancel_open_works_after_run_refuses_an_unknown_strategy_id() {
    // R-1039 (3), R-764: the refusal has empty stdout and one error line.
    let e = env();
    set_id(&e, "nope");
    let refused = run(&e, &["run"]);
    assert_eq!(refused.status.code(), Some(1), "{}", stderr(&refused));
    assert_eq!(stdout(&refused), "");
    let err = stderr(&refused);
    let lines: Vec<&str> = err.lines().filter(|l| !l.trim().is_empty()).collect();
    assert_eq!(lines.len(), 1, "stderr: {err}");
    let v: serde_json::Value = serde_json::from_str(lines[0]).unwrap();
    assert_eq!(v["level"], "error", "{err}");
    let want = format!(
        "strategy.id is \"nope\"; this binary runs only {} and the configured agent",
        pt_strategy::registry::IDS.join(", ")
    );
    assert_eq!(v["message"].as_str(), Some(want.as_str()));

    let out = run(&e, &["cancel-open", "--yes"]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert_eq!(stdout(&out).trim_end(), "0");
}
