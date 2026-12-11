//! R-915, R-916: the failure kinds of the secrets loaders (Arch 6.2 "The secrets
//! file", D-197, S1-X15).
#![cfg(unix)]

use std::collections::BTreeMap;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use pt_config::error::ConfigError;
use pt_config::secrets::{load_api_keys, load_source_secrets};

const FAKE_KEY: &str = "FAKE-SOURCE-KEY";

fn write_mode(dir: &Path, body: &str, mode: u32) -> std::path::PathBuf {
    let path = dir.join("secrets.toml");
    std::fs::write(&path, body).expect("write secrets file");
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(mode)).expect("chmod");
    path
}

fn write_secrets(dir: &Path, body: &str) -> std::path::PathBuf {
    write_mode(dir, body, 0o600)
}

fn env_with_path(path: &str) -> BTreeMap<String, String> {
    BTreeMap::from([("PT_SECRETS_FILE".to_string(), path.to_string())])
}

fn env_with_file(path: &Path) -> BTreeMap<String, String> {
    env_with_path(path.to_str().expect("utf8 path"))
}

fn parse_error() -> ConfigError {
    ConfigError::Parse("secrets file is not valid".to_string())
}

fn assert_both_parse_error(body: &str) {
    let dir = tempfile::tempdir().expect("tempdir");
    let env = env_with_file(&write_secrets(dir.path(), body));
    assert_eq!(load_api_keys(&env).expect_err("api keys"), parse_error());
    assert_eq!(
        load_source_secrets(&env).map(|_| ()).expect_err("sources"),
        parse_error()
    );
}

fn assert_text_free_of(err: &ConfigError, needles: &[&str]) {
    let text = format!("{err} {err:?}");
    for needle in needles {
        assert!(!text.contains(needle), "error text holds {needle}: {text}");
    }
}

// R-915
#[test]
fn unknown_top_level_key_is_refused_by_both_loaders() {
    let body = "extra = \"x\"\nkey_id = \"K1\"\nsecret_key = \"S1\"\n";
    assert_both_parse_error(body);
}

// R-915
#[test]
fn unknown_top_level_table_is_refused_by_both_loaders() {
    let body = "key_id = \"K1\"\nsecret_key = \"S1\"\n[other]\na = \"b\"\n";
    assert_both_parse_error(body);
}

// R-915
#[test]
fn environment_keys_do_not_rescue_load_source_secrets_from_an_unknown_key() {
    let dir = tempfile::tempdir().expect("tempdir");
    let body = "extra = \"x\"\nkey_id = \"K1\"\nsecret_key = \"S1\"\n";
    let mut env = env_with_file(&write_secrets(dir.path(), body));
    env.insert("APCA_API_KEY_ID".to_string(), "ENV-K".to_string());
    env.insert("APCA_API_SECRET_KEY".to_string(), "ENV-S".to_string());
    let keys = load_api_keys(&env).expect("environment keys load");
    assert_eq!(keys.key_id.expose(), "ENV-K");
    assert_eq!(keys.secret_key.expose(), "ENV-S");
    assert_eq!(
        load_source_secrets(&env).map(|_| ()).expect_err("sources"),
        parse_error()
    );
}

// R-915
#[test]
fn refusal_of_an_unknown_key_leaks_no_file_text() {
    let dir = tempfile::tempdir().expect("tempdir");
    let body = "extra = \"x\"\nkey_id = \"K1\"\nsecret_key = \"S1\"\n";
    let env = env_with_file(&write_secrets(dir.path(), body));
    let e1 = load_api_keys(&env).expect_err("api keys");
    let e2 = load_source_secrets(&env).map(|_| ()).expect_err("sources");
    assert_text_free_of(&e1, &["K1", "S1", "extra"]);
    assert_text_free_of(&e2, &["K1", "S1", "extra"]);
}

