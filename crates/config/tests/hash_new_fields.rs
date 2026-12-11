//! C37 (R-901, D-137): `config_hash` covers every field of a source and of a
//! stock, the training cutoff, the seed list and the tool list.

use pt_config::config::{parse, Config};
use pt_config::hash::config_hash;

const EXAMPLE: &str = include_str!("../../../config/paper-trader.example.toml");

const SOURCE_HEAD: &str = "\n[ingest]\nuser_agent = \"t\"\n\n[[sources]]\nname = \"a\"\ntransport = \"http\"\nhost = \"https://data.example.invalid\"\nrequest = \"/x\"\nformat = \"json_rows\"\nrecord_kind = \"observation\"\nrows = \"/obs\"\n";

const FIELDS: &str = "fields = { external_id = \"/id\", published_at = \"/ts\" }\n";

fn cfg(text: &str) -> Config {
    parse(text).expect("config parses")
}

fn hash_text(text: &str) -> String {
    config_hash(&cfg(text))
}

fn example_hash() -> String {
    hash_text(EXAMPLE)
}

fn source_hash(extra: &str, fields: &str) -> String {
    hash_text(&format!("{EXAMPLE}{SOURCE_HEAD}{extra}{fields}"))
}

fn base() -> String {
    source_hash("", FIELDS)
}

fn with_tail(tail: &str) -> String {
    hash_text(&format!("{EXAMPLE}\n{tail}"))
}

fn stock(symbol: &str, cik: &str, sic: u32) -> String {
    format!("\n[[stocks]]\nsymbol = \"{symbol}\"\ncik = \"{cik}\"\nsic = {sic}\n")
}

#[test]
fn source_lookback_days_change_changes_the_hash() {
    // R-901
    assert_ne!(base(), source_hash("lookback_days = 8\n", FIELDS));
}

#[test]
fn source_lookback_days_at_default_keeps_the_hash() {
    // R-901
    assert_eq!(base(), source_hash("lookback_days = 7\n", FIELDS));
}

#[test]
fn source_min_interval_minutes_change_changes_the_hash() {
    // R-901
    assert_ne!(base(), source_hash("min_interval_minutes = 61\n", FIELDS));
}

#[test]
fn source_max_requests_per_minute_change_changes_the_hash() {
    // R-901
    assert_ne!(
        base(),
        source_hash("max_requests_per_minute = 59\n", FIELDS)
    );
}

#[test]
fn source_field_pointer_change_changes_the_hash() {
    // R-901
    let f = "fields = { external_id = \"/id2\", published_at = \"/ts\" }\n";
    assert_ne!(base(), source_hash("", f));
}

#[test]
fn source_third_field_changes_the_hash() {
    // R-901
    let f = "fields = { external_id = \"/id\", published_at = \"/ts\", title = \"/t\" }\n";
    assert_ne!(base(), source_hash("", f));
}

#[test]
fn source_fields_in_opposite_order_keep_the_hash() {
    // R-901
    let f = "fields = { published_at = \"/ts\", external_id = \"/id\" }\n";
    assert_eq!(base(), source_hash("", f));
}

#[test]
fn source_auth_header_and_secret_change_the_hash() {
    // R-901
    let extra = "auth_header = \"x-key\"\nsecret = \"fred\"\n";
    assert_ne!(base(), source_hash(extra, FIELDS));
}

#[test]
fn one_stock_changes_the_hash() {
    // R-901
    assert_ne!(example_hash(), with_tail(&stock("SPY", "1", 1)));
}

#[test]
fn stock_cik_change_gives_a_further_hash() {
    // R-901
    let a = with_tail(&stock("SPY", "1", 1));
    let b = with_tail(&stock("SPY", "2", 1));
    assert_ne!(example_hash(), b);
    assert_ne!(a, b);
}

#[test]
fn stock_sic_change_gives_a_further_hash() {
    // R-901
    let a = with_tail(&stock("SPY", "1", 1));
    let b = with_tail(&stock("SPY", "1", 2));
    let c = with_tail(&stock("SPY", "2", 1));
    assert_ne!(example_hash(), b);
    assert_ne!(a, b);
    assert_ne!(b, c);
}

#[test]
fn stocks_in_opposite_file_order_have_different_hashes() {
    // R-901
    let spy = stock("SPY", "1", 1);
    let qqq = stock("QQQ", "2", 2);
    let sq = with_tail(&format!("{spy}{qqq}"));
    let qs = with_tail(&format!("{qqq}{spy}"));
    assert_ne!(sq, qs);
}

#[test]
fn training_cutoff_changes_the_hash() {
    // R-901
    let h = with_tail("[model]\ntraining_cutoff = \"2024-01-31\"\n");
    assert_ne!(example_hash(), h);
}

#[test]
fn reversed_seeds_change_the_hash() {
    // R-901
    assert_ne!(example_hash(), with_tail("[model]\nseeds = [3, 2, 1]\n"));
}

#[test]
fn default_seeds_written_out_keep_the_hash() {
    // R-901
    assert_eq!(example_hash(), with_tail("[model]\nseeds = [1, 2, 3]\n"));
}

#[test]
fn one_agent_tool_changes_the_hash() {
    // R-901
    let h = with_tail("[agent]\ntools = [\"tsmom-v1\"]\n");
    assert_ne!(example_hash(), h);
}

#[test]
fn empty_agent_tools_keep_the_hash() {
    // R-901
    assert_eq!(example_hash(), with_tail("[agent]\ntools = []\n"));
}

#[test]
fn agent_tools_in_opposite_order_have_different_hashes() {
    // R-901
    let ab = with_tail("[agent]\ntools = [\"a\", \"b\"]\n");
    let ba = with_tail("[agent]\ntools = [\"b\", \"a\"]\n");
    assert_ne!(ab, ba);
}

#[test]
fn decimals_equal_by_value_keep_the_hash() {
    // R-901
    assert_eq!(example_hash(), with_tail("[model]\ntemperature = 0.0\n"));
    assert_eq!(
        example_hash(),
        with_tail("[tools]\nsestm_kappa_quantile = 0.9\n")
    );
    assert_eq!(example_hash(), with_tail("[tools]\nbocpd_b = 0.00010\n"));
}

#[test]
fn model_temperature_off_default_changes_the_hash() {
    // R-901
    assert_ne!(example_hash(), with_tail("[model]\ntemperature = 0.5\n"));
}
