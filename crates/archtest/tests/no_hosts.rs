//! Policy test: no source file of `pt-sources`, `pt-model`, `pt-agent` or `pt-text` names a host
//! (R-866, GR-36).
//!
//! A host is named by a URL scheme marker (`http://`, `https://`, `ws://`, `wss://`), in code or in
//! a comment. Hosts come from configuration, never from source. The scan passes while the four
//! directories do not exist.

use std::fs;
use std::path::{Path, PathBuf};

const CRATE_DIRS: [&str; 4] = ["sources", "model", "agent", "text"];
const SCHEMES: [&str; 4] = ["http", "https", "ws", "wss"];

fn crates_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn collect(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).unwrap_or_else(|e| panic!("read {}: {e}", dir.display())) {
        let path = entry.expect("dir entry").path();
        if path.is_dir() {
            collect(&path, out);
        } else if path.extension().and_then(|e| e.to_str()) == Some("rs") {
            out.push(path);
        }
    }
}

/// Returns the scheme markers found in `text`, lowercase-insensitive.
fn hosts_named(text: &str) -> Vec<String> {
    let lower = text.to_lowercase();
    SCHEMES
        .iter()
        .map(|s| format!("{s}://"))
        .filter(|needle| {
            lower.match_indices(needle.as_str()).any(|(i, _)| {
                // The marker must start a scheme word: `ws://` must not match inside `news://`.
                !lower[..i]
                    .chars()
                    .next_back()
                    .is_some_and(|c| c.is_ascii_alphanumeric())
            })
        })
        .collect()
}

fn scanned_files() -> Vec<PathBuf> {
    let mut files = Vec::new();
    for name in CRATE_DIRS {
        let src = crates_dir().join(name).join("src");
        if src.is_dir() {
            collect(&src, &mut files);
        }
    }
    files
}

// R-866
#[test]
fn no_source_file_of_the_four_crates_names_a_host() {
    let mut bad = Vec::new();
    for file in scanned_files() {
        let text = fs::read_to_string(&file).unwrap_or_else(|e| panic!("{}: {e}", file.display()));
        let found = hosts_named(&text);
        if !found.is_empty() {
            bad.push(format!("{}: {found:?}", file.display()));
        }
    }
    assert!(bad.is_empty(), "files naming a host: {bad:#?}");
}

// R-866
#[test]
fn self_test_rejects_a_comment_holding_a_url_scheme() {
    let sample = format!(
        "// fetch from {}://example.org/feed\nfn f() {{}}\n",
        "https"
    );
    assert_eq!(hosts_named(&sample), vec!["https://".to_string()]);
}

// R-866
#[test]
fn self_test_accepts_a_sample_without_a_host() {
    let sample =
        "// hosts come from the config\nfn f(base: &str) -> String { format!(\"{base}/feed\") }\n";
    assert!(hosts_named(sample).is_empty());
}
