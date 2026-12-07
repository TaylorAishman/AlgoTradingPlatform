//! Policy test: only `pt-mock-alpaca` and `pt-mock-model` keep a crate-level clippy exemption (R-552 clause b, R-683).

use std::fs;
use std::path::{Path, PathBuf};

const MOCK_LIB: &str = "crates/mock-alpaca/src/lib.rs";
const MODEL_MOCK_LIB: &str = "crates/mock-model/src/lib.rs";

fn is_mock_root(path: &str) -> bool {
    path == MOCK_LIB || path == MODEL_MOCK_LIB
}

/// The attribute prefix, built in pieces so this file never holds it whole.
fn needle() -> String {
    ["#!", "[allow(", "clippy", "::"].concat()
}

fn strip_ws(text: &str) -> String {
    text.chars().filter(|c| !c.is_whitespace()).collect()
}

/// Checks `(workspace-relative path, text)` pairs for the crate-level clippy exemption.
/// The mock-alpaca `lib.rs` must hold it, the mock-model `lib.rs` may hold it (R-683), and
/// both may name only `clippy::expect_used`. Any other file holding it is rejected.
fn check(files: &[(String, String)]) -> Result<(), String> {
    let needle = needle();
    let mut holders = Vec::new();
    for (path, text) in files {
        let flat = strip_ws(text);
        let mut rest = flat.as_str();
        let mut any = false;
        while let Some(i) = rest.find(&needle) {
            any = true;
            let after = &rest[i + needle.len()..];
            if is_mock_root(path) && !after.starts_with("expect_used)]") {
                return Err(format!(
                    "{path} names a lint other than clippy::expect_used"
                ));
            }
            rest = after;
        }
        if any {
            holders.push(path.clone());
        }
    }
    let ok = holders == [MOCK_LIB.to_string()]
        || holders == [MOCK_LIB.to_string(), MODEL_MOCK_LIB.to_string()]
        || holders == [MODEL_MOCK_LIB.to_string(), MOCK_LIB.to_string()];
    if !ok {
        return Err(format!(
            "attribute found in {holders:?}, want only {MOCK_LIB} and optionally {MODEL_MOCK_LIB}"
        ));
    }
    Ok(())
}

fn collect_rs(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).unwrap_or_else(|e| panic!("read {}: {e}", dir.display())) {
        let path = entry.expect("dir entry").path();
        if path.is_dir() {
            collect_rs(&path, out);
        } else if path.extension().and_then(|e| e.to_str()) == Some("rs") {
            out.push(path);
        }
    }
}

fn workspace_sources() -> Vec<(String, String)> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..");
    let mut out = Vec::new();
    for entry in fs::read_dir(root.join("crates")).expect("crates dir") {
        let src = entry.expect("dir entry").path().join("src");
        if !src.is_dir() {
            continue;
        }
        let mut paths = Vec::new();
        collect_rs(&src, &mut paths);
        for p in paths {
            let rel = p
                .strip_prefix(root.join("crates"))
                .expect("under crates")
                .components()
                .map(|c| c.as_os_str().to_string_lossy().into_owned())
                .collect::<Vec<_>>()
                .join("/");
            let text = fs::read_to_string(&p).unwrap_or_else(|e| panic!("{rel}: {e}"));
            out.push((format!("crates/{rel}"), text));
        }
    }
    assert!(!out.is_empty(), "no sources found");
    out
}

fn mock_sample() -> (String, String) {
    (
        MOCK_LIB.to_string(),
        "#![allow(clippy::expect_used)]\n".to_string(),
    )
}

// R-552 (b), R-683: the workspace has the attribute only in the mock-alpaca lib.rs and,
// optionally, the mock-model lib.rs.
#[test]
fn only_the_mock_crates_keep_a_crate_level_clippy_exemption() {
    assert_eq!(check(&workspace_sources()), Ok(()));
}

// R-552 self-test: the mock's single expect_used attribute is accepted.
#[test]
fn self_test_accepts_the_mock_attribute() {
    assert_eq!(check(&[mock_sample()]), Ok(()));
}

// R-552 self-test: the attribute in crates/risk/src/lib.rs is rejected.
#[test]
fn self_test_rejects_the_attribute_in_risk_lib() {
    let risk = (
        "crates/risk/src/lib.rs".to_string(),
        "#![allow(clippy::expect_used)]\n".to_string(),
    );
    let err = check(&[mock_sample(), risk]).unwrap_err();
    assert!(err.contains("crates/risk/src/lib.rs"), "{err}");
}

// R-552 self-test: `panic` in crates/mock-alpaca/src/routes.rs is rejected.
#[test]
fn self_test_rejects_panic_attribute_in_mock_routes() {
    let routes = (
        "crates/mock-alpaca/src/routes.rs".to_string(),
        "#![allow(clippy::panic)]\n".to_string(),
    );
    let err = check(&[mock_sample(), routes]).unwrap_err();
    assert!(err.contains("crates/mock-alpaca/src/routes.rs"), "{err}");
}

// R-552 self-test: an item-level allow is outside the scan.
#[test]
fn self_test_accepts_item_level_allow() {
    let item = (
        "crates/risk/src/lib.rs".to_string(),
        "#[allow(clippy::too_many_arguments)]\nfn f() {}\n".to_string(),
    );
    assert_eq!(check(&[mock_sample(), item]), Ok(()));
}

// R-552 edge row: whitespace inside the attribute does not hide it.
#[test]
fn self_test_rejects_attribute_with_inner_whitespace() {
    let spaced = (
        "crates/risk/src/lib.rs".to_string(),
        "# ! [ allow ( clippy :: panic ) ]\n".to_string(),
    );
    let err = check(&[mock_sample(), spaced]).unwrap_err();
    assert!(err.contains("crates/risk/src/lib.rs"), "{err}");
}

// R-552 (b): the mock's attribute must name no other lint.
#[test]
fn self_test_rejects_mock_attribute_naming_another_lint() {
    let wide = (
        MOCK_LIB.to_string(),
        "#![allow(clippy::expect_used, clippy::panic)]\n".to_string(),
    );
    assert!(check(&[wide]).is_err());
}

// R-683: the mock-model crate root may hold the expect_used exemption.
#[test]
fn self_test_accepts_the_mock_model_attribute() {
    let model_mock = (
        MODEL_MOCK_LIB.to_string(),
        "#![allow(clippy::expect_used)]\n".to_string(),
    );
    assert_eq!(check(&[mock_sample(), model_mock]), Ok(()));
}

// R-683: the attribute in crates/model/src/lib.rs is rejected.
#[test]
fn self_test_rejects_the_attribute_in_model_lib() {
    let model = (
        "crates/model/src/lib.rs".to_string(),
        "#![allow(clippy::expect_used)]\n".to_string(),
    );
    let err = check(&[mock_sample(), model]).unwrap_err();
    assert!(err.contains("crates/model/src/lib.rs"), "{err}");
}

// R-683: `panic` in crates/mock-model/src/lib.rs is rejected.
#[test]
fn self_test_rejects_panic_attribute_in_mock_model_lib() {
    let wide = (
        MODEL_MOCK_LIB.to_string(),
        "#![allow(clippy::panic)]\n".to_string(),
    );
    assert!(check(&[mock_sample(), wide]).is_err());
}
