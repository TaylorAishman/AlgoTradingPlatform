//! R-708: `load_source_secrets` reads the optional `[sources]` table of the
//! secrets file named by `PT_SECRETS_FILE`.
#![cfg(unix)]

use std::collections::BTreeMap;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use pt_config::error::ConfigError;
use pt_config::secrets::{load_api_keys, load_source_secrets};

const FAKE_KEY: &str = "FAKE-SOURCE-KEY";
const HEAD: &str = "key_id = \"K2\"\nsecret_key = \"S2\"\n";

fn write_secrets(dir: &Path, body: &str) -> std::path::PathBuf {
    let path = dir.join("secrets.toml");
    std::fs::write(&path, body).expect("write secrets file");
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600)).expect("chmod 0600");
    path
}

fn env_with_file(path: &Path) -> BTreeMap<String, String> {
    BTreeMap::from([(
        "PT_SECRETS_FILE".to_string(),
        path.to_str().expect("utf8 path").to_string(),
    )])
}

// R-708
#[test]
fn sources_table_gives_one_entry_exposing_the_key() {
    let dir = tempfile::tempdir().expect("tempdir");
    let body = format!("{HEAD}[sources]\nfred = \"{FAKE_KEY}\"\n");
    let env = env_with_file(&write_secrets(dir.path(), &body));
    let map = load_source_secrets(&env).expect("source secrets load");
    assert_eq!(map.len(), 1);
    assert_eq!(map["fred"].expose(), FAKE_KEY);
}

// R-708
#[test]
fn api_keys_still_load_from_a_file_with_a_sources_table() {
    let dir = tempfile::tempdir().expect("tempdir");
    let body = format!("{HEAD}[sources]\nfred = \"{FAKE_KEY}\"\n");
    let env = env_with_file(&write_secrets(dir.path(), &body));
    let keys = load_api_keys(&env).expect("api keys load");
    assert_eq!(keys.key_id.expose(), "K2");
    assert_eq!(keys.secret_key.expose(), "S2");
}

// R-708
#[test]
fn no_sources_table_gives_an_empty_map() {
    let dir = tempfile::tempdir().expect("tempdir");
    let env = env_with_file(&write_secrets(dir.path(), HEAD));
    let map = load_source_secrets(&env).expect("source secrets load");
    assert!(map.is_empty());
}

// R-708
#[test]
fn no_secrets_file_variable_gives_an_empty_map() {
    let map = load_source_secrets(&BTreeMap::new()).expect("empty environment is fine");
    assert!(map.is_empty());
}

// R-708
#[test]
fn a_non_string_source_value_is_a_parse_error_without_any_key() {
    let dir = tempfile::tempdir().expect("tempdir");
    let body = format!("{HEAD}[sources]\nother = \"{FAKE_KEY}\"\nfred = 3\n");
    let env = env_with_file(&write_secrets(dir.path(), &body));
    let err = load_source_secrets(&env).unwrap_err();
    assert!(matches!(err, ConfigError::Parse(_)), "got {err:?}");
    assert!(!err.to_string().contains(FAKE_KEY), "leaked: {err}");
}

// R-708
#[test]
fn a_second_unknown_top_level_key_is_rejected_by_both_loaders() {
    let dir = tempfile::tempdir().expect("tempdir");
    let body = format!("{HEAD}extra = \"x\"\n[sources]\nfred = \"{FAKE_KEY}\"\n");
    let env = env_with_file(&write_secrets(dir.path(), &body));
    let keys_err = load_api_keys(&env).unwrap_err();
    assert!(
        matches!(keys_err, ConfigError::Parse(_)),
        "got {keys_err:?}"
    );
    let src_err = load_source_secrets(&env).unwrap_err();
    assert!(matches!(src_err, ConfigError::Parse(_)), "got {src_err:?}");
    assert!(!src_err.to_string().contains(FAKE_KEY), "leaked: {src_err}");
}

// R-708
#[test]
fn debug_of_the_map_does_not_contain_the_key() {
    let dir = tempfile::tempdir().expect("tempdir");
    let body = format!("{HEAD}[sources]\nfred = \"{FAKE_KEY}\"\n");
    let env = env_with_file(&write_secrets(dir.path(), &body));
    let map = load_source_secrets(&env).expect("source secrets load");
    let shown = format!("{:?}", map);
    assert!(!shown.contains(FAKE_KEY), "leaked: {shown}");
    assert!(shown.contains("fred"), "entry missing: {shown}");
}

// R-708: environment keys mode; the Alpaca keys come from the environment and
// the secrets file holds only the `[sources]` table.
#[test]
fn a_file_with_only_a_sources_table_loads_beside_environment_keys() {
    let dir = tempfile::tempdir().expect("tempdir");
    let body = format!("[sources]\nfred = \"{FAKE_KEY}\"\nnews = \"FAKE-NEWS-KEY\"\n");
    let mut env = env_with_file(&write_secrets(dir.path(), &body));
    env.insert("APCA_API_KEY_ID".to_string(), "ENV-K".to_string());
    env.insert("APCA_API_SECRET_KEY".to_string(), "ENV-S".to_string());
    let map = load_source_secrets(&env).expect("source secrets load");
    assert_eq!(map.len(), 2);
    assert_eq!(map["fred"].expose(), FAKE_KEY);
    assert_eq!(map["news"].expose(), "FAKE-NEWS-KEY");
    let keys = load_api_keys(&env).expect("api keys load from the environment");
    assert_eq!(keys.key_id.expose(), "ENV-K");
    assert_eq!(keys.secret_key.expose(), "ENV-S");
}
