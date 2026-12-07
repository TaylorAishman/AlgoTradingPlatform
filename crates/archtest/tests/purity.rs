//! Policy tests for purity and error enums (R-623: ST-08, ST-09, ST-18).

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

/// Every `.rs` file under `crates/*/src`, as (path relative to `crates/` with `/`, text).
fn src_files() -> Vec<(String, String)> {
    let base = crates_dir();
    let mut all = Vec::new();
    for entry in fs::read_dir(&base).expect("crates dir") {
        let src = entry.expect("dir entry").path().join("src");
        if src.is_dir() {
            rs_files(&src, &mut all);
        }
    }
    let mut out: Vec<(String, String)> = all
        .iter()
        .map(|p| {
            let rel = p
                .strip_prefix(&base)
                .expect("under crates dir")
                .components()
                .map(|c| c.as_os_str().to_string_lossy().into_owned())
                .collect::<Vec<_>>()
                .join("/");
            let text =
                fs::read_to_string(p).unwrap_or_else(|e| panic!("read {}: {e}", p.display()));
            (rel, text)
        })
        .collect();
    out.sort();
    out
}

const PURE_DIRS: [&str; 9] = [
    "core/src/",
    "calendar/src/",
    "strategy/src/",
    "portfolio/src/",
    "risk/src/",
    "engine/src/",
    "vector/src/",
    "stats/src/",
    "text/src/",
];

/// Pure files of the ingestion and agent crates (standards.md section 3).
const PURE_FILES: [&str; 8] = [
    "agent/src/bundle.rs",
    "agent/src/proposal.rs",
    "agent/src/toolspec.rs",
    "agent/src/blend.rs",
    "agent/src/agent_id.rs",
    "agent/src/prompt.rs",
    "sources/src/extract.rs",
    "sources/src/template.rs",
];

/// Pure modules: every file in the pure crates except `core/src/clock.rs`, plus `PURE_FILES`.
fn is_pure(rel: &str) -> bool {
    rel != "core/src/clock.rs"
        && (PURE_FILES.contains(&rel) || PURE_DIRS.iter().any(|d| rel.starts_with(d)))
}

const IMPURE: [&str; 10] = [
    "std::fs",
    "std::net",
    "std::env",
    "std::process",
    "std::thread",
    "Utc::now",
    "Instant::now",
    "SystemTime",
    "rusqlite",
    "ureq",
];

const SHARED_STATE: [&str; 9] = [
    "static mut",
    "OnceLock",
    "LazyLock",
    "Mutex",
    "RwLock",
    "RefCell",
    "Cell<",
    "thread_local!",
    "Atomic",
];

/// Non-comment lines of `text`.
fn code_lines(text: &str) -> impl Iterator<Item = &str> {
    text.lines().filter(|l| !l.trim_start().starts_with("//"))
}

/// The first token of `tokens` found in the code of `text`.
fn find_token<'a>(text: &str, tokens: &[&'a str]) -> Option<&'a str> {
    code_lines(text).find_map(|l| tokens.iter().copied().find(|t| l.contains(t)))
}

fn offenders(tokens: &[&str]) -> Vec<String> {
    src_files()
        .into_iter()
        .filter(|(rel, _)| is_pure(rel))
        .filter_map(|(rel, text)| find_token(&text, tokens).map(|t| format!("{rel}: {t}")))
        .collect()
}

#[test]
fn pure_modules_import_no_io_clock_or_environment() {
    let bad = offenders(&IMPURE);
    assert!(
        bad.is_empty(),
        "ST-08: impure item in a pure module: {bad:?}"
    );
}

#[test]
fn pure_modules_hold_no_shared_state() {
    let bad = offenders(&SHARED_STATE);
    assert!(
        bad.is_empty(),
        "ST-09: shared state in a pure module: {bad:?}"
    );
}

#[test]
fn purity_scan_accepts_clean_and_rejects_impure() {
    let clean = "// uses std::fs in a comment\nfn f() -> u64 { 1 }";
    assert_eq!(find_token(clean, &IMPURE), None);
    assert_eq!(find_token(clean, &SHARED_STATE), None);
    let clock = "fn f() { let _ = Utc::now(); }";
    assert_eq!(find_token(clock, &IMPURE), Some("Utc::now"));
    let state = "static CACHE: Mutex<u8> = todo();";
    assert_eq!(find_token(state, &SHARED_STATE), Some("Mutex"));
}

