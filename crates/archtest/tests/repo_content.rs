//! Policy tests for tracked repository content (R-868).
//!
//! No tracked model or Python file, and every source fixture is marked
//! synthetic in its first 200 bytes.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

const BANNED_SUFFIXES: [&str; 5] = [".py", ".ipynb", ".onnx", ".gguf", ".safetensors"];
const MARK: &str = "synthetic";
const MARK_WINDOW: usize = 200;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
}

fn tracked_files() -> Vec<String> {
    let out = Command::new("git")
        .arg("-C")
        .arg(root())
        .args(["ls-files", "-z"])
        .output()
        .expect("git ls-files runs");
    assert!(out.status.success(), "git ls-files failed");
    String::from_utf8_lossy(&out.stdout)
        .split('\0')
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .collect()
}

fn banned_paths(paths: &[String]) -> Vec<String> {
    paths
        .iter()
        .filter(|p| {
            let lower = p.to_ascii_lowercase();
            BANNED_SUFFIXES.iter().any(|s| lower.ends_with(s))
        })
        .cloned()
        .collect()
}

fn is_source_fixture(path: &str) -> bool {
    let parts: Vec<&str> = path.split('/').collect();
    parts.len() >= 6
        && parts[0] == "crates"
        && parts[2] == "tests"
        && parts[3] == "fixtures"
        && parts[4] == "sources"
}

fn is_marked_synthetic(bytes: &[u8]) -> bool {
    let head = &bytes[..bytes.len().min(MARK_WINDOW)];
    String::from_utf8_lossy(head)
        .to_ascii_lowercase()
        .contains(MARK)
}

/// True when a fixture read result is a violation: the bytes lack the mark, or the
/// read failed for any reason other than a missing file.
fn read_is_violation(result: io::Result<Vec<u8>>) -> bool {
    match result {
        Ok(bytes) => !is_marked_synthetic(&bytes),
        // Deleted in the working tree but still indexed: nothing to scan.
        Err(e) if e.kind() == io::ErrorKind::NotFound => false,
        Err(_) => true,
    }
}

fn unmarked_fixtures(base: &Path, paths: &[String]) -> Vec<String> {
    paths
        .iter()
        .filter(|p| is_source_fixture(p))
        .filter(|p| read_is_violation(fs::read(base.join(p))))
        .cloned()
        .collect()
}

// R-868
#[test]
fn no_tracked_model_or_python_file() {
    let bad = banned_paths(&tracked_files());
    assert!(bad.is_empty(), "tracked model or Python files: {bad:?}");
}

// R-868
#[test]
fn every_source_fixture_is_marked_synthetic() {
    let bad = unmarked_fixtures(&root(), &tracked_files());
    assert!(bad.is_empty(), "fixtures not marked synthetic: {bad:?}");
}

// R-868 self-tests
#[test]
fn self_test_rejects_python_and_model_paths() {
    for p in ["a/b.py", "n.ipynb", "m/x.onnx", "m.gguf", "w/t.safetensors"] {
        assert_eq!(banned_paths(&[p.to_string()]), vec![p.to_string()], "{p}");
    }
    assert!(banned_paths(&["a/b.rs".to_string(), "pyproject.txt".to_string()]).is_empty());
}

// R-868 self-test
#[test]
fn self_test_rejects_fixture_without_the_mark() {
    let dir = std::env::temp_dir().join(format!("pt-repo-content-{}", std::process::id()));
    let fx = dir.join("crates/x/tests/fixtures/sources");
    fs::create_dir_all(&fx).expect("create dir");
    fs::write(fx.join("good.json"), "{\"note\": \"synthetic\"}").expect("write");
    let late = format!("{}synthetic", " ".repeat(MARK_WINDOW));
    fs::write(fx.join("bad.json"), "{}").expect("write");
    fs::write(fx.join("late.json"), late).expect("write");
    let paths: Vec<String> = ["good", "bad", "late"]
        .iter()
        .map(|n| format!("crates/x/tests/fixtures/sources/{n}.json"))
        .collect();
    let bad = unmarked_fixtures(&dir, &paths);
    fs::remove_dir_all(&dir).ok();
    assert_eq!(
        bad,
        vec![paths[1].clone(), paths[2].clone()],
        "only unmarked fixtures are reported"
    );
}

// R-868 self-test: only a missing fixture is skipped; any other read error fails the scan.
#[test]
fn self_test_only_a_missing_fixture_is_skipped() {
    let missing = io::Error::from(io::ErrorKind::NotFound);
    assert!(!read_is_violation(Err(missing)));
    let denied = io::Error::from(io::ErrorKind::PermissionDenied);
    assert!(read_is_violation(Err(denied)));
}

