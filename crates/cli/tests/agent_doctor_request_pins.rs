//! R-1079, R-1080 (D-370; `decisions.md` "Revision 26" A9): the two requests, the stage refusal
//! and the config refusal of `trader agent doctor`, pinned as built by R92.

mod common;

use common::{stderr, stdout};
use pt_mock_model::server::MockModel;
use serde_json::{json, Value};
use std::process::{Command, Output};

const WEIGHTS: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const TLT: &str =
    "[[universe]]\nsymbol = \"TLT\"\nasset_class = \"treasury\"\nshortable = false\n\n";

/// A 200 body whose message is the calls `(id, name, arguments)`, with no content.
fn calls_reply(calls: &[(&str, &str, &str)]) -> String {
    let items: Vec<Value> = calls
        .iter()
        .map(|(id, name, args)| {
            json!({"id": id, "type": "function", "function": {"name": name, "arguments": args}})
        })
        .collect();
    let body = json!({
        "choices": [{"message": {"role": "assistant", "content": null, "tool_calls": items}}],
        "usage": {"prompt_tokens": 1, "completion_tokens": 1}
    });
    body.to_string()
}

/// `T(id, name)`: one call with the arguments `{}`.
fn tool_reply(id: &str, name: &str) -> String {
    calls_reply(&[(id, name, "{}")])
}

/// `F("done")`: a final text reply.
fn final_reply() -> String {
    json!({
        "choices": [{"message": {"role": "assistant", "content": "done"}}],
        "usage": {"prompt_tokens": 1, "completion_tokens": 1}
    })
    .to_string()
}

/// A temp home and config with a loopback mock; `extra_universe` follows SPY, `seeds` and
/// `max_tokens` fill the `[model]` lines.
struct Env {
    mock: MockModel,
    dir: tempfile::TempDir,
    home: tempfile::TempDir,
}

fn env(stage: &str, enabled: bool, extra_universe: &str, seeds: &str, max_tokens: u32) -> Env {
    let mock = MockModel::start();
    let dir = tempfile::tempdir().unwrap();
    let home = tempfile::tempdir().unwrap();
    let text = format!(
        "[[universe]]\nsymbol = \"SPY\"\nasset_class = \"equity\"\nshortable = true\n\n{extra_universe}[agent]\nenabled = {enabled}\ntools = [\"tsmom-v1\", \"bh-volscaled-v1\"]\n\n[model]\nendpoint = \"{}\"\nname = \"m\"\nweights_sha256 = \"{WEIGHTS}\"\ntraining_cutoff = \"2024-01-31\"\ntemperature = 0.7\nseeds = {seeds}\nmax_tokens = {max_tokens}\n\n[run]\ndb_path = \"{}\"\noutput_dir = \"{}\"\n",
        mock.url(),
        dir.path().join("t.sqlite").display(),
        dir.path().join("reports").display()
    );
    std::fs::write(dir.path().join("cfg.toml"), text).unwrap();
    std::fs::write(
        home.path().join("owner.toml"),
        format!("stage = \"{stage}\"\nstrategy_allowlist = [\"tsmom-v1\", \"bh-volscaled-v1\"]\n"),
    )
    .unwrap();
    Env { mock, dir, home }
}

impl Env {
    fn doctor(&self) -> Output {
        Command::new(env!("CARGO_BIN_EXE_trader"))
            .arg("--config")
            .arg(self.dir.path().join("cfg.toml"))
            .args(["agent", "doctor"])
            .current_dir(self.dir.path())
            .env("HOME", self.home.path())
            .env("PT_OWNER_FILE", self.home.path().join("owner.toml"))
            .env_remove("PT_CONFIG")
            .env_remove("PT_SECRETS_FILE")
            .output()
            .unwrap()
    }

    fn requests(&self) -> Vec<Value> {
        self.mock
            .requests()
            .iter()
            .map(|r| serde_json::from_str(r).unwrap())
            .collect()
    }
}

/// An enabled-or-not agent at stage `ingest`, scripted `T("c1","universe")`, `F("done")`, run;
/// the exit is 0 and standard output `ok`.
fn run_ok(e: &Env) -> Vec<Value> {
    e.mock
        .script(&[&tool_reply("c1", "universe"), &final_reply()]);
    let out = e.doctor();
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert_eq!(stdout(&out), "ok\n");
    let requests = e.requests();
    assert_eq!(requests.len(), 2);
    requests
}

/// The `message` of the one JSON `error` line of standard error.
fn error_message(out: &Output) -> String {
    let err = stderr(out);
    assert_eq!(err.lines().count(), 1, "{err:?}");
    let v: Value = serde_json::from_str(err.trim_end()).expect("one JSON line");
    assert_eq!(v["level"], "error", "{err}");
    v["message"].as_str().expect("message").to_string()
}

