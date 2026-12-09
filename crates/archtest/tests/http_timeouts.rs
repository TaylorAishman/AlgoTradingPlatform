//! Policy test: every HTTP agent builder sets a total timeout (R-574; ST-29, D-35).

use std::fs;
use std::path::{Path, PathBuf};

fn builder() -> String {
    ["Agent::config", "_builder()"].concat()
}

fn timeout_call() -> String {
    [".timeout_", "global(Some("].concat()
}

fn build_call() -> String {
    [".bui", "ld()"].concat()
}

fn strip_ws(text: &str) -> String {
    text.chars().filter(|c| !c.is_whitespace()).collect()
}

/// For each `(path, text)`, finds every builder and checks the timeout call lies before the
/// next build call. Returns the paths holding builders, or the first violation.
fn check(files: &[(String, String)]) -> Result<Vec<String>, String> {
    let (builder, timeout, build) = (builder(), timeout_call(), build_call());
    let mut holders = Vec::new();
    for (path, text) in files {
        let flat = strip_ws(text);
        let mut rest = flat.as_str();
        while let Some(i) = rest.find(&builder) {
            let after = &rest[i + builder.len()..];
            let end = after
                .find(&build)
                .ok_or_else(|| format!("{path}: builder without a build call"))?;
            if !after[..end].contains(&timeout) {
                return Err(format!("{path}: agent builder sets no total timeout"));
            }
            if !holders.contains(path) {
                holders.push(path.clone());
            }
            rest = &after[end..];
        }
    }
    Ok(holders)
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

// R-574: the scan finds exactly three builders, each with a total timeout.
#[test]
fn every_agent_builder_sets_a_total_timeout() {
    let mut holders = check(&workspace_sources()).expect("every builder sets a timeout");
    holders.sort();
    assert_eq!(
        holders,
        vec![
            "crates/alpaca/src/http.rs".to_string(),
            "crates/model/src/client.rs".to_string(),
            "crates/ops/src/alert.rs".to_string()
        ]
    );
}

// R-574 self-test: a builder sample without the call is rejected.
#[test]
fn self_test_rejects_a_builder_without_the_timeout() {
    let sample = (
        "crates/x/src/lib.rs".to_string(),
        "fn f() { let a = ureq::Agent::config_builder().max_redirects(0).build(); }".to_string(),
    );
    let err = check(&[sample]).unwrap_err();
    assert_eq!(
        err,
        "crates/x/src/lib.rs: agent builder sets no total timeout"
    );
}

// R-574 self-test: a timeout set only after the build call does not count.
#[test]
fn self_test_rejects_a_timeout_after_the_build_call() {
    let sample = (
        "crates/x/src/lib.rs".to_string(),
        "let a = Agent::config_builder().build(); let b = c.timeout_global(Some(d)).build();"
            .to_string(),
    );
    assert!(check(&[sample]).is_err());
}

// R-574 self-test: a builder with the call before its build is accepted.
#[test]
fn self_test_accepts_a_builder_with_the_timeout() {
    let sample = (
        "crates/x/src/lib.rs".to_string(),
        "Agent::config_builder()\n    .timeout_global(Some(t))\n    .build()".to_string(),
    );
    assert_eq!(
        check(&[sample]),
        Ok(vec!["crates/x/src/lib.rs".to_string()])
    );
}
