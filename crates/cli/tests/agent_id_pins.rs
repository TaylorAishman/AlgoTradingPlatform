//! R-1074 to R-1077 (D-368, D-369, D-371; `decisions.md` Q-R54, "Revision 26" A7, A8): the
//! `temperature=` text, the incomplete `[model]`, the unknown-tool refusal and the disabled agent
//! of `trader agent id`, pinned as built by R91.

mod common;

use common::{stderr, stdout, trader};
use std::path::Path;
use std::process::Output;

const WEIGHTS_LINE: &str =
    "weights_sha256 = \"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\"";
const ENDPOINT_LINE: &str = "endpoint = \"http://127.0.0.1:9\"";
const NAME_LINE: &str = "name = \"m\"";
const CUTOFF_LINE: &str = "training_cutoff = \"2024-01-31\"";
const TEMPERATURE_LINE: &str = "temperature = 0.0";
const SEEDS_LINE: &str = "seeds = [1, 2]";
const MAX_TOKENS_LINE: &str = "max_tokens = 1024";

/// A `[model]` body built from `lines`, one per line; the full body is `FULL_MODEL` of
/// `agent_id.rs`.
fn model_body(lines: &[&str]) -> String {
    lines.iter().map(|l| format!("{l}\n")).collect()
}

fn full_model_without(missing: &str) -> String {
    let all = [
        ENDPOINT_LINE,
        NAME_LINE,
        WEIGHTS_LINE,
        CUTOFF_LINE,
        TEMPERATURE_LINE,
        SEEDS_LINE,
        MAX_TOKENS_LINE,
    ];
    let kept: Vec<&str> = all
        .into_iter()
        .filter(|l| !l.starts_with(missing))
        .collect();
    model_body(&kept)
}

fn id_of(dir: &Path, enabled: bool, tools: &str, model: &str) -> Output {
    let text = format!(
        "[[universe]]\nsymbol = \"SPY\"\nasset_class = \"equity\"\nshortable = true\n\n[agent]\nenabled = {enabled}\ntools = [{tools}]\n\n[model]\n{model}\n[run]\ndb_path = \"{}\"\noutput_dir = \"{}\"\n",
        dir.join("t.sqlite").display(),
        dir.join("reports").display()
    );
    let cfg = dir.join("cfg.toml");
    std::fs::write(&cfg, text).unwrap();
    trader(&["--config", cfg.to_str().unwrap(), "agent", "id"])
}

fn lines(out: &Output) -> Vec<String> {
    stdout(out).lines().map(str::to_string).collect()
}

