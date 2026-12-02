//! Source scans of `crates/cli/src`.

// R-591 (D-59, AF-24): `cli.rs` carries no blanket lint exemption.
#[test]
fn cli_rs_has_no_inner_allow_attribute() {
    let src = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/src/cli.rs")).unwrap();
    let squeezed: String = src.split_whitespace().collect();
    assert!(
        !squeezed.contains("#![allow("),
        "crates/cli/src/cli.rs still holds `#![allow(`"
    );
}

fn rs_files(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            rs_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

// R-592 (D-59, AF-27): no command opens the store from a second config load.
#[test]
fn no_command_loads_config_a_second_time_to_open_the_store() {
    let needle = ["wiring::load_config()?", ".run.", "db_path"].concat();
    let mut files = Vec::new();
    rs_files(
        &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
        &mut files,
    );
    assert!(!files.is_empty());
    let hits: Vec<String> = files
        .iter()
        .filter(|p| {
            let s: String = std::fs::read_to_string(p)
                .unwrap()
                .split_whitespace()
                .collect();
            s.contains(&needle.split_whitespace().collect::<String>())
        })
        .map(|p| p.display().to_string())
        .collect();
    assert!(hits.is_empty(), "second config load in {hits:?}");
}

// R-592 (D-59, AF-27): `cmd_backtest.rs` creates no directory itself.
#[test]
fn cmd_backtest_creates_no_directory() {
    let needle = ["create_dir", "_all"].concat();
    let src = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/src/cmd_backtest.rs"))
        .unwrap();
    assert!(!src.contains(&needle), "cmd_backtest.rs calls {needle}");
}
