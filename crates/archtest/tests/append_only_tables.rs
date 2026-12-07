//! Policy test: every table of migration 0007 or later is append-only (R-865, GR-34).
//!
//! A table `t` needs a `t_no_update` and a `t_no_delete` trigger, as in
//! `crates/store/migrations/0004_append_only.sql`. Migrations 0001 to 0006 are not scanned.

use std::fs;
use std::path::PathBuf;

const FIRST_SCANNED: u32 = 7;

fn migrations_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../store/migrations")
}

fn migration_number(file_name: &str) -> Option<u32> {
    let digits: String = file_name.chars().take_while(char::is_ascii_digit).collect();
    if digits.is_empty() || !file_name.ends_with(".sql") {
        return None;
    }
    digits.parse().ok()
}

/// True when the file is a migration of number FIRST_SCANNED or later.
fn is_scanned(file_name: &str) -> bool {
    match migration_number(file_name) {
        Some(n) => n >= FIRST_SCANNED,
        None => false,
    }
}

fn words(sql: &str) -> Vec<String> {
    let no_comments: String = sql
        .lines()
        .map(|l| l.split("--").next().unwrap_or(""))
        .collect::<Vec<_>>()
        .join("\n");
    no_comments
        .replace(['(', ')', ';', ',', '"', '`', '[', ']'], " ")
        .split_whitespace()
        .map(str::to_lowercase)
        .collect()
}

/// Returns the problems found in one migration's text, one string each.
fn violations(file: &str, sql: &str) -> Vec<String> {
    let w = words(sql);
    let mut tables = Vec::new();
    let mut triggers = Vec::new();
    for i in 0..w.len() {
        if w[i] != "create" {
            continue;
        }
        let mut j = i + 1;
        if w.get(j).map(String::as_str) == Some("temp")
            || w.get(j).map(String::as_str) == Some("temporary")
        {
            j += 1;
        }
        let kind = w.get(j).map(String::as_str);
        j += 1;
        if w.get(j).map(String::as_str) == Some("if")
            && w.get(j + 1).map(String::as_str) == Some("not")
            && w.get(j + 2).map(String::as_str) == Some("exists")
        {
            j += 3;
        }
        let Some(name) = w.get(j) else { continue };
        match kind {
            Some("table") => tables.push(name.clone()),
            Some("trigger") => triggers.push(name.clone()),
            _ => {}
        }
    }
    let mut out = Vec::new();
    for t in &tables {
        for suffix in ["no_update", "no_delete"] {
            let want = format!("{t}_{suffix}");
            if !triggers.contains(&want) {
                out.push(format!("{file}: table {t} lacks trigger {want}"));
            }
        }
    }
    out
}

// R-865
#[test]
fn tables_of_migration_0007_or_later_have_no_update_and_no_delete_triggers() {
    let dir = migrations_dir();
    let mut bad = Vec::new();
    for entry in fs::read_dir(&dir).unwrap_or_else(|e| panic!("read {}: {e}", dir.display())) {
        let path = entry.expect("dir entry").path();
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .to_string();
        if is_scanned(&name) {
            let sql = fs::read_to_string(&path)
                .unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
            bad.extend(violations(&name, &sql));
        }
    }
    assert!(bad.is_empty(), "append-only violations: {bad:#?}");
}

// R-865
#[test]
fn migrations_0001_to_0006_are_not_scanned() {
    assert_eq!(migration_number("0006_order_events.sql"), Some(6));
    assert!(migration_number("0006_order_events.sql") < Some(FIRST_SCANNED));
    assert_eq!(migration_number("0007_x.sql"), Some(7));
    assert_eq!(migration_number("notes.md"), None);
}

// R-865
#[test]
fn self_test_scan_skips_0006_and_scans_0007() {
    assert!(!is_scanned("0001_init.sql"));
    assert!(!is_scanned("0006_order_events.sql"));
    assert!(is_scanned("0007_x.sql"));
    assert!(is_scanned("0012_x.sql"));
    assert!(!is_scanned("0007_notes.md"));
}

// R-865
#[test]
fn self_test_rejects_a_table_with_only_a_no_update_trigger() {
    let sql = "CREATE TABLE t (id INTEGER);\n\
               CREATE TRIGGER t_no_update BEFORE UPDATE ON t BEGIN SELECT RAISE(ABORT, 'x'); END;";
    let found = violations("0009_x.sql", sql);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].contains("t_no_delete"), "{found:?}");
}

// R-865
#[test]
fn self_test_accepts_a_table_with_both_triggers() {
    let sql = "CREATE TABLE IF NOT EXISTS t (id INTEGER);\n\
               CREATE TRIGGER t_no_update BEFORE UPDATE ON t BEGIN SELECT RAISE(ABORT, 'x'); END;\n\
               CREATE TRIGGER t_no_delete BEFORE DELETE ON t BEGIN SELECT RAISE(ABORT, 'x'); END;";
    assert!(violations("0009_x.sql", sql).is_empty());
}
