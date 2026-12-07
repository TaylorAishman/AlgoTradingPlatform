//! Policy test for the workspace member list (R-001, R-680, R-682).

use std::collections::BTreeSet;
use std::path::PathBuf;
use std::process::Command;

// R-680: the workspace contains exactly the twenty landed packages and the five new ones.
#[test]
fn workspace_has_exactly_the_twenty_five_packages() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..");
    let out = Command::new(env!("CARGO"))
        .args(["metadata", "--no-deps", "--format-version", "1"])
        .current_dir(root)
        .output()
        .expect("run cargo metadata");
    assert!(out.status.success(), "cargo metadata failed");
    let meta: serde_json::Value = serde_json::from_slice(&out.stdout).expect("metadata JSON");
    let actual: BTreeSet<String> = meta["packages"]
        .as_array()
        .expect("packages array")
        .iter()
        .map(|p| p["name"].as_str().expect("package name").to_string())
        .collect();
    let expected: BTreeSet<String> = [
        "pt-archtest",
        "pt-core",
        "pt-calendar",
        "pt-config",
        "pt-store",
        "pt-alpaca",
        "pt-mock-alpaca",
        "pt-data",
        "pt-strategy",
        "pt-portfolio",
        "pt-risk",
        "pt-engine",
        "pt-vector",
        "pt-stats",
        "pt-gate",
        "pt-live",
        "pt-shadow",
        "pt-ops",
        "pt-validate",
        "pt-cli",
        "pt-sources",
        "pt-text",
        "pt-agent",
        "pt-model",
        "pt-mock-model",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    assert_eq!(actual, expected);
}

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
}

// R-682: each of the five new manifests inherits the workspace lints.
#[test]
fn new_manifests_inherit_workspace_lints() {
    for dir in ["sources", "text", "agent", "model", "mock-model"] {
        let path = root().join("crates").join(dir).join("Cargo.toml");
        let text = std::fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
        let doc: toml::Value = toml::from_str(&text).expect("manifest TOML");
        assert_eq!(
            doc.get("lints").and_then(|l| l.get("workspace")),
            Some(&toml::Value::Boolean(true)),
            "crates/{dir}/Cargo.toml lacks [lints] workspace = true"
        );
    }
}

// R-682: four crates hold src/error.rs with an enum; pt-mock-model declares none.
#[test]
fn error_enums_exist_in_four_crates_and_not_in_mock_model() {
    for dir in ["sources", "text", "agent", "model"] {
        let path = root().join("crates").join(dir).join("src").join("error.rs");
        let text = std::fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
        assert_eq!(
            text.matches("pub enum ").count(),
            1,
            "crates/{dir}/src/error.rs must declare exactly one pub enum"
        );
    }
    let src = root().join("crates").join("mock-model").join("src");
    assert!(src.is_dir(), "crates/mock-model/src is missing");
    assert!(!src.join("error.rs").exists(), "pt-mock-model has error.rs");
    for entry in std::fs::read_dir(&src).expect("read mock-model src") {
        let p = entry.expect("entry").path();
        if p.extension().is_some_and(|e| e == "rs") {
            let t = std::fs::read_to_string(&p).expect("read source");
            assert!(!t.contains("enum "), "{} declares an enum", p.display());
        }
    }
}
