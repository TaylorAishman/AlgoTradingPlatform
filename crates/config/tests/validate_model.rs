//! C25 (R-704, D-163, D-129, D-169): `parse` checks the `[model]` ranges
//! always and its required keys only when `agent.enabled`.

use pt_config::config::parse;
use pt_config::error::ConfigError;

const UNIVERSE: &str =
    "[[universe]]\nsymbol = \"SPY\"\nasset_class = \"equity\"\nshortable = true\n";

const SHA: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

fn enabled_with(model_body: &str) -> String {
    format!("{UNIVERSE}\n[agent]\nenabled = true\ntools = [\"tsmom-v1\"]\n\n[model]\n{model_body}")
}

fn full_model(overrides: &[(&str, &str)]) -> String {
    let mut lines = vec![
        ("endpoint", "\"http://127.0.0.1:8080\"".to_string()),
        ("name", "\"m\"".to_string()),
        ("weights_sha256", format!("\"{SHA}\"")),
        ("training_cutoff", "\"2024-01-31\"".to_string()),
    ];
    for (key, value) in overrides {
        lines.retain(|(k, _)| k != key);
        if !value.is_empty() {
            lines.push((key, (*value).to_string()));
        }
    }
    lines.iter().map(|(k, v)| format!("{k} = {v}\n")).collect()
}

fn invalid_naming(text: &str, key: &str) {
    match parse(text) {
        Err(ConfigError::Invalid(message)) => {
            assert!(message.contains(key), "{key} not named in: {message}");
        }
        other => panic!("expected Invalid naming {key}, got {other:?}"),
    }
}

fn parse_error(text: &str) {
    match parse(text) {
        Err(ConfigError::Parse(_)) => {}
        other => panic!("expected ConfigError::Parse, got {other:?}"),
    }
}

#[test]
fn enabled_full_model_parses_with_cutoff_date() {
    // R-704
    let cfg = parse(&enabled_with(&full_model(&[]))).expect("parses");
    assert_eq!(
        cfg.model.training_cutoff.map(|d| d.to_string()),
        Some("2024-01-31".to_string())
    );
}

#[test]
fn enabled_empty_endpoint_is_invalid() {
    // R-704
    let text = enabled_with(&full_model(&[("endpoint", "\"\"")]));
    invalid_naming(&text, "model.endpoint");
}

#[test]
fn enabled_empty_name_is_invalid() {
    // R-704
    let text = enabled_with(&full_model(&[("name", "\"\"")]));
    invalid_naming(&text, "model.name");
}

#[test]
fn enabled_short_weights_hash_is_invalid() {
    // R-704
    let short = format!("\"{}\"", &SHA[..63]);
    let text = enabled_with(&full_model(&[("weights_sha256", &short)]));
    invalid_naming(&text, "model.weights_sha256");
}

#[test]
fn enabled_non_hex_weights_hash_is_invalid() {
    // R-704
    let bad = format!("\"{}g\"", &SHA[..63]);
    let text = enabled_with(&full_model(&[("weights_sha256", &bad)]));
    invalid_naming(&text, "model.weights_sha256");
}

#[test]
fn enabled_without_training_cutoff_is_invalid() {
    // R-704
    let text = enabled_with(&full_model(&[("training_cutoff", "")]));
    invalid_naming(&text, "model.training_cutoff");
}

#[test]
fn disabled_empty_model_parses() {
    // R-704
    parse(&format!("{UNIVERSE}\n[model]\n")).expect("parses");
    parse(UNIVERSE).expect("parses");
}

#[test]
fn ranges_are_checked_when_disabled() {
    // R-704
    let cases = [
        ("seeds = []", "model.seeds"),
        ("seeds = [1, 2, 3, 4, 5, 6, 7, 8, 9]", "model.seeds"),
        ("seeds = [1, 1]", "model.seeds"),
        ("temperature = 2.1", "model.temperature"),
        ("max_tokens = 0", "model.max_tokens"),
        ("timeout_secs = 601", "model.timeout_secs"),
        ("path = \"v1\"", "model.path"),
    ];
    for (line, key) in cases {
        invalid_naming(&format!("{UNIVERSE}\n[model]\n{line}\n"), key);
    }
}

#[test]
fn ranges_are_checked_when_enabled() {
    // R-704
    let text = enabled_with(&format!("{}seeds = [1, 1]\n", full_model(&[])));
    invalid_naming(&text, "model.seeds");
}

#[test]
fn eight_seeds_and_range_bounds_are_accepted() {
    // R-704 edge cases
    for line in [
        "seeds = [1, 2, 3, 4, 5, 6, 7, 8]",
        "seeds = [0]",
        "temperature = 2",
        "temperature = 0",
        "max_tokens = 8192",
        "max_tokens = 1",
        "timeout_secs = 600",
        "timeout_secs = 1",
    ] {
        parse(&format!("{UNIVERSE}\n[model]\n{line}\n")).unwrap_or_else(|e| panic!("{line}: {e}"));
    }
}

#[test]
fn max_tokens_above_8192_is_invalid() {
    // R-704 edge cases (Arch 6.2: 1 to 8192)
    invalid_naming(
        &format!("{UNIVERSE}\n[model]\nmax_tokens = 8193\n"),
        "model.max_tokens",
    );
}

#[test]
fn largest_i64_seed_is_accepted() {
    // R-704 revision 1
    let cfg = parse(&format!(
        "{UNIVERSE}\n[model]\nseeds = [9223372036854775807]\n"
    ))
    .expect("parses");
    assert_eq!(cfg.model.seeds.len(), 1);
    assert_eq!(cfg.model.seeds[0].to_string(), "9223372036854775807");
}

#[test]
fn seed_above_i64_max_is_invalid_naming_seeds() {
    // R-704 revision 1
    invalid_naming(
        &format!("{UNIVERSE}\n[model]\nseeds = [9223372036854775808]\n"),
        "model.seeds",
    );
}

#[test]
fn negative_seed_is_a_parse_error() {
    // R-704 revision 1
    parse_error(&format!("{UNIVERSE}\n[model]\nseeds = [-1]\n"));
}

#[test]
fn unquoted_training_cutoff_is_a_parse_error() {
    // R-704 revision 1, D-169
    parse_error(&format!(
        "{UNIVERSE}\n[model]\ntraining_cutoff = 2024-01-31\n"
    ));
}

#[test]
fn nonexistent_cutoff_date_is_a_parse_error() {
    // R-704 revision 1, D-169
    parse_error(&format!(
        "{UNIVERSE}\n[model]\ntraining_cutoff = \"2024-02-30\"\n"
    ));
}
