//! Policy tests for the money and order-path rules (R-623: ST-01, ST-04, ST-05).

use std::fs;
use std::path::{Path, PathBuf};

fn crates_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn read(rel: &str) -> String {
    let path = crates_dir().join(rel);
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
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

/// Every `.rs` file under `crates/*/src`, as a path relative to `crates/` with `/` separators.
fn src_files() -> Vec<String> {
    let mut all = Vec::new();
    for entry in fs::read_dir(crates_dir()).expect("crates dir") {
        let src = entry.expect("dir entry").path().join("src");
        if src.is_dir() {
            rs_files(&src, &mut all);
        }
    }
    let base = crates_dir();
    let mut rel: Vec<String> = all
        .iter()
        .map(|p| {
            let r = p.strip_prefix(&base).expect("under crates dir");
            r.components()
                .map(|c| c.as_os_str().to_string_lossy().into_owned())
                .collect::<Vec<_>>()
                .join("/")
        })
        .collect();
    rel.sort();
    rel
}

/// Drop the body of `fn <name>` (from the `fn` keyword to its closing brace).
fn without_fn(text: &str, name: &str) -> String {
    let needle = format!("fn {name}(");
    let Some(start) = text.find(&needle) else {
        return text.to_string();
    };
    let Some(open) = text[start..].find('{').map(|i| start + i) else {
        return text.to_string();
    };
    let mut depth = 0usize;
    for (i, ch) in text[open..].char_indices() {
        match ch {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    let end = open + i + 1;
                    return format!("{}{}", &text[..start], &text[end..]);
                }
            }
            _ => {}
        }
    }
    text.to_string()
}

/// True when `text` holds `f32` or `f64` as a token (not inside an identifier).
fn has_float_token(text: &str) -> bool {
    let bytes = text.as_bytes();
    let ident = |b: u8| b.is_ascii_alphanumeric() || b == b'_';
    for token in ["f32", "f64"] {
        for (i, _) in text.match_indices(token) {
            let before_ok = i == 0 || !(bytes[i - 1].is_ascii_alphabetic() || bytes[i - 1] == b'_');
            let after = i + token.len();
            let after_ok = after >= bytes.len() || !ident(bytes[after]);
            if before_ok && after_ok {
                return true;
            }
        }
    }
    false
}

/// Lines of `text` that call `submit_order(` (the definition and `use` lines excluded).
fn submit_calls(text: &str) -> usize {
    text.lines()
        .filter(|l| {
            let t = l.trim_start();
            !t.starts_with("//") && !t.contains("fn submit_order(")
        })
        .map(|l| l.matches("submit_order(").count())
        .sum()
}

const MONEY_FILES: [&str; 20] = [
    "core/src/money.rs",
    "core/src/cost.rs",
    "engine/src/book.rs",
    "store/src/trading.rs",
    "store/src/codec.rs",
    "risk/src/pretrade.rs",
    "risk/src/halts.rs",
    "vector/src/vector.rs",
    "portfolio/src/orders.rs",
    "live/src/settle.rs",
    "live/src/reconcile.rs",
    "live/src/snapshot.rs",
    "live/src/submit.rs",
    "live/src/killswitch.rs",
    "live/src/first_order.rs",
    "alpaca/src/account.rs",
    "alpaca/src/activities.rs",
    "alpaca/src/orders_read.rs",
    "alpaca/src/orders_write.rs",
    "agent/src/proposal.rs", // R-873
];

// ST-01: a money file holds no `f32` or `f64` token, except inside `Price::from_f64_shortest`.
#[test]
fn money_files_hold_no_float() {
    for rel in MONEY_FILES {
        let text = if rel == "core/src/money.rs" {
            without_fn(&read(rel), "from_f64_shortest")
        } else {
            read(rel)
        };
        assert!(!has_float_token(&text), "{rel} holds an f32 or f64 token");
    }
}

#[test]
fn float_scan_accepts_clean_and_rejects_float() {
    assert!(!has_float_token("let x: Decimal = d; from_f64_shortest(1)"));
    assert!(has_float_token("let x: f64 = 1.0;"));
    assert!(has_float_token("let x = 1.0f32;"));
    let exempt = "pub fn from_f64_shortest(x: f64) -> R { if x { 1.0 } else { 2.0 } }\nfn g() {}";
    assert!(!has_float_token(&without_fn(exempt, "from_f64_shortest")));
    let bad = format!("{exempt}\nfn h(y: f64) {{}}");
    assert!(has_float_token(&without_fn(&bad, "from_f64_shortest")));
}

// ST-04: `submit_order(` is called in exactly `live/src/submit.rs` and `live/src/killswitch.rs`.
#[test]
fn submit_order_has_two_call_sites() {
    let callers: Vec<String> = src_files()
        .into_iter()
        .filter(|rel| submit_calls(&read(rel)) > 0)
        .collect();
    assert_eq!(
        callers,
        ["live/src/killswitch.rs", "live/src/submit.rs"],
        "submit_order callers under crates/*/src"
    );
}

#[test]
fn call_scan_counts_calls_not_definitions() {
    assert_eq!(submit_calls("pub fn submit_order(a: A) {}"), 0);
    assert_eq!(
        submit_calls("// submit_order(x)\nlet w = submit_order(h, p, &o);"),
        1
    );
    assert_eq!(submit_calls("submit_order(a); submit_order(b);"), 2);
}

// ST-05: the text `UPDATE orders SET state` occurs once under `crates/store/src`, in `trading.rs`.
#[test]
fn order_state_is_updated_in_one_place() {
    let mut hits = Vec::new();
    for rel in src_files()
        .into_iter()
        .filter(|r| r.starts_with("store/src/"))
    {
        let n = state_updates(&read(&rel));
        if n > 0 {
            hits.push((rel, n));
        }
    }
    assert_eq!(hits, [("store/src/trading.rs".to_string(), 1)]);
}

fn state_updates(text: &str) -> usize {
    text.matches("UPDATE orders SET state").count()
}

#[test]
fn state_scan_counts_occurrences() {
    assert_eq!(state_updates("\"UPDATE orders SET state = ?1\""), 1);
    assert_eq!(state_updates("\"UPDATE orders SET filled_qty = 1\""), 0);
}
