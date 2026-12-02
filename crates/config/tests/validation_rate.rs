//! C18 (R-594): `parse` refuses `data.max_requests_per_minute` below 1.

use pt_config::config::{parse, Config};
use pt_config::error::ConfigError;
use pt_config::hash::config_hash;

const UNIVERSE: &str =
    "[[universe]]\nsymbol = \"SPY\"\nasset_class = \"equity\"\nshortable = true\n";

fn try_with(extra: &str) -> Result<Config, ConfigError> {
    parse(&format!("{UNIVERSE}\n{extra}"))
}

#[test]
fn zero_requests_per_minute_is_invalid_and_names_the_key() {
    // R-594
    match try_with("[data]\nmax_requests_per_minute = 0\n") {
        Err(ConfigError::Invalid(m)) => {
            assert!(
                m.contains("data.max_requests_per_minute"),
                "message was: {m}"
            )
        }
        other => panic!("expected ConfigError::Invalid, got {other:?}"),
    }
}

#[test]
fn one_and_larger_request_limits_are_accepted() {
    // R-594 (1, 180, 200, 10000)
    for n in [1u32, 180, 200, 10000] {
        let cfg = try_with(&format!("[data]\nmax_requests_per_minute = {n}\n"))
            .unwrap_or_else(|e| panic!("{n} refused: {e:?}"));
        assert_eq!(cfg.data.max_requests_per_minute, n);
    }
}

#[test]
fn negative_request_limit_is_a_toml_type_error_not_invalid() {
    // R-594 edge case: negative value, TOML type error (unchanged)
    let r = try_with("[data]\nmax_requests_per_minute = -1\n");
    assert!(
        !matches!(r, Ok(_) | Err(ConfigError::Invalid(_))),
        "got {r:?}"
    );
}

#[test]
fn missing_key_defaults_to_180() {
    // R-594
    let cfg = try_with("").expect("parses");
    assert_eq!(cfg.data.max_requests_per_minute, 180);
}

#[test]
fn default_config_hash_is_unchanged() {
    // R-594: the hash a config without the key had before this design
    let h = config_hash(&try_with("").expect("parses"));
    assert_eq!(
        h,
        "b16b7b1f6c2720b171fe614437baa0a97327934b4e8c60b6310b999f34d35365"
    );
}
