//! C21 (R-699, D-163, D-156): the `[model]`, `[agent]` and `[tools]` sections
//! parse, take the defaults of Arch 6.2 and reject unknown keys.

use pt_config::config::parse;
use pt_config::error::ConfigError;

const EXAMPLE: &str = include_str!("../../../config/paper-trader.example.toml");

const UNIVERSE: &str =
    "[[universe]]\nsymbol = \"SPY\"\nasset_class = \"equity\"\nshortable = true\n";

fn parse_error(text: &str) -> String {
    match parse(text) {
        Err(ConfigError::Parse(message)) => message,
        other => panic!("expected ConfigError::Parse, got {other:?}"),
    }
}

#[test]
fn example_config_has_agent_defaults() {
    // R-699
    let cfg = parse(EXAMPLE).expect("the example config parses");
    assert!(!cfg.agent.enabled);
    assert!(cfg.agent.tools.is_empty());
    assert_eq!(cfg.agent.max_tool_calls, 8);
    assert_eq!(cfg.agent.max_bundle_bytes, 60000);
    assert_eq!(cfg.agent.max_text_chars, 400);
}

#[test]
fn example_config_has_model_defaults() {
    // R-699
    let cfg = parse(EXAMPLE).expect("the example config parses");
    let seeds: Vec<String> = cfg.model.seeds.iter().map(|s| s.to_string()).collect();
    assert_eq!(seeds, ["1", "2", "3"]);
    assert_eq!(cfg.model.path, "/v1/chat/completions");
    assert_eq!(cfg.model.temperature.to_string(), "0");
    assert!(cfg.model.training_cutoff.is_none());
}

#[test]
fn example_config_has_tools_defaults() {
    // R-699
    let cfg = parse(EXAMPLE).expect("the example config parses");
    assert_eq!(cfg.tools.pairs_count, 20);
    assert_eq!(cfg.tools.trend_ema_alpha.to_string(), "0.2");
    assert_eq!(cfg.tools.sestm_lambda.to_string(), "5");
    assert_eq!(cfg.tools.bocpd_lambda.to_string(), "250");
    assert_eq!(cfg.tools.doc_max_chars, 2_000_000);
}

#[test]
fn unknown_key_in_agent_is_a_parse_error_naming_it() {
    // R-699
    let message = parse_error(&format!("{UNIVERSE}\n[agent]\nfoo = 1\n"));
    assert!(message.contains("foo"), "{message}");
}

#[test]
fn unknown_key_in_model_is_a_parse_error_naming_it() {
    // R-699
    let message = parse_error(&format!("{UNIVERSE}\n[model]\nfoo = 1\n"));
    assert!(message.contains("foo"), "{message}");
}

#[test]
fn unknown_key_in_tools_is_a_parse_error_naming_it() {
    // R-699
    let message = parse_error(&format!("{UNIVERSE}\n[tools]\nfoo = 1\n"));
    assert!(message.contains("foo"), "{message}");
}
