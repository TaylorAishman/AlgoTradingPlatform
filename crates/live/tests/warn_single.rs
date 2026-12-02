//! R-657 (D-103): `pt-live` raises the warnings of `settle` and `rebalance`
//! through one helper in `context.rs`.

use std::fs;
use std::path::Path;

/// Occurrences of `needle` per file name, for every `.rs` file below `dir`.
fn count(dir: &Path, needle: &str, found: &mut Vec<(String, usize)>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            count(&path, needle, found);
        } else if path.extension().is_some_and(|e| e == "rs") {
            let n = fs::read_to_string(&path).unwrap().matches(needle).count();
            if n > 0 {
                let name = path.file_name().unwrap().to_string_lossy().into_owned();
                found.push((name, n));
            }
        }
    }
}

fn scan(needle: &str) -> Vec<(String, usize)> {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut found = Vec::new();
    count(&src, needle, &mut found);
    found.sort();
    found
}

// R-657: the call of the alert helper appears once, in context.rs.
#[test]
fn try_alert_call_appears_once_in_context() {
    let needle = format!("{}{}", ".try_", "alert(");
    assert_eq!(scan(&needle), vec![("context.rs".to_string(), 1)]);
}

// R-657: the helper is defined once, in context.rs.
#[test]
fn warn_fn_is_defined_once_in_context() {
    let needle = format!("{}{}", "fn wa", "rn(");
    assert_eq!(scan(&needle), vec![("context.rs".to_string(), 1)]);
}

// R-657: neither rebalance.rs nor settle.rs names the ops error type.
#[test]
fn ops_error_is_absent_from_rebalance_and_settle() {
    let needle = format!("{}{}", "Ops", "Error");
    let hits: Vec<String> = scan(&needle)
        .into_iter()
        .map(|(name, _)| name)
        .filter(|n| n == "rebalance.rs" || n == "settle.rs")
        .collect();
    assert_eq!(hits, Vec::<String>::new());
}
