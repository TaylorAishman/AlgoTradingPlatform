//! R-857 (D-128, D-344): `trader agent id` prints the agent ID of the configured model, prompt and
//! tools, then one `key=value` line per component.

mod common;

use common::agent::setup;
use common::{stderr, stdout, trader};
use std::path::Path;
use std::process::Output;

const WEIGHTS: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
/// A4 of `decisions.md`: the SHA-256 of `SYSTEM_PROMPT`.
const PROMPT: &str = "2d91ef9c152bad4e94cfdffbcac372d17ac4a90c0ce25975633217bd61ca2853";
const FULL_MODEL: &str = "endpoint = \"http://127.0.0.1:9\"\nname = \"m\"\nweights_sha256 = \"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\"\ntraining_cutoff = \"2024-01-31\"\ntemperature = 0.0\nseeds = [1, 2]\nmax_tokens = 1024\n";

fn id_of(dir: &Path, tools: &str, model: &str) -> Output {
    let text = format!(
        "[[universe]]\nsymbol = \"SPY\"\nasset_class = \"equity\"\nshortable = true\n\n[agent]\nenabled = true\ntools = [{tools}]\n\n[model]\n{model}\n[run]\ndb_path = \"{}\"\noutput_dir = \"{}\"\n",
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

#[test]
fn id_prints_the_agent_id_then_every_component() {
    // R-857: the first line is `agent-<16 hex>`, then the nine component lines in order.
    let dir = tempfile::tempdir().unwrap();
    let out = id_of(dir.path(), "\"tsmom-v1\", \"bh-volscaled-v1\"", FULL_MODEL);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    let got = lines(&out);
    assert!(hex16(&got[0]), "{}", got[0]);
    assert_eq!(
        got[1..],
        [
            "model=m".to_string(),
            format!("weights_sha256={WEIGHTS}"),
            format!("prompt_sha256={PROMPT}"),
            "bundle_version=1".to_string(),
            "tools=tsmom-v1,bh-volscaled-v1".to_string(),
            "temperature=0".to_string(),
            "seeds=1,2".to_string(),
            "max_tokens=1024".to_string(),
            "max_tool_calls=8".to_string(),
        ]
    );
    assert_eq!(stderr(&out), "");
}

#[test]
fn id_changes_with_the_tools() {
    // R-857 (D-128): the ID is a function of the components, so another tool list gives another ID.
    let dir = tempfile::tempdir().unwrap();
    let both = id_of(dir.path(), "\"tsmom-v1\", \"bh-volscaled-v1\"", FULL_MODEL);
    let one = id_of(dir.path(), "\"tsmom-v1\"", FULL_MODEL);
    assert_eq!(one.status.code(), Some(0), "{}", stderr(&one));
    let (a, b) = (lines(&both), lines(&one));
    assert!(hex16(&b[0]), "{}", b[0]);
    assert_ne!(a[0], b[0]);
    assert_eq!(b[5], "tools=tsmom-v1");
}

#[test]
fn id_is_the_id_that_propose_prints() {
    // R-857 (R-1038, D-344): the first line is `config_agent_id` of the config, which `propose`
    // prints in each of its lines.
    let e = setup("dry_run", true, None);
    let id = e.trader(&["agent", "id"]);
    assert_eq!(id.status.code(), Some(0), "{}", stderr(&id));
    let first = lines(&id)[0].clone();
    assert!(hex16(&first), "{first}");
    assert!(e.mock.requests().is_empty());
    let propose = e.trader(&["agent", "propose", "--session", "2024-03-01"]);
    assert_eq!(propose.status.code(), Some(0), "{}", stderr(&propose));
    assert_eq!(
        stdout(&propose),
        format!(
            "proposal {first} 2024-03-01 seed=1 valid\nproposal {first} 2024-03-01 seed=2 valid\n"
        )
    );
}

#[test]
fn id_refuses_a_tool_the_registry_does_not_know() {
    // R-857: exit 1, `agent.tools: unknown strategy "<id>"`, no ID line.
    let dir = tempfile::tempdir().unwrap();
    let out = id_of(dir.path(), "\"tsmom-v1\", \"nope\"", FULL_MODEL);
    assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
    assert_eq!(stdout(&out), "");
    assert!(
        stderr(&out).contains("agent.tools: unknown strategy \"nope\""),
        "{}",
        stderr(&out)
    );
}

#[test]
fn id_refuses_an_incomplete_model_section() {
    // R-857: a `[model]` that holds only a name exits 1 and prints no ID.
    let dir = tempfile::tempdir().unwrap();
    let out = id_of(dir.path(), "\"tsmom-v1\"", "name = \"m\"\n");
    assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
    assert_eq!(stdout(&out), "");
    assert!(!stderr(&out).is_empty());
}
