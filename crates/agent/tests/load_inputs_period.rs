//! R-974: `load_inputs` cleans `FundamentalRow.period_end` with `agent.max_text_chars` (D-290,
//! D-158; Arch 6.9 "`load_inputs`, exact", row Fundamentals).

use std::collections::BTreeSet;

use chrono::{DateTime, NaiveDate, Utc};
use pt_agent::bundle::FundamentalRow;
use pt_agent::store_view::load_inputs;
use pt_config::config::{parse, Config};
use pt_store::db::Store;
use pt_store::pit::NewFeature;

const BASE: &str = "[[universe]]\nsymbol = \"SPY\"\nasset_class = \"equity\"\nshortable = true\n\n\
[[universe]]\nsymbol = \"AAPL\"\nasset_class = \"equity\"\nshortable = true\n\n\
[[stocks]]\nsymbol = \"AAPL\"\ncik = \"320193\"\nsic = 3571\n\n";

fn at(text: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(text)
        .expect("an instant")
        .with_timezone(&Utc)
}

fn config(max_text_chars: Option<u32>) -> Config {
    let limit = max_text_chars
        .map(|n| format!("max_text_chars = {n}\n"))
        .unwrap_or_default();
    parse(&format!("{BASE}[agent]\ntools = [\"tsmom-v1\"]\n{limit}")).expect("the config parses")
}

/// The fundamentals loaded for session 2024-03-01 from one `gpa` row of AAPL with `period`.
fn fundamentals(period: &str, cfg: &Config) -> Vec<FundamentalRow> {
    let store = Store::open_in_memory().expect("a store");
    store
        .put_features(&[NewFeature {
            entity: "AAPL",
            name: "gpa",
            version: 1,
            period,
            value: 0.35,
            available_at: at("2024-02-01T12:00:00Z"),
            computed_at: at("2024-03-01T20:00:00Z"),
            inputs_sha256: "i",
        }])
        .expect("feature stored");
    load_inputs(
        &store,
        cfg,
        "agent-0123456789abcdef",
        &BTreeSet::new(),
        NaiveDate::from_ymd_opt(2024, 3, 1).expect("a date"),
        at("2024-03-01T22:30:00Z"),
    )
    .expect("load_inputs succeeds")
    .fundamentals
}

#[test]
fn period_end_drops_a_control_character_and_outer_space() {
    // R-974 (1), D-290: " 2023", U+0007, "-12-30 " gives "2023-12-30"; the gpa is kept.
    let rows = fundamentals(" 2023\u{7}-12-30 ", &config(None));
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].symbol, "AAPL");
    assert_eq!(rows[0].period_end, "2023-12-30");
    // 0.35 is stored as a SQLite REAL and read back unchanged; 1e-9 is the bound of R-974.
    assert!((rows[0].gpa - 0.35).abs() < 1e-9);
}

#[test]
fn period_end_is_cut_to_the_default_and_the_configured_limit() {
    // R-974 (2), D-290: 5,000 `x` give 400 by default and 50 with `max_text_chars = 50`.
    let long = "x".repeat(5000);
    let default = fundamentals(&long, &config(None));
    assert_eq!(default.len(), 1);
    assert_eq!(default[0].period_end, "x".repeat(400));
    let narrow = fundamentals(&long, &config(Some(50)));
    assert_eq!(narrow.len(), 1);
    assert_eq!(narrow[0].period_end, "x".repeat(50));
}

#[test]
fn period_end_of_a_clean_period_is_unchanged() {
    // R-974 (3): "2023-12-30" is written as stored (passes before and after U47).
    let rows = fundamentals("2023-12-30", &config(None));
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].period_end, "2023-12-30");
}
