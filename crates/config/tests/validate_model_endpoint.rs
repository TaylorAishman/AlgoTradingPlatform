//! C33 (R-892, D-181): `parse` leaves the loopback rule of `model.endpoint`
//! to the model client and refuses an empty `model.path`.

use pt_config::config::parse;
use pt_config::error::ConfigError;

const UNIVERSE: &str =
    "[[universe]]\nsymbol = \"SPY\"\nasset_class = \"equity\"\nshortable = true\n";

const SHA: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

/// A config with `[model]` holding the acceptance-check keys and `extra`.
fn config(enabled: bool, extra: &str) -> String {
    let agent = if enabled {
        "[agent]\nenabled = true\ntools = [\"tsmom-v1\"]\n"
    } else {
        "[agent]\nenabled = false\n"
    };
    format!(
        "{UNIVERSE}\n{agent}\n[model]\nname = \"m\"\nweights_sha256 = \"{SHA}\"\n\
         training_cutoff = \"2024-01-31\"\n{extra}"
    )
}

#[test]
fn non_loopback_endpoint_parses_and_is_kept_verbatim() {
    // R-892, D-181
    let cfg = parse(&config(true, "endpoint = \"https://api.example.com\"\n")).expect("parses");
    assert_eq!(cfg.model.endpoint, "https://api.example.com");
}

#[test]
fn loopback_endpoint_parses() {
    // R-892, D-181
    let cfg = parse(&config(true, "endpoint = \"http://127.0.0.1:8080\"\n")).expect("parses");
    assert_eq!(cfg.model.endpoint, "http://127.0.0.1:8080");
}

fn empty_path_names_key(enabled: bool) {
    let text = config(
        enabled,
        "endpoint = \"http://127.0.0.1:8080\"\npath = \"\"\n",
    );
    match parse(&text) {
        Err(ConfigError::Invalid(message)) => {
            assert!(message.contains("model.path"), "not named in: {message}");
        }
        other => panic!("expected Invalid naming model.path, got {other:?}"),
    }
}

#[test]
fn empty_path_is_invalid_when_agent_enabled() {
    // R-892
    empty_path_names_key(true);
}

#[test]
fn empty_path_is_invalid_when_agent_disabled() {
    // R-892
    empty_path_names_key(false);
}

#[test]
fn slash_path_parses() {
    // R-892
    let text = config(true, "endpoint = \"http://127.0.0.1:8080\"\npath = \"/\"\n");
    let cfg = parse(&text).expect("parses");
    assert_eq!(cfg.model.path, "/");
}
