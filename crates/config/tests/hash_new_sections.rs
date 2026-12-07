//! C28 (R-707, D-137): the config hash ignores new keys at their defaults and
//! changes when one is not.

use pt_config::config::{parse, Config};
use pt_config::hash::config_hash;

const EXAMPLE: &str = include_str!("../../../config/paper-trader.example.toml");

const DEFAULT_SECTIONS: &str = r#"
[ingest]
enabled = false
user_agent = ""
timeout_secs = 30
max_body_bytes = 20000000
time_zone_default = "America/New_York"

[model]
endpoint = ""
path = "/v1/chat/completions"
name = ""
weights_sha256 = ""
temperature = 0
seeds = [1, 2, 3]
max_tokens = 1024
timeout_secs = 120

[agent]
enabled = false
tools = []
max_tool_calls = 8
max_bundle_bytes = 60000
max_text_chars = 400
price_sessions = 21
signoff_min_sessions = 63
signoff_max_invalid_fraction = 0.05

[tools]
trend_ema_alpha = 0.2
trend_ema_months = 36
pairs_count = 20
pairs_entry_sigmas = 2
sestm_words_per_side = 50
sestm_kappa_quantile = 0.90
sestm_lambda = 5
sestm_min_articles = 2000
sestm_long_short = 50
bocpd_lambda = 250
bocpd_a = 1
bocpd_b = 0.0001
doc_max_chars = 2000000
"#;

fn source(name: &str) -> String {
    format!(
        "\n[[sources]]\nname = \"{name}\"\ntransport = \"file\"\nrequest = \"/tmp/x.csv\"\nformat = \"csv\"\nrecord_kind = \"event\"\nfields = {{ external_id = \"id\", published_at = \"published\" }}\n"
    )
}

fn cfg(text: &str) -> Config {
    parse(text).expect("config parses")
}

fn hash_of(extra: &str) -> String {
    config_hash(&cfg(&format!("{EXAMPLE}\n{extra}")))
}

#[test]
fn sections_written_out_with_defaults_keep_the_hash() {
    // R-707
    assert_eq!(config_hash(&cfg(EXAMPLE)), hash_of(DEFAULT_SECTIONS));
}

#[test]
fn enabling_ingest_changes_the_hash() {
    // R-707
    let changed = DEFAULT_SECTIONS.replacen("enabled = false", "enabled = true", 1);
    assert_ne!(config_hash(&cfg(EXAMPLE)), hash_of(&changed));
}

#[test]
fn changing_tools_pairs_count_changes_the_hash() {
    // R-707
    let changed = DEFAULT_SECTIONS.replace("pairs_count = 20", "pairs_count = 21");
    assert_ne!(config_hash(&cfg(EXAMPLE)), hash_of(&changed));
}

#[test]
fn adding_one_source_changes_the_hash() {
    // R-707
    assert_ne!(config_hash(&cfg(EXAMPLE)), hash_of(&source("a")));
}

#[test]
fn sources_in_opposite_file_order_have_different_hashes() {
    // R-707
    let ab = hash_of(&format!("{}{}", source("a"), source("b")));
    let ba = hash_of(&format!("{}{}", source("b"), source("a")));
    assert_ne!(ab, ba);
}

#[test]
fn same_sources_twice_give_equal_hashes() {
    // R-707
    let one = hash_of(&format!("{}{}", source("a"), source("b")));
    let two = hash_of(&format!("{}{}", source("a"), source("b")));
    assert_eq!(one, two);
}