#[test]
fn purity_scope_excludes_clock_and_impure_crates() {
    assert!(is_pure("risk/src/pretrade.rs"));
    assert!(is_pure("core/src/money.rs"));
    assert!(!is_pure("core/src/clock.rs"));
    assert!(!is_pure("store/src/db.rs"));
}

#[test]
fn purity_scope_covers_new_crate_pure_files() {
    assert!(is_pure("text/src/anything.rs"));
    for f in PURE_FILES {
        assert!(is_pure(f), "{f}");
    }
    assert!(!is_pure("agent/src/run.rs"));
    assert!(!is_pure("sources/src/fetch.rs"));
    let sample = "fn f() { let _ = Utc::now(); }";
    let flagged = |rel: &str| is_pure(rel) && find_token(sample, &IMPURE).is_some();
    assert!(flagged("agent/src/bundle.rs"));
    assert!(!flagged("agent/src/run.rs"));
}

/// Names of `enum <Name>Error` declarations in `text`, with the derive list above each.
fn error_enums(text: &str) -> Vec<(String, String)> {
    let lines: Vec<&str> = text.lines().collect();
    let mut found = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        let t = line.trim_start();
        let t = match t.strip_prefix("pub(") {
            Some(scoped) => scoped.split_once(") ").map_or(t, |(_, rest)| rest),
            None => t.strip_prefix("pub ").unwrap_or(t),
        };
        let Some(rest) = t.strip_prefix("enum ") else {
            continue;
        };
        let name: String = rest
            .chars()
            .take_while(|c| c.is_alphanumeric() || *c == '_')
            .collect();
        if !name.ends_with("Error") {
            continue;
        }
        let mut derive = String::new();
        let mut j = i;
        while j > 0 && lines[j - 1].trim_start().starts_with("#[") {
            j -= 1;
            derive.push_str(lines[j]);
        }
        found.push((name, derive));
    }
    found
}

/// Violations of ST-18 over `(relative path, text)` pairs.
fn error_enum_violations(files: &[(String, String)]) -> Vec<String> {
    let mut bad = Vec::new();
    let mut per_crate: std::collections::BTreeMap<String, usize> = Default::default();
    for (rel, text) in files {
        let krate = rel.split('/').next().unwrap_or("").to_string();
        for (name, derive) in error_enums(text) {
            *per_crate.entry(krate.clone()).or_default() += 1;
            if !rel.ends_with("/src/error.rs") || rel.matches('/').count() != 2 {
                bad.push(format!("{rel}: {name} is not in src/error.rs"));
            }
            if !derive.contains("Error") {
                bad.push(format!("{rel}: {name} does not derive Error"));
            }
        }
    }
    for (krate, n) in per_crate {
        if n > 1 {
            bad.push(format!("{krate}: {n} error enums"));
        }
    }
    bad
}

#[test]
fn each_crate_has_one_error_enum_in_error_rs() {
    let bad = error_enum_violations(&src_files());
    assert!(bad.is_empty(), "ST-18: {bad:?}");
}

#[test]
fn error_scan_accepts_clean_and_rejects_violations() {
    let good = "#[derive(Debug, Error)]\npub enum FooError {\n    A,\n}\n";
    let file = |p: &str, t: &str| vec![(p.to_string(), t.to_string())];
    assert!(error_enum_violations(&file("foo/src/error.rs", good)).is_empty());
    let misplaced = error_enum_violations(&file("foo/src/lib.rs", good));
    assert_eq!(misplaced.len(), 1);
    for vis in ["pub(crate) ", "pub(super) ", "pub(in crate::a) "] {
        let scoped = good.replace("pub ", vis);
        assert_eq!(
            error_enum_violations(&file("foo/src/lib.rs", &scoped)).len(),
            1,
            "{vis}"
        );
    }
    let no_derive = "#[derive(Debug)]\npub enum FooError {\n    A,\n}\n";
    assert_eq!(
        error_enum_violations(&file("foo/src/error.rs", no_derive)).len(),
        1
    );
    let two = format!("{good}{}", good.replace("FooError", "BarError"));
    assert_eq!(
        error_enum_violations(&file("foo/src/error.rs", &two)).len(),
        1
    );
}