// R-916
#[test]
fn non_string_source_value_gives_the_parse_error() {
    assert_both_parse_error("key_id = \"K1\"\nsecret_key = \"S1\"\n[sources]\nfred = 3\n");
}

// R-916
#[test]
fn non_table_sources_gives_the_parse_error() {
    assert_both_parse_error("key_id = \"K1\"\nsecret_key = \"S1\"\nsources = 3\n");
}

// R-916
#[test]
fn non_string_key_id_gives_the_parse_error() {
    assert_both_parse_error("key_id = 3\nsecret_key = \"S1\"\n");
}

// R-916
#[test]
fn text_that_is_not_toml_gives_the_parse_error() {
    assert_both_parse_error("not toml [");
}

// R-916
#[test]
fn parse_errors_leak_no_key_text() {
    let dir = tempfile::tempdir().expect("tempdir");
    let body = "key_id = \"K1\"\nsecret_key = \"S1\"\n[sources]\nfred = 3\n";
    let env = env_with_file(&write_secrets(dir.path(), body));
    let e1 = load_api_keys(&env).expect_err("api keys");
    let e2 = load_source_secrets(&env).map(|_| ()).expect_err("sources");
    for e in [&e1, &e2] {
        assert_text_free_of(e, &[FAKE_KEY, "K1", "S1"]);
    }
}

// R-916
#[test]
fn empty_secrets_file_variable_gives_empty_map_and_missing_credentials() {
    let env = env_with_path("");
    let map = load_source_secrets(&env).expect("empty map");
    assert!(map.is_empty());
    assert_eq!(
        load_api_keys(&env).expect_err("api keys"),
        ConfigError::MissingCredentials
    );
}

// R-916
#[test]
fn missing_secrets_file_gives_io_error_from_both_loaders() {
    let dir = tempfile::tempdir().expect("tempdir");
    let missing = dir.path().join("absent.toml");
    let env = env_with_file(&missing);
    assert!(matches!(
        load_api_keys(&env).expect_err("api keys"),
        ConfigError::Io(_)
    ));
    assert!(matches!(
        load_source_secrets(&env).map(|_| ()).expect_err("sources"),
        ConfigError::Io(_)
    ));
}

// R-916
#[test]
fn open_file_mode_gives_insecure_secrets_file_without_the_key() {
    let dir = tempfile::tempdir().expect("tempdir");
    let body = format!("[sources]\nfred = \"{FAKE_KEY}\"\n");
    let env = env_with_file(&write_mode(dir.path(), &body, 0o644));
    let err = load_source_secrets(&env).map(|_| ()).expect_err("sources");
    assert!(
        matches!(err, ConfigError::InsecureSecretsFile(_)),
        "got {err:?}"
    );
    assert_text_free_of(&err, &[FAKE_KEY]);
}

// R-916
#[test]
fn sources_only_file_loads_sources_but_api_keys_give_the_parse_error() {
    let dir = tempfile::tempdir().expect("tempdir");
    let body = format!("[sources]\nfred = \"{FAKE_KEY}\"\n");
    let env = env_with_file(&write_secrets(dir.path(), &body));
    let map = load_source_secrets(&env).expect("sources load");
    assert_eq!(map.len(), 1);
    assert_eq!(map["fred"].expose(), FAKE_KEY);
    let err = load_api_keys(&env).expect_err("api keys");
    assert_eq!(err, parse_error());
    assert_text_free_of(&err, &[FAKE_KEY]);
}

// R-916
#[test]
fn empty_key_id_gives_missing_credentials_and_an_empty_source_map() {
    let dir = tempfile::tempdir().expect("tempdir");
    let env = env_with_file(&write_secrets(
        dir.path(),
        "key_id = \"\"\nsecret_key = \"S1\"\n",
    ));
    let err = load_api_keys(&env).expect_err("api keys");
    assert_eq!(err, ConfigError::MissingCredentials);
    assert_text_free_of(&err, &["S1"]);
    assert!(load_source_secrets(&env).expect("sources").is_empty());
}