#[test]
fn self_test_fixture_path_shape() {
    assert!(is_source_fixture("crates/a/tests/fixtures/sources/f.json"));
    assert!(!is_source_fixture("crates/a/tests/fixtures/other/f.json"));
}

const BANNED_CRATES: [&str; 10] = [
    "ort",
    "tch",
    "candle-core",
    "burn",
    "pyo3",
    "tokio",
    "async-std",
    "polars",
    "arrow",
    "parquet",
];

fn denied_crates(deny_toml: &str) -> Vec<String> {
    let doc: toml::Value = toml::from_str(deny_toml).expect("deny.toml parses");
    doc.get("bans")
        .and_then(|b| b.get("deny"))
        .and_then(|d| d.as_array())
        .map(|a| {
            a.iter()
                .filter_map(|e| {
                    e.get("name")
                        .or_else(|| e.get("crate"))
                        .and_then(|n| n.as_str())
                        .or_else(|| e.as_str())
                })
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default()
}

fn missing_bans(deny_toml: &str) -> Vec<&'static str> {
    let have = denied_crates(deny_toml);
    BANNED_CRATES
        .iter()
        .copied()
        .filter(|c| !have.iter().any(|h| h == c))
        .collect()
}

// R-869
#[test]
fn deny_toml_bans_the_ten_crates() {
    let text = fs::read_to_string(root().join("deny.toml")).expect("deny.toml readable");
    let missing = missing_bans(&text);
    assert!(
        missing.is_empty(),
        "deny.toml [bans] deny lacks: {missing:?}"
    );
}

// R-869 self-test
#[test]
fn self_test_reports_a_missing_ban() {
    let partial = "[bans]\ndeny = [{ name = \"ort\" }, { name = \"tokio\" }]\n";
    let missing = missing_bans(partial);
    assert_eq!(missing.len(), 8);
    assert!(!missing.contains(&"ort") && !missing.contains(&"tokio"));
    assert_eq!(missing_bans("[bans]\n").len(), 10);
}

const MUTATED_FILES: [&str; 5] = [
    "crates/agent/src/proposal.rs",
    "crates/agent/src/blend.rs",
    "crates/agent/src/stored.rs",
    "crates/calendar/src/cut.rs",
    "crates/store/src/pit.rs",
];

fn missing_mutated(mutants_toml: &str) -> Vec<&'static str> {
    let doc: toml::Value = toml::from_str(mutants_toml).expect("mutants.toml parses");
    let have: Vec<&str> = doc
        .get("examine_globs")
        .and_then(|g| g.as_array())
        .map(|a| a.iter().filter_map(|e| e.as_str()).collect())
        .unwrap_or_default();
    MUTATED_FILES
        .iter()
        .copied()
        .filter(|f| !have.contains(f))
        .collect()
}

// R-871
#[test]
fn mutation_list_holds_the_allocation_files() {
    let text = fs::read_to_string(root().join(".cargo").join("mutants.toml"))
        .expect(".cargo/mutants.toml readable");
    let missing = missing_mutated(&text);
    assert!(missing.is_empty(), "examine_globs lacks: {missing:?}");
}

// R-871 self-test
#[test]
fn self_test_reports_a_missing_mutation_entry() {
    let partial = "examine_globs = [\"crates/agent/src/blend.rs\", \"crates/store/src/pit.rs\"]\n";
    let missing = missing_mutated(partial);
    assert_eq!(missing.len(), 3);
    assert!(!missing.contains(&"crates/agent/src/blend.rs"));
    assert_eq!(missing_mutated("").len(), 5);
}

fn ignored_lines_without_release(workflow: &str) -> (usize, Vec<String>) {
    let lines: Vec<&str> = workflow
        .lines()
        .filter(|l| l.contains("-- --ignored"))
        .collect();
    let bad = lines
        .iter()
        .filter(|l| !l.contains("--release"))
        .map(|l| l.trim().to_string())
        .collect();
    (lines.len(), bad)
}

// R-904
#[test]
fn timing_job_runs_ignored_tests_in_release() {
    let text = fs::read_to_string(root().join(".github").join("workflows").join("t3.yml"))
        .expect(".github/workflows/t3.yml readable");
    let (count, bad) = ignored_lines_without_release(&text);
    assert!(count >= 1, "no line runs `-- --ignored`");
    assert!(
        bad.is_empty(),
        "ignored tests not run with --release: {bad:?}"
    );
}

// R-904 self-test
#[test]
fn self_test_rejects_ignored_run_without_release() {
    let sample = "run: cargo test --workspace --locked -- --ignored\n";
    let (count, bad) = ignored_lines_without_release(sample);
    assert_eq!((count, bad.len()), (1, 1));
    let ok = "run: cargo test --workspace --locked --release -- --ignored\n";
    assert_eq!(ignored_lines_without_release(ok), (1, vec![]));
    assert_eq!(ignored_lines_without_release("").0, 0);
}
