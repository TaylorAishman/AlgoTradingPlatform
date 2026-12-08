//! C26 (R-705, D-156, D-166, R-890): `parse` checks the `[agent]` ranges and
//! a non-empty list of unique tool IDs when enabled; each `Invalid` names
//! `agent.<key>`.

use pt_config::config::parse;
use pt_config::error::ConfigError;

const UNIVERSE: &str =
    "[[universe]]\nsymbol = \"SPY\"\nasset_class = \"equity\"\nshortable = true\n";

const SHA: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

fn enabled_with(agent_body: &str) -> String {
    format!(
        "{UNIVERSE}\n[agent]\nenabled = true\n{agent_body}\n[model]\nendpoint = \"http://127.0.0.1:8080\"\nname = \"m\"\nweights_sha256 = \"{SHA}\"\ntraining_cutoff = \"2024-01-31\"\n"
    )
}

fn invalid_naming(text: &str, key: &str) {
    match parse(text) {
        Err(ConfigError::Invalid(message)) => {
            assert!(message.contains(key), "{key} not named in: {message}");
        }
        other => panic!("expected Invalid naming {key}, got {other:?}"),
    }
}

#[test]
fn enabled_with_empty_tools_is_invalid_naming_agent_tools() {
    // R-705
    invalid_naming(&enabled_with("tools = []\n"), "agent.tools");
}

#[test]
fn disabled_with_empty_tools_parses() {
    // R-705 edge: enabled and disabled
    let text = format!("{UNIVERSE}\n[agent]\nenabled = false\ntools = []\n");
    let cfg = parse(&text).expect("parses");
    assert!(cfg.agent.tools.is_empty());
}

#[test]
fn repeated_tool_is_invalid_naming_agent_tools() {
    // R-705
    invalid_naming(&enabled_with("tools = [\"a\", \"a\"]\n"), "agent.tools");
}

#[test]
fn tool_of_41_characters_is_invalid_naming_agent_tools() {
    // R-705
    let long = "a".repeat(41);
    invalid_naming(
        &enabled_with(&format!("tools = [\"{long}\"]\n")),
        "agent.tools",
    );
}

#[test]
fn tool_of_40_characters_parses() {
    // R-705 boundary of the 41-character refusal
    let ok = "a".repeat(40);
    let cfg = parse(&enabled_with(&format!("tools = [\"{ok}\"]\n"))).expect("parses");
    assert_eq!(cfg.agent.tools, vec![ok]);
}

#[test]
fn unregistered_tool_id_parses() {
    // R-705
    let cfg = parse(&enabled_with("tools = [\"not-registered\"]\n")).expect("parses");
    assert_eq!(cfg.agent.tools, vec!["not-registered".to_string()]);
}

#[test]
fn max_tool_calls_32_parses() {
    // R-705 edge: 32 accepted
    let cfg = parse(&enabled_with("tools = [\"a\"]\nmax_tool_calls = 32\n")).expect("parses");
    assert_eq!(cfg.agent.max_tool_calls, 32);
}

#[test]
fn max_tool_calls_33_is_invalid_naming_key() {
    // R-705, R-890
    invalid_naming(
        &enabled_with("tools = [\"a\"]\nmax_tool_calls = 33\n"),
        "agent.max_tool_calls",
    );
}

#[test]
fn max_bundle_bytes_999_is_invalid_naming_key() {
    // R-705, R-890
    invalid_naming(
        &enabled_with("tools = [\"a\"]\nmax_bundle_bytes = 999\n"),
        "agent.max_bundle_bytes",
    );
}

#[test]
fn max_bundle_bytes_1000_parses() {
    // R-705 boundary
    let cfg = parse(&enabled_with("tools = [\"a\"]\nmax_bundle_bytes = 1000\n")).expect("parses");
    assert_eq!(cfg.agent.max_bundle_bytes, 1000);
}

#[test]
fn max_text_chars_49_is_invalid_naming_key() {
    // R-705, R-890
    invalid_naming(
        &enabled_with("tools = [\"a\"]\nmax_text_chars = 49\n"),
        "agent.max_text_chars",
    );
}

#[test]
fn max_text_chars_50_parses() {
    // R-705 boundary
    let cfg = parse(&enabled_with("tools = [\"a\"]\nmax_text_chars = 50\n")).expect("parses");
    assert_eq!(cfg.agent.max_text_chars, 50);
}

#[test]
fn price_sessions_0_is_invalid_naming_key() {
    // R-705, R-890
    invalid_naming(
        &enabled_with("tools = [\"a\"]\nprice_sessions = 0\n"),
        "agent.price_sessions",
    );
}

#[test]
fn price_sessions_1_parses() {
    // R-705 boundary
    let cfg = parse(&enabled_with("tools = [\"a\"]\nprice_sessions = 1\n")).expect("parses");
    assert_eq!(cfg.agent.price_sessions, 1);
}

#[test]
fn signoff_max_invalid_fraction_1_1_is_invalid_naming_key() {
    // R-705, R-890
    invalid_naming(
        &enabled_with("tools = [\"a\"]\nsignoff_max_invalid_fraction = 1.1\n"),
        "agent.signoff_max_invalid_fraction",
    );
}

#[test]
fn signoff_max_invalid_fraction_1_parses() {
    // R-705 boundary
    let cfg = parse(&enabled_with(
        "tools = [\"a\"]\nsignoff_max_invalid_fraction = 1\n",
    ))
    .expect("parses");
    assert_eq!(
        cfg.agent.signoff_max_invalid_fraction.to_string(),
        "1".to_string()
    );
}
