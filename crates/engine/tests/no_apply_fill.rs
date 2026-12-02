use std::fs;
use std::path::{Path, PathBuf};

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap()
}

fn rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).unwrap_or_else(|e| panic!("read {}: {e}", dir.display())) {
        let path = entry.unwrap().path();
        if path.is_dir() {
            rs_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

// R-601: a scan finds no use of the old method under crates/ (needle built in two parts so
// this file does not match itself).
#[test]
fn no_file_under_crates_mentions_the_old_book_method() {
    let needle = format!("{}_{}", "apply", "fill");
    let mut files = Vec::new();
    rs_files(&workspace_root().join("crates"), &mut files);
    assert!(files.len() > 50, "scan saw only {} files", files.len());
    let hits: Vec<String> = files
        .iter()
        .filter(|p| fs::read_to_string(p).unwrap().contains(&needle))
        .map(|p| p.display().to_string())
        .collect();
    assert!(hits.is_empty(), "found in {hits:?}");
}

// R-552 (a): pt-engine's src/lib.rs holds no crate-level clippy allow.
#[test]
fn engine_lib_has_no_crate_level_clippy_allow() {
    let text =
        fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("src/lib.rs")).unwrap();
    let squeezed: String = text.chars().filter(|c| !c.is_whitespace()).collect();
    assert!(!squeezed.contains("#![allow(clippy::"), "lib.rs: {text}");
}
