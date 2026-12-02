//! R-589: the client limits itself to `data.max_requests_per_minute`.

mod common;

use common::{stderr, stdout};
use pt_mock_alpaca::server::MockAlpaca;
use std::process::{Command, Output};

const CONFIG: &str = r#"
[strategy]
lookback_months = [1]
risk_free_symbol = "BIL"
vol_min_obs = 5
vol_max_obs = 20

[sizing]
max_weight = 0.5

[risk]
max_order_notional = 60000

[[universe]]
symbol = "SPY"
asset_class = "equity"
shortable = true

[[universe]]
symbol = "TLT"
asset_class = "equity"
shortable = true
"#;

/// Runs `trader` with a config holding `max_requests_per_minute = limit`.
fn run(limit: u32, args: &[&str]) -> (Output, MockAlpaca) {
    let dir = tempfile::tempdir().unwrap();
    let home = tempfile::tempdir().unwrap();
    let cfg = dir.path().join("cfg.toml");
    std::fs::write(
        &cfg,
        format!(
            "[data]\nstart = \"2024-01-02\"\nmax_requests_per_minute = {limit}\n{CONFIG}\n[run]\ndb_path = \"{}\"\noutput_dir = \"{}\"\n",
            dir.path().join("t.sqlite").display(),
            dir.path().join("reports").display()
        ),
    )
    .unwrap();
    let owner = home.path().join("owner.toml");
    std::fs::write(&owner, "stage = \"ingest\"\n").unwrap();
    let mock = MockAlpaca::start();
    mock.seed_account("100000");
    mock.seed_sessions(&["2024-01-02", "2024-01-03"]);
    mock.set_clock(
        "2024-03-01T08:00:00-05:00",
        false,
        "2024-03-01T09:30:00-05:00",
        "2024-03-01T16:00:00-05:00",
    );
    let out = Command::new(env!("CARGO_BIN_EXE_trader"))
        .arg("--config")
        .arg(&cfg)
        .args(args)
        .current_dir(dir.path())
        .env("HOME", home.path())
        .env("PT_OWNER_FILE", &owner)
        .env("APCA_API_KEY_ID", "fake-key-id")
        .env("APCA_API_SECRET_KEY", "fake-secret")
        .env("PT_ALPACA_TRADING_URL", mock.url())
        .env("PT_ALPACA_DATA_URL", mock.url())
        .env_remove("PT_CONFIG")
        .env_remove("PT_SECRETS_FILE")
        .output()
        .unwrap();
    (out, mock)
}

#[test]
fn wiring_reads_the_configured_limit_and_has_no_constant() {
    // R-589 scan of crates/cli/src/wiring.rs
    let src =
        std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/src/wiring.rs")).unwrap();
    let code: String = src
        .lines()
        .filter(|l| !l.trim_start().starts_with("//"))
        .collect::<Vec<_>>()
        .join("\n");
    assert!(
        code.contains("max_requests_per_minute"),
        "wiring.rs does not use data.max_requests_per_minute"
    );
    assert!(
        !code.contains("REQUESTS_PER_MINUTE"),
        "wiring.rs still has REQUESTS_PER_MINUTE"
    );
}

/// The source at `path` with whitespace and `//` comment lines removed.
fn code_without_spaces(path: &str) -> String {
    let src = std::fs::read_to_string(path).unwrap();
    let mut code = String::new();
    for line in src.lines() {
        if line.trim_start().starts_with("//") {
            continue;
        }
        for c in line.chars() {
            if !c.is_whitespace() {
                code.push(c);
            }
        }
    }
    code
}

#[test]
fn build_client_passes_its_parameter_to_the_rate_limiter() {
    // R-589: the limit given to build_client is the first argument of
    // RateLimiter::new inside build_client's body.
    let code = code_without_spaces(concat!(env!("CARGO_MANIFEST_DIR"), "/src/wiring.rs"));
    let start = code
        .find("pubfnbuild_client(max_requests_per_minute:u32)")
        .expect("wiring.rs has no build_client(max_requests_per_minute: u32)");
    let rest = &code[start + "pubfn".len()..];
    // The body ends where the next item starts.
    let body = match rest.find("fn") {
        Some(next) => &rest[..next],
        None => rest,
    };
    assert!(
        body.contains("RateLimiter::new(max_requests_per_minute,"),
        "build_client does not pass max_requests_per_minute to RateLimiter::new"
    );
}

#[test]
fn every_build_client_call_passes_the_configured_limit() {
    // R-589: each command builds its client with data.max_requests_per_minute.
    let src_dir = concat!(env!("CARGO_MANIFEST_DIR"), "/src");
    let mut calls = 0;
    for entry in std::fs::read_dir(src_dir).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().and_then(|e| e.to_str()) != Some("rs") {
            continue;
        }
        let code = code_without_spaces(path.to_str().unwrap());
        let mut rest = code.as_str();
        while let Some(at) = rest.find("build_client(") {
            let after = &rest[at + "build_client(".len()..];
            if !rest[..at].ends_with("fn") {
                calls += 1;
                assert!(
                    after.starts_with("cfg.data.max_requests_per_minute)"),
                    "{} calls build_client without cfg.data.max_requests_per_minute",
                    path.display()
                );
            }
            rest = after;
        }
    }
    assert!(calls > 0, "no build_client call found");
}

#[test]
fn ingest_with_zero_limit_exits_one_naming_the_key_and_sends_nothing() {
    // R-589 row E (0)
    let (out, mock) = run(0, &["data", "ingest"]);
    let err = stderr(&out);
    assert_eq!(out.status.code(), Some(1), "stderr: {err}");
    assert!(err.contains("max_requests_per_minute"), "stderr: {err}");
    assert!(mock.requests().is_empty(), "requests were sent");
}

#[test]
fn calendar_sync_with_u32_max_limit_is_accepted() {
    // R-589 row B (u32::MAX: accepted)
    let (out, mock) = run(u32::MAX, &["calendar", "sync"]);
    assert_eq!(
        out.status.code(),
        Some(0),
        "stdout: {} stderr: {}",
        stdout(&out),
        stderr(&out)
    );
    assert!(!mock.requests().is_empty());
}

#[test]
fn dispatch_loads_no_config_and_builds_no_client() {
    // R-589 (step R69): the command module loads the config once, so main.rs
    // must not load it a second time before dispatching.
    let src = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/src/main.rs")).unwrap();
    let code: String = src
        .lines()
        .filter(|l| !l.trim_start().starts_with("//"))
        .collect::<Vec<_>>()
        .join("\n");
    assert!(
        !code.contains("load_config"),
        "main.rs loads the config; the command module loads it again"
    );
    assert!(
        !code.contains("build_client"),
        "main.rs builds a client the command module does not use"
    );
}
