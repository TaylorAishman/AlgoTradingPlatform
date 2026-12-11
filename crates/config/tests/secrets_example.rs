//! R-917 (D-197, D-202): `config/secrets.example.toml` loads through both loaders
//! and holds only placeholder values.
#![cfg(unix)]

use std::collections::BTreeMap;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use pt_config::secrets::{load_api_keys, load_source_secrets};

const EXAMPLE: &str = include_str!("../../../config/secrets.example.toml");

fn env_for(dir: &Path, body: &str) -> BTreeMap<String, String> {
    let path = dir.join("secrets.toml");
    std::fs::write(&path, body).expect("write secrets file");
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600)).expect("chmod");
    BTreeMap::from([(
        "PT_SECRETS_FILE".to_string(),
        path.to_str().expect("utf8 path").to_string(),
    )])
}

fn uncomment_sources(text: &str) -> String {
    let mut out = Vec::new();
    for line in text.lines() {
        match line {
            "# [sources]" => out.push("[sources]"),
            "# example_source = \"YOUR_SOURCE_API_KEY\"" => {
                out.push("example_source = \"YOUR_SOURCE_API_KEY\"")
            }
            other => out.push(other),
        }
    }
    out.join("\n") + "\n"
}

// R-917: the file as shipped.
#[test]
fn example_file_loads_placeholder_keys_and_no_sources() {
    let dir = tempfile::tempdir().expect("tempdir");
    let env = env_for(dir.path(), EXAMPLE);

    let keys = load_api_keys(&env).expect("api keys");
    assert_eq!(keys.key_id.expose(), "YOUR_PAPER_KEY_ID");
    assert_eq!(keys.secret_key.expose(), "YOUR_PAPER_SECRET_KEY");
    assert!(keys.key_id.expose().starts_with("YOUR_"));
    assert!(keys.secret_key.expose().starts_with("YOUR_"));

    let sources = load_source_secrets(&env).expect("sources");
    assert!(sources.is_empty());
}

// R-917: with the two commented lines enabled.
#[test]
fn example_file_with_sources_uncommented_loads_one_placeholder_source() {
    let enabled = uncomment_sources(EXAMPLE);
    assert!(enabled.contains("\n[sources]\n"));
    let dir = tempfile::tempdir().expect("tempdir");
    let env = env_for(dir.path(), &enabled);

    let sources = load_source_secrets(&env).expect("sources");
    assert_eq!(sources.len(), 1);
    let secret = sources.get("example_source").expect("example_source");
    assert_eq!(secret.expose(), "YOUR_SOURCE_API_KEY");
    for value in sources.values() {
        assert!(value.expose().starts_with("YOUR_"));
    }

    let keys = load_api_keys(&env).expect("api keys");
    assert_eq!(keys.key_id.expose(), "YOUR_PAPER_KEY_ID");
    assert_eq!(keys.secret_key.expose(), "YOUR_PAPER_SECRET_KEY");
}