#[test]
fn both_requests_offer_exactly_the_universe_tool_and_the_model_settings() {
    // R-1079 (1): `tools` equals `[U]` whole; kills the `find` mutant at cmd_agent.rs:158.
    let e = env("ingest", true, "", "[1, 2]", 512);
    let requests = run_ok(&e);
    let all = pt_agent::toolspec::definitions();
    let universe: Vec<&Value> = all
        .as_array()
        .unwrap()
        .iter()
        .filter(|t| t["function"]["name"] == "universe")
        .collect();
    assert_eq!(universe.len(), 1);
    for r in &requests {
        assert_eq!(r["tools"], json!([universe[0]]), "{r}");
        assert_eq!(r["seed"], json!(1));
        assert_eq!(r["model"], json!("m"));
        assert_eq!(r["max_tokens"], json!(512));
        assert_eq!(r["stream"], json!(false));
        assert_eq!(r["temperature"].to_string(), "0.7");
    }
}

#[test]
fn first_request_holds_the_one_user_message() {
    // R-1079 (2).
    let e = env("ingest", true, "", "[1, 2]", 512);
    let requests = run_ok(&e);
    assert_eq!(
        requests[0]["messages"],
        json!([{"role": "user", "content": "Call the universe tool once, then reply with the text ok."}])
    );
}

#[test]
fn second_request_appends_the_call_and_the_symbols_answer() {
    // R-1079 (3).
    let e = env("ingest", true, "", "[1, 2]", 512);
    let requests = run_ok(&e);
    let first = requests[0]["messages"].as_array().unwrap().clone();
    let mut expected = first;
    expected.push(json!({"role": "assistant", "content": null, "tool_calls": [
        {"id": "c1", "type": "function", "function": {"name": "universe", "arguments": "{}"}}]}));
    expected.push(json!({"role": "tool", "content": "[\"SPY\"]", "tool_call_id": "c1"}));
    assert_eq!(requests[1]["messages"], Value::Array(expected));
}

#[test]
fn two_tool_calls_are_each_answered_in_order() {
    // R-1079 (4).
    let e = env("ingest", true, "", "[1, 2]", 512);
    e.mock.script(&[
        &calls_reply(&[("c1", "universe", "{}"), ("c2", "records", "{\"limit\":1}")]),
        &final_reply(),
    ]);
    let out = e.doctor();
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert_eq!(stdout(&out), "ok\n");
    let requests = e.requests();
    assert_eq!(requests.len(), 2);
    let messages = requests[1]["messages"].as_array().unwrap();
    assert_eq!(messages.len(), 4, "{messages:?}");
    assert_eq!(
        messages[2],
        json!({"role": "tool", "content": "[\"SPY\"]", "tool_call_id": "c1"})
    );
    assert_eq!(
        messages[3],
        json!({"role": "tool", "content": "[\"SPY\"]", "tool_call_id": "c2"})
    );
}

#[test]
fn the_first_configured_seed_is_sent_in_both_requests() {
    // R-1079 (5): `seeds = [5, 2]`.
    let e = env("ingest", true, "", "[5, 2]", 512);
    for r in run_ok(&e) {
        assert_eq!(r["seed"], json!(5), "{r}");
    }
}

#[test]
fn the_tool_answer_lists_every_universe_symbol_in_order() {
    // R-1079 (6): SPY then TLT.
    let e = env("ingest", true, TLT, "[1, 2]", 512);
    let requests = run_ok(&e);
    let messages = requests[1]["messages"].as_array().unwrap();
    assert_eq!(messages[2]["content"], json!("[\"SPY\",\"TLT\"]"));
}

#[test]
fn doctor_runs_with_the_agent_disabled() {
    // R-1080 (1): `agent.enabled = false` is not required to be true.
    let e = env("ingest", false, "", "[1, 2]", 512);
    run_ok(&e);
}

#[test]
fn stage_backtest_is_refused_with_exit_4_before_any_request() {
    // R-1080 (2): kills the `minimum_stage` arm mutant at main.rs:53.
    let e = env("backtest", true, "", "[1, 2]", 512);
    e.mock
        .script(&[&tool_reply("c1", "universe"), &final_reply()]);
    let out = e.doctor();
    assert_eq!(out.status.code(), Some(4), "{}", stderr(&out));
    assert_eq!(stdout(&out), "");
    assert_eq!(
        error_message(&out),
        "`agent doctor` needs stage `ingest` or later; the owner file grants stage `backtest`"
    );
    assert_eq!(e.mock.requests(), Vec::<String>::new());
}

#[test]
fn zero_max_tokens_is_refused_naming_the_key_before_any_request() {
    // R-1080 (3).
    let e = env("ingest", true, "", "[1, 2]", 0);
    e.mock
        .script(&[&tool_reply("c1", "universe"), &final_reply()]);
    let out = e.doctor();
    assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
    assert_eq!(stdout(&out), "");
    let message = error_message(&out);
    assert!(message.contains("model.max_tokens"), "{message}");
    assert_eq!(e.mock.requests(), Vec::<String>::new());
}
