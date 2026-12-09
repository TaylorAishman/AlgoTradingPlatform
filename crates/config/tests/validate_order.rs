//! C31 (R-890, D-178): `parse` runs the landed checks, then the sources,
//! ingest, stocks, model, agent and tools checks, and returns the first
//! failure. Each config is the example config with two broken rules.

use pt_config::config::parse;
use pt_config::error::ConfigError;

const EXAMPLE: &str = include_str!("../../../config/paper-trader.example.toml");

const INGEST: &str = "\n[ingest]\nuser_agent = \"t\"\n";

fn source(name: &str) -> String {
    format!(
        "\n[[sources]]\nname = \"{name}\"\ntransport = \"http\"\nhost = \"https://data.example.invalid\"\nrequest = \"/x\"\nformat = \"json_rows\"\nrecord_kind = \"observation\"\nrows = \"/obs\"\nfields = {{ external_id = \"/id\", published_at = \"/ts\" }}\n"
    )
}

const BAD_STOCK: &str = "\n[[stocks]]\nsymbol = \"SPY\"\ncik = \"12a\"\nsic = 1\n";

/// The example config followed by `extra`; `parse` must return `Invalid`
/// holding `first` and not `second`.
fn assert_first(extra: &str, first: &str, second: &str) {
    let text = format!("{EXAMPLE}\n{extra}");
    match parse(&text) {
        Err(ConfigError::Invalid(m)) => {
            assert!(m.contains(first), "text lacks {first}: {m}");
            assert!(!m.contains(second), "text holds {second}: {m}");
        }
        other => panic!("expected Invalid naming {first}, got {other:?}"),
    }
}

#[test]
fn sizing_is_checked_before_sources() {
    // R-890 (1)
    let extra = format!("[sizing]\nmax_gross = 2\n{INGEST}{}", source("A b"));
    assert_first(&extra, "sizing.max_gross", "sources[");
}

#[test]
fn sources_are_checked_in_file_order() {
    // R-890 (2)
    let extra = format!("{INGEST}{}{}", source("A b"), source("C d"));
    assert_first(&extra, "sources[A b]", "sources[C d]");
}

#[test]
fn sources_are_checked_before_ingest() {
    // R-890 (3)
    let extra = format!(
        "[ingest]\nuser_agent = \"t\"\ntimeout_secs = 0\n{}",
        source("A b")
    );
    assert_first(&extra, "sources[A b]", "ingest.timeout_secs");
}

#[test]
fn ingest_is_checked_before_stocks() {
    // R-890 (4)
    let extra = format!("[ingest]\nuser_agent = \"t\"\ntimeout_secs = 0\n{BAD_STOCK}");
    assert_first(&extra, "ingest.timeout_secs", "stocks");
}

#[test]
fn stocks_are_checked_before_model() {
    // R-890 (5)
    let extra = format!("{BAD_STOCK}\n[model]\nmax_tokens = 0\n");
    assert_first(&extra, "stocks", "model.max_tokens");
}

#[test]
fn model_is_checked_before_agent() {
    // R-890 (6)
    let extra = "[model]\nmax_tokens = 0\n\n[agent]\nmax_tool_calls = 33\n";
    assert_first(extra, "model.max_tokens", "agent.max_tool_calls");
}

#[test]
fn agent_is_checked_before_tools() {
    // R-890 (7)
    let extra = "[agent]\nmax_tool_calls = 33\n\n[tools]\npairs_count = 0\n";
    assert_first(extra, "agent.max_tool_calls", "tools.pairs_count");
}
