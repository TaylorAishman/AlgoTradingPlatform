//! R-571: the dead `LiveError` variant for an exhausted first order must not exist.
//! The behaviour of old 497 (six rejected attempts end `Failed` with one
//! `first_order_exhausted` alert) stays covered by `first_order_exhausted.rs`.

use std::fs;
use std::path::Path;

fn scan(dir: &Path, needle: &str, hits: &mut Vec<String>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            if path.file_name().is_some_and(|n| n == "target") {
                continue;
            }
            scan(&path, needle, hits);
        } else if path.extension().is_some_and(|e| e == "rs") {
            let text = fs::read_to_string(&path).unwrap();
            for (i, line) in text.lines().enumerate() {
                if line.contains(needle) {
                    hits.push(format!("{}:{}", path.display(), i + 1));
                }
            }
        }
    }
}

// R-571: a scan finds no occurrence of the variant name under crates/.
#[test]
fn no_first_order_exhausted_variant_under_crates() {
    // Built in two parts so this file does not contain the name itself.
    let needle = format!("{}{}", "FirstOrder", "Exhausted");
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut hits = Vec::new();
    scan(&crates, &needle, &mut hits);
    assert_eq!(hits, Vec::<String>::new());
}
