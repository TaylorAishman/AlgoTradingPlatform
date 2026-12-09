//! R-908 (D-203): every HTTP agent built by a test of `pt-mock-alpaca` sets `.proxy(None)`.

use std::fs;
use std::path::Path;

/// The builder start, written in two parts so this file holds no builder itself.
fn builder_start() -> String {
    ["Agent::config_", "builder()"].concat()
}

/// Builders whose text up to the next `.build()` lacks `.proxy(None)`; the second value is the
/// number of builders found. White space is removed before the scan.
fn scan(text: &str) -> (usize, Vec<String>) {
    let flat: String = text.split_whitespace().collect();
    let start = builder_start();
    let bodies: Vec<&str> = flat
        .split(start.as_str())
        .skip(1)
        .map(|rest| rest.split(".build()").next().unwrap_or(rest))
        .collect();
    let bad = bodies
        .iter()
        .filter(|body| !body.contains(".proxy(None)"))
        .map(|body| body.to_string())
        .collect();
    (bodies.len(), bad)
}

#[test]
fn every_test_agent_of_the_mock_sets_no_proxy() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests");
    let files: Vec<_> = fs::read_dir(&dir)
        .expect("tests dir")
        .map(|e| e.expect("entry").path())
        .filter(|p| p.extension().is_some_and(|x| x == "rs"))
        .filter(|p| p.file_name().is_some_and(|n| n != "direct_agents.rs"))
        .collect();
    let (count, offenders) = files
        .iter()
        .map(|p| {
            let (n, bad) = scan(&fs::read_to_string(p).expect("read"));
            let name = p.file_name().unwrap().to_string_lossy().to_string();
            (n, bad.iter().map(|_| name.clone()).collect::<Vec<_>>())
        })
        .fold((0, Vec::new()), |(c, mut o), (n, bad)| {
            o.extend(bad);
            (c + n, o)
        });
    assert!(count >= 1, "the scan found no builder");
    assert!(
        offenders.is_empty(),
        "builders without .proxy(None) in: {offenders:?}"
    );
}

#[test]
fn scan_rejects_a_builder_without_the_call() {
    let sample = format!(
        "ureq::{}\n    .http_status_as_error(false)\n    .build()",
        builder_start()
    );
    let (count, bad) = scan(&sample);
    assert_eq!(count, 1);
    assert_eq!(bad.len(), 1);
}

#[test]
fn scan_accepts_a_builder_with_the_call_before_build() {
    let sample = format!(
        "ureq::{}.http_status_as_error(false).proxy(None).build()",
        builder_start()
    );
    assert_eq!(scan(&sample), (1, Vec::new()));
}
