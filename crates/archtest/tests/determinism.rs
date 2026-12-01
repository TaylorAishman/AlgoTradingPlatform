//! Policy tests for reproducible tests.
//! R-622, ST-26: a test that asserts on elapsed time or sleeps must be `#[ignore]`d so
//! it runs only in the scheduled T3 job.
//! GR-15, ST-27: a test file that uses the property-test crate takes its runner from
//! `crates/validate/tests/common/prop.rs`.

use std::fs;
use std::path::{Path, PathBuf};

fn crates_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).unwrap_or_else(|e| panic!("read {}: {e}", dir.display())) {
        let path = entry.expect("dir entry").path();
        if path.is_dir() {
            rs_files(&path, out);
        } else if path.extension().and_then(|e| e.to_str()) == Some("rs") {
            out.push(path);
        }
    }
}

/// Names of test functions that use the wall clock without `#[ignore`.
fn offenders(text: &str) -> Vec<String> {
    let lines: Vec<&str> = text.lines().collect();
    let mut found = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        let t = line.trim_start();
        let rest = t.strip_prefix("pub ").unwrap_or(t);
        let rest = rest.strip_prefix("async ").unwrap_or(rest);
        let Some(sig) = rest.strip_prefix("fn ") else {
            continue;
        };
        let name: String = sig
            .chars()
            .take_while(|c| c.is_alphanumeric() || *c == '_')
            .collect();
        let mut attrs = Vec::new();
        let mut j = i;
        while j > 0 && lines[j - 1].trim_start().starts_with("#[") {
            j -= 1;
            attrs.push(lines[j].trim());
        }
        let is_test = attrs
            .iter()
            .any(|a| a.starts_with("#[test") || a.contains("::test"));
        if !is_test || attrs.iter().any(|a| a.starts_with("#[ignore")) {
            continue;
        }
        let mut depth = 0i32;
        let mut opened = false;
        let mut body = String::new();
        'scan: for l in &lines[i..] {
            for ch in l.chars() {
                match ch {
                    '{' => {
                        depth += 1;
                        opened = true;
                    }
                    '}' => depth -= 1,
                    _ => {}
                }
            }
            body.push_str(l);
            body.push('\n');
            if opened && depth <= 0 {
                break 'scan;
            }
        }
        if body.contains(".elapsed()") || body.contains("thread::sleep") {
            found.push(name);
        }
    }
    found
}

/// Every `.rs` file under `crates/*/tests`.
fn test_files() -> Vec<PathBuf> {
    let mut files = Vec::new();
    for entry in fs::read_dir(crates_dir()).expect("crates dir") {
        let tests = entry.expect("dir entry").path().join("tests");
        if tests.is_dir() {
            rs_files(&tests, &mut files);
        }
    }
    assert!(!files.is_empty(), "no test files found");
    files
}

#[test]
fn no_unignored_test_uses_the_wall_clock() {
    let files = test_files();
    let mut bad = Vec::new();
    for f in &files {
        let text = fs::read_to_string(f).unwrap_or_else(|e| panic!("read {}: {e}", f.display()));
        bad.extend(
            offenders(&text)
                .into_iter()
                .map(|n| format!("{}::{n}", f.display())),
        );
    }
    assert!(
        bad.is_empty(),
        "wall-clock tests without #[ignore]: {bad:?}"
    );
}

/// Sample sources are built from pieces so this file does not trip its own scan.
fn sample(attrs: &str, name: &str, call: &str) -> String {
    format!("#[test]\n{attrs}fn {name}() {{\n    {call};\n}}\n")
}

#[test]
fn scan_rejects_a_sample_and_accepts_an_ignored_one() {
    let clock = format!("s.{}()", "elapsed");
    let nap = format!("std::thread::{}(d)", "sleep");
    assert_eq!(
        offenders(&sample("", "slow", &clock)),
        vec!["slow".to_string()]
    );
    assert_eq!(offenders(&sample("", "nap", &nap)), vec!["nap".to_string()]);
    let ignore = "#[ignore = \"T3: wall clock\"]\n";
    assert!(offenders(&sample(ignore, "slow", &clock)).is_empty());
    let helper = format!("fn helper() {{\n    {clock};\n}}\n");
    assert!(offenders(&helper).is_empty());
}

/// The one file that may build a property-test runner itself (ST-27).
const PROP_RUNNER: &str = "validate/tests/common/prop.rs";

/// True when `text` uses the property-test crate but does not take its runner from
/// `common::prop::runner()`, or builds a runner of its own. Needles are built from
/// pieces so this file does not trip its own scan.
fn bypasses_prop_runner(text: &str) -> bool {
    let krate = ["prop", "test"].concat();
    if !text.contains(&krate) {
        return false;
    }
    let shared = ["prop::", "runner()"].concat();
    let own = [
        format!("{krate}!"),
        ["TestRunner::", "new"].concat(),
        ["TestRunner::", "default"].concat(),
    ];
    !text.contains(&shared) || own.iter().any(|o| text.contains(o.as_str()))
}

#[test]
fn property_tests_take_the_shared_runner() {
    let bad: Vec<String> = test_files()
        .into_iter()
        .filter(|f| {
            !f.to_string_lossy()
                .replace('\\', "/")
                .ends_with(PROP_RUNNER)
        })
        .filter(|f| {
            let text =
                fs::read_to_string(f).unwrap_or_else(|e| panic!("read {}: {e}", f.display()));
            bypasses_prop_runner(&text)
        })
        .map(|f| f.display().to_string())
        .collect();
    assert!(
        bad.is_empty(),
        "property tests not using common/prop.rs runner(): {bad:?}"
    );
}

#[test]
fn prop_scan_rejects_own_runners_and_accepts_the_shared_one() {
    let krate = ["prop", "test"].concat();
    let shared = format!(
        "use {krate}::prelude::*;\nlet mut r = common::prop::{}();\n",
        "runner"
    );
    assert!(!bypasses_prop_runner(&shared));
    let own = format!(
        "use {krate}::test_runner::TestRunner;\nlet r = TestRunner::{}();\n",
        "default"
    );
    assert!(bypasses_prop_runner(&own));
    let mac = format!("{krate}! {{ #[test] fn p(x in 0u8..) {{}} }}\n");
    assert!(bypasses_prop_runner(&mac));
    let mixed = format!("{shared}let s = TestRunner::{}(cfg);\n", "new");
    assert!(bypasses_prop_runner(&mixed));
    assert!(!bypasses_prop_runner("fn plain() {}\n"));
}
