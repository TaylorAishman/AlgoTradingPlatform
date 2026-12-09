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

// R-909 (ST-47, D-194, D-195, D-196): the direct-connection calls a builder must hold.
const DIRECT_CALLS: [&str; 2] = [".max_redirects(0)", ".proxy(None)"];

/// For each `(path, text)`, finds every builder span (from the builder call to the next build
/// call, white space removed) and returns the sorted (file, call) pairs the span lacks.
fn missing_direct_calls(files: &[(String, String)]) -> Vec<(String, String)> {
    let (builder, build) = (builder(), build_call());
    let mut missing = Vec::new();
    for (path, text) in files {
        let flat = strip_ws(text);
        let mut rest = flat.as_str();
        while let Some(i) = rest.find(&builder) {
            let after = &rest[i + builder.len()..];
            let end = after.find(&build).unwrap_or(after.len());
            for call in DIRECT_CALLS {
                if !after[..end].contains(call) {
                    missing.push((path.clone(), call.to_string()));
                }
            }
            rest = &after[end..];
        }
    }
    missing.sort();
    missing
}

// R-909: the exact list of pairs still missing at this base. E44, E45 and Q23 remove one pair
// each in the commit that adds the call.
#[test]
fn every_agent_builder_is_direct() {
    let pairs = |list: &[(&str, &str)]| -> Vec<(String, String)> {
        list.iter()
            .map(|(f, c)| (f.to_string(), c.to_string()))
            .collect()
    };
    assert_eq!(
        missing_direct_calls(&workspace_sources()),
        pairs(&[
            ("crates/alpaca/src/http.rs", ".max_redirects(0)"),
            ("crates/alpaca/src/http.rs", ".proxy(None)"),
            ("crates/ops/src/alert.rs", ".proxy(None)"),
        ])
    );
}

fn sample_pairs(text: &str) -> Vec<(String, String)> {
    missing_direct_calls(&[("crates/x/src/lib.rs".to_string(), text.to_string())])
        .into_iter()
        .map(|(_, c)| (String::new(), c))
        .collect()
}

fn calls(list: &[&str]) -> Vec<(String, String)> {
    list.iter()
        .map(|c| (String::new(), c.to_string()))
        .collect()
}

// R-909 self-test: a builder without the proxy call gives that pair.
#[test]
fn self_test_direct_lacks_proxy() {
    let s = "Agent::config_builder().timeout_global(Some(t)).max_redirects(0).build()";
    assert_eq!(sample_pairs(s), calls(&[".proxy(None)"]));
}

// R-909 self-test: a proxy set to a value is not direct.
#[test]
fn self_test_direct_rejects_a_proxy_value() {
    let s = "Agent::config_builder().max_redirects(0).proxy(Some(p)).build()";
    assert_eq!(sample_pairs(s), calls(&[".proxy(None)"]));
}

// R-909 self-test: a redirect limit other than zero is not direct.
#[test]
fn self_test_direct_rejects_a_redirect_limit() {
    let s = "Agent::config_builder().max_redirects(1).proxy(None).build()";
    assert_eq!(sample_pairs(s), calls(&[".max_redirects(0)"]));
}

// R-909 self-test: calls written only after the build do not count.
#[test]
fn self_test_direct_ignores_calls_after_the_build() {
    let s = "Agent::config_builder().build(); x.max_redirects(0).proxy(None)";
    assert_eq!(
        sample_pairs(s),
        calls(&[".max_redirects(0)", ".proxy(None)"])
    );
}

// R-909 self-test: a builder with both calls before the build gives no pair.
#[test]
fn self_test_direct_accepts_both_calls() {
    let s = "Agent::config_builder()\n .max_redirects(0)\n .proxy(None)\n .build()";
    assert_eq!(sample_pairs(s), calls(&[]));
}