fn hex16(line: &str) -> bool {
    line.strip_prefix("agent-")
        .is_some_and(|h| h.len() == 16 && h.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')))
}

fn temperature_line(temperature: &str) -> String {
    let dir = tempfile::tempdir().unwrap();
    let model = model_body(&[
        ENDPOINT_LINE,
        NAME_LINE,
        WEIGHTS_LINE,
        CUTOFF_LINE,
        &format!("temperature = {temperature}"),
        SEEDS_LINE,
        MAX_TOKENS_LINE,
    ]);
    let out = id_of(dir.path(), true, "\"tsmom-v1\"", &model);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert_eq!(stderr(&out), "");
    let got = lines(&out);
    assert_eq!(got.len(), 10, "{got:?}");
    got[6].clone()
}

/// The `message` of the one JSON `error` line of standard error.
fn error_message(out: &Output) -> String {
    let err = stderr(out);
    assert!(err.ends_with('\n'), "{err:?}");
    assert_eq!(err.lines().count(), 1, "{err:?}");
    let v: serde_json::Value = serde_json::from_str(err.trim_end()).expect("one JSON line");
    assert_eq!(v["level"], "error", "{err}");
    v["message"].as_str().expect("message").to_string()
}

#[test]
fn temperature_is_printed_normalised_below_one() {
    // R-1074 (1) (D-371, A7).
    assert_eq!(temperature_line("0.7"), "temperature=0.7");
}

#[test]
fn temperature_two_point_zero_prints_as_two() {
    // R-1074 (2): the top of the range, the fraction dropped.
    assert_eq!(temperature_line("2.0"), "temperature=2");
}

#[test]
fn temperature_trailing_zero_is_dropped() {
    // R-1074 (3).
    assert_eq!(temperature_line("0.50"), "temperature=0.5");
}

fn assert_model_key_refused(missing: &str) {
    let dir = tempfile::tempdir().unwrap();
    let out = id_of(
        dir.path(),
        true,
        "\"tsmom-v1\"",
        &full_model_without(missing),
    );
    assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
    assert_eq!(stdout(&out), "");
    let message = error_message(&out);
    assert!(message.contains(&format!("model.{missing}")), "{message}");
}

#[test]
fn enabled_without_weights_is_refused_naming_the_key() {
    // R-1075 (1) (D-371, Q-R54).
    assert_model_key_refused("weights_sha256");
}

#[test]
fn enabled_without_training_cutoff_is_refused_naming_the_key() {
    // R-1075 (2).
    assert_model_key_refused("training_cutoff");
}

#[test]
fn enabled_without_name_is_refused_naming_the_key() {
    // R-1075 (3).
    assert_model_key_refused("name");
}

#[test]
fn unknown_tool_is_one_plain_line_that_is_not_json() {
    // R-1076 (1) (D-368, A8): exactly one plain line, no ID line.
    let dir = tempfile::tempdir().unwrap();
    let model = full_model_without("none");
    let out = id_of(dir.path(), true, "\"tsmom-v1\", \"nope\"", &model);
    assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
    assert_eq!(stdout(&out), "");
    assert_eq!(stderr(&out), "agent.tools: unknown strategy \"nope\"\n");
    assert!(serde_json::from_str::<serde_json::Value>(stderr(&out).trim_end()).is_err());
}

#[test]
fn first_unknown_tool_is_the_one_named() {
    // R-1076 (2): two unknown entries, the first named.
    let dir = tempfile::tempdir().unwrap();
    let model = full_model_without("none");
    let out = id_of(
        dir.path(),
        true,
        "\"nope-a\", \"tsmom-v1\", \"nope-b\"",
        &model,
    );
    assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
    assert_eq!(stdout(&out), "");
    assert_eq!(stderr(&out), "agent.tools: unknown strategy \"nope-a\"\n");
}

#[test]
fn disabled_agent_prints_the_id_of_an_empty_model() {
    // R-1077 (1) (D-369, Q-R54): empty values after `=`, defaults for the rest.
    let dir = tempfile::tempdir().unwrap();
    let out = id_of(dir.path(), false, "\"tsmom-v1\"", "");
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert_eq!(stderr(&out), "");
    let got = lines(&out);
    assert_eq!(got.len(), 10, "{got:?}");
    assert!(hex16(&got[0]), "{}", got[0]);
    assert_eq!(got[1], "model=");
    assert_eq!(got[2], "weights_sha256=");
    let prompt = got[3].strip_prefix("prompt_sha256=").expect("prompt line");
    assert!(
        prompt.len() == 64
            && prompt
                .bytes()
                .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
    );
    assert_eq!(
        got[4..],
        [
            "bundle_version=1".to_string(),
            "tools=tsmom-v1".to_string(),
            "temperature=0".to_string(),
            "seeds=1,2,3".to_string(),
            "max_tokens=1024".to_string(),
            "max_tool_calls=8".to_string(),
        ]
    );
}

#[test]
fn enabled_with_an_empty_model_is_refused_naming_the_endpoint() {
    // R-1077 (2): the same config with the agent enabled.
    let dir = tempfile::tempdir().unwrap();
    let out = id_of(dir.path(), true, "\"tsmom-v1\"", "");
    assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
    assert_eq!(stdout(&out), "");
    assert!(error_message(&out).contains("model.endpoint"));
}
