//! R-1096 (D-379, D-348, D-380): the status line of the primary seed in step (c) of
//! `trader run`, as built. Pin tests: every case passes on the code of R98.

mod common;

use common::live::{env, run, Env};
use common::{stderr, stdout};
use pt_mock_model::server::MockModel;
use pt_store::db::Store;

/// The run pin fixture at stage `dry_run` with the agent tables (`[agent]` enabled or not) and
/// no `[ingest]` table.
fn fixture(enabled: bool) -> (Env, MockModel) {
    let e = env();
    let owner = std::fs::read_to_string(&e.owner).unwrap();
    let rest = owner.split_once('\n').unwrap().1;
    std::fs::write(&e.owner, format!("stage = \"dry_run\"\n{rest}")).unwrap();
    let mock = MockModel::start();
    let live = std::fs::read_to_string(&e.cfg).unwrap();
    let text = format!(
        "{live}\n[agent]\nenabled = {enabled}\ntools = [\"tsmom-v1\"]\n\n[model]\nendpoint = \"{}\"\nname = \"m\"\nweights_sha256 = \"{}\"\ntraining_cutoff = \"2024-01-31\"\ntemperature = 0.7\nseeds = [1, 2]\nmax_tokens = 512\n",
        mock.url(),
        "a".repeat(64)
    );
    std::fs::write(&e.cfg, text).unwrap();
    (e, mock)
}

/// `F(x)`: a 200 body whose message has `content` `x` and no `tool_calls`.
fn reply(content: &str) -> String {
    serde_json::json!({
        "choices": [{"message": {"role": "assistant", "content": content}}],
        "usage": {"prompt_tokens": 1, "completion_tokens": 1}
    })
    .to_string()
}

/// The exit code with the line of standard output after the run id.
fn result(out: &std::process::Output) -> (Option<i32>, String) {
    let text = stdout(out);
    let mut parts = text.trim_end().splitn(3, ' ');
    assert_eq!(parts.next(), Some("run"));
    parts.next().expect("a run id");
    let line = parts.next().expect("a status line").to_string();
    (out.status.code(), line)
}

/// The `message` of each standard-error line that is JSON with level `error`.
fn error_messages(out: &std::process::Output) -> Vec<String> {
    stderr(out)
        .lines()
        .filter_map(|l| serde_json::from_str::<serde_json::Value>(l).ok())
        .filter(|v| v["level"] == "error")
        .map(|v| v["message"].as_str().unwrap().to_string())
        .collect()
}

/// The result of a run on a fixture of its own with `enabled = false` in `[agent]`.
fn baseline() -> (Option<i32>, String) {
    let (e, mock) = fixture(false);
    let out = run(&e, &["run"]);
    assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr(&out));
    assert!(mock.requests().is_empty());
    result(&out)
}

/// The (seed, status) pairs of the stored proposals of `<id>`, the first line of
/// `trader agent id`.
fn stored(e: &Env) -> Vec<(i64, String)> {
    let out = run(e, &["agent", "id"]);
    assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr(&out));
    let id = stdout(&out).lines().next().unwrap().to_string();
    Store::open(&e.dir.path().join("test.sqlite"))
        .unwrap()
        .proposals(&id)
        .unwrap()
        .into_iter()
        .map(|p| {
            assert_eq!(p.session.to_string(), "2024-03-01");
            (p.seed, p.status)
        })
        .collect()
}

fn pair(seed: i64, status: &str) -> (i64, String) {
    (seed, status.to_string())
}

#[test]
fn invalid_primary_seed_logs_one_status_line_and_leaves_the_result_unchanged() {
    // R-1096 case 1; kills cmd_run.rs:254:39 `==` to `!=`: the mutant reads the status of
    // seed 2 (`valid`), logs nothing, and the error messages differ
    let want = baseline();
    let (e, mock) = fixture(true);
    mock.script(&[&reply("not json")]);
    let out = run(&e, &["run"]);
    assert_eq!(result(&out), want, "stderr: {}", stderr(&out));
    assert_eq!(
        error_messages(&out),
        ["agent propose stored the primary seed as invalid"]
    );
    assert_eq!(mock.requests().len(), 2);
    assert_eq!(stored(&e), [pair(1, "invalid"), pair(2, "valid")]);
}

#[test]
fn invalid_secondary_seed_logs_nothing_and_leaves_the_result_unchanged() {
    // R-1096 case 2; kills cmd_run.rs:254:39 `==` to `!=`: the mutant reads the status of
    // seed 2 (`invalid`) and logs a line
    let want = baseline();
    let (e, mock) = fixture(true);
    mock.script(&[
        &reply("{\"allocation\":{},\"cash\":\"1\"}"),
        &reply("not json"),
    ]);
    let out = run(&e, &["run"]);
    assert_eq!(result(&out), want, "stderr: {}", stderr(&out));
    assert_eq!(error_messages(&out), Vec::<String>::new());
    assert_eq!(mock.requests().len(), 2);
    assert_eq!(stored(&e), [pair(1, "valid"), pair(2, "invalid")]);
}
