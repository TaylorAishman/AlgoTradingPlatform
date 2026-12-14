//! R-957: known answers of the agent ID (D-260, D-128, S155-D06).
//! Each expected ID is the first 16 hex characters of `sha256sum` over the canonical text of
//! Arch 6.6 "Agent ID, exact", written by hand with `printf` and hashed outside the code.

use pt_agent::agent_id::{agent_id, AgentSpec};
use rust_decimal::Decimal;

fn dec(text: &str) -> Decimal {
    text.parse().expect("a decimal")
}

fn names(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| (*s).to_string()).collect()
}

fn spec<'a>(model: &'a str, tools: &'a [String], temperature: &str, seeds: &'a [i64]) -> String {
    agent_id(&AgentSpec {
        model_name: model,
        weights_sha256: "aa",
        prompt_sha256: "bb",
        bundle_version: 1,
        tools,
        temperature: dec(temperature),
        seeds,
        max_tokens: 512,
        max_tool_calls: 8,
    })
}

// R-957 case 1.
#[test]
fn full_spec_has_the_known_id() {
    let tools = names(&["tsmom-v1", "bh-volscaled-v1"]);
    assert_eq!(
        spec("local-model", &tools, "0.70", &[1, 2]),
        "agent-bccba6b8936ef5fa"
    );
}

// R-957 case 2: three empty texts, no tool, no seed, every number 0.
#[test]
fn empty_spec_has_the_known_id() {
    let id = agent_id(&AgentSpec {
        model_name: "",
        weights_sha256: "",
        prompt_sha256: "",
        bundle_version: 0,
        tools: &[],
        temperature: Decimal::ZERO,
        seeds: &[],
        max_tokens: 0,
        max_tool_calls: 0,
    });
    assert_eq!(id, "agent-a44254def4e880c9");
}

// R-957 case 3: a length counted in bytes (`mé` is 3), tools sorted, a negative seed.
#[test]
fn multibyte_name_unsorted_tools_and_negative_seed_have_the_known_id() {
    let tools = names(&["b", "a"]);
    assert_eq!(spec("mé", &tools, "0.7", &[-1]), "agent-00710db5c2e72785");
}

// R-957 case 4: case, a trailing space and a repeated tool each change the ID.
#[test]
fn name_case_trailing_space_and_repeated_tool_change_the_id() {
    let once = names(&["tsmom-v1"]);
    let twice = names(&["tsmom-v1", "tsmom-v1"]);
    let upper = spec("Local", &once, "0.70", &[1]);
    let lower = spec("local", &once, "0.70", &[1]);
    let spaced = spec("local ", &once, "0.70", &[1]);
    let repeated = spec("local", &twice, "0.70", &[1]);
    assert_ne!(upper, lower);
    assert_ne!(spaced, lower);
    assert_ne!(repeated, lower);
}
