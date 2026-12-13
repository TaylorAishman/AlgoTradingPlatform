//! C36 (R-900, D-192): `parse` keeps the `[agent]` rules of Arch 6.2 that the
//! tests of R-705 do not reach: bounds, tool lengths in characters, the
//! disabled agent and the order of the checks.

use pt_config::config::parse;
use pt_config::error::ConfigError;
use rust_decimal::Decimal;

const UNIVERSE: &str =
    "[[universe]]\nsymbol = \"SPY\"\nasset_class = \"equity\"\nshortable = true\n";

const SHA: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

fn enabled_with(agent_body: &str) -> String {
    format!(
        "{UNIVERSE}\n[agent]\nenabled = true\n{agent_body}\n[model]\nendpoint = \"http://127.0.0.1:8080\"\nname = \"m\"\nweights_sha256 = \"{SHA}\"\ntraining_cutoff = \"2024-01-31\"\n"
    )
}

fn enabled_tools_a(extra: &str) -> String {
    enabled_with(&format!("tools = [\"a\"]\n{extra}\n"))
}

fn disabled_with(agent_body: &str) -> String {
    format!("{UNIVERSE}\n[agent]\nenabled = false\n{agent_body}\n")
}

fn invalid_message(text: &str) -> String {
    match parse(text) {
        Err(ConfigError::Invalid(message)) => message,
        other => panic!("expected Invalid, got {other:?}"),
    }
}

fn invalid_naming(text: &str, key: &str) {
    let message = invalid_message(text);
    assert!(message.contains(key), "{key} not named in: {message}");
}

#[test]
fn max_tool_calls_0_parses_when_enabled() {
    // R-900
    let cfg = parse(&enabled_tools_a("max_tool_calls = 0")).expect("parses");
    assert_eq!(cfg.agent.max_tool_calls, 0);
}

#[test]
fn signoff_min_sessions_1_parses_and_0_is_invalid() {
    // R-900
    let cfg = parse(&enabled_tools_a("signoff_min_sessions = 1")).expect("parses");
    assert_eq!(cfg.agent.signoff_min_sessions, 1);
    invalid_naming(
        &enabled_tools_a("signoff_min_sessions = 0"),
        "agent.signoff_min_sessions",
    );
}

#[test]
fn signoff_max_invalid_fraction_0_parses_and_negative_is_invalid() {
    // R-900
    let cfg = parse(&enabled_tools_a("signoff_max_invalid_fraction = 0")).expect("parses");
    assert_eq!(cfg.agent.signoff_max_invalid_fraction, Decimal::ZERO);
    invalid_naming(
        &enabled_tools_a("signoff_max_invalid_fraction = -0.01"),
        "agent.signoff_max_invalid_fraction",
    );
}

#[test]
fn max_bundle_bytes_upper_bound_is_1000000() {
    // R-900
    let cfg = parse(&enabled_tools_a("max_bundle_bytes = 1000000")).expect("parses");
    assert_eq!(cfg.agent.max_bundle_bytes, 1_000_000);
    invalid_naming(
        &enabled_tools_a("max_bundle_bytes = 1000001"),
        "agent.max_bundle_bytes",
    );
}

#[test]
fn max_text_chars_upper_bound_is_4000() {
    // R-900
    let cfg = parse(&enabled_tools_a("max_text_chars = 4000")).expect("parses");
    assert_eq!(cfg.agent.max_text_chars, 4000);
    invalid_naming(
        &enabled_tools_a("max_text_chars = 4001"),
        "agent.max_text_chars",
    );
}

#[test]
fn price_sessions_upper_bound_is_252() {
    // R-900
    let cfg = parse(&enabled_tools_a("price_sessions = 252")).expect("parses");
    assert_eq!(cfg.agent.price_sessions, 252);
    invalid_naming(
        &enabled_tools_a("price_sessions = 253"),
        "agent.price_sessions",
    );
}

#[test]
fn empty_tool_id_is_invalid_naming_agent_tools() {
    // R-900
    invalid_naming(&enabled_with("tools = [\"\"]\n"), "agent.tools");
}

#[test]
fn tool_ids_count_characters_not_bytes() {
    // R-900: 40 two-byte characters parse, 41 are refused
    let ok = "é".repeat(40);
    let cfg = parse(&enabled_with(&format!("tools = [\"{ok}\"]\n"))).expect("parses");
    assert_eq!(cfg.agent.tools, vec![ok]);
    let long = "é".repeat(41);
    invalid_naming(
        &enabled_with(&format!("tools = [\"{long}\"]\n")),
        "agent.tools",
    );
}

#[test]
fn tool_id_with_a_space_parses() {
    // R-900
    let cfg = parse(&enabled_with("tools = [\"a b\"]\n")).expect("parses");
    assert_eq!(cfg.agent.tools, vec!["a b".to_string()]);
}

#[test]
fn max_tool_calls_negative_is_parse_error() {
    // R-900
    let result = parse(&enabled_tools_a("max_tool_calls = -1"));
    assert!(
        matches!(result, Err(ConfigError::Parse(_))),
        "expected Parse, got {result:?}"
    );
}

#[test]
fn disabled_agent_still_checks_ranges() {
    // R-900
    invalid_naming(
        &disabled_with("max_tool_calls = 33"),
        "agent.max_tool_calls",
    );
    invalid_naming(
        &disabled_with("signoff_min_sessions = 0"),
        "agent.signoff_min_sessions",
    );
}

#[test]
fn disabled_agent_skips_the_tool_list_rules() {
    // R-900
    let repeated = parse(&disabled_with("tools = [\"a\", \"a\"]")).expect("parses");
    assert_eq!(repeated.agent.tools, vec!["a".to_string(), "a".to_string()]);
    let empty_id = parse(&disabled_with("tools = [\"\"]")).expect("parses");
    assert_eq!(empty_id.agent.tools, vec![String::new()]);
    let long = "a".repeat(41);
    let cfg = parse(&disabled_with(&format!("tools = [\"{long}\"]"))).expect("parses");
    assert_eq!(cfg.agent.tools, vec![long]);
}

#[test]
fn max_tool_calls_is_checked_before_tools() {
    // R-900 order
    let message = invalid_message(&enabled_with("tools = []\nmax_tool_calls = 33\n"));
    assert!(message.contains("agent.max_tool_calls"), "{message}");
    assert!(!message.contains("agent.tools"), "{message}");
}

#[test]
fn max_tool_calls_is_checked_before_max_bundle_bytes() {
    // R-900 order
    let message = invalid_message(&enabled_tools_a(
        "max_tool_calls = 33\nmax_bundle_bytes = 999",
    ));
    assert!(message.contains("agent.max_tool_calls"), "{message}");
    assert!(!message.contains("agent.max_bundle_bytes"), "{message}");
}

#[test]
fn price_sessions_is_checked_before_signoff_max_invalid_fraction() {
    // R-900 order
    let message = invalid_message(&enabled_tools_a(
        "price_sessions = 0\nsignoff_max_invalid_fraction = 1.1",
    ));
    assert!(message.contains("agent.price_sessions"), "{message}");
    assert!(
        !message.contains("agent.signoff_max_invalid_fraction"),
        "{message}"
    );
}
