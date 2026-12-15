//! The agent fixture of the evaluation tests: a config with `[model]` and `[agent]`
//! and proposals stored for the weekdays of a range.
#![allow(dead_code)]

use chrono::{Datelike, NaiveDate, Weekday};
use pt_config::config::{parse, Config};
use pt_store::agent::NewProposal;
use pt_store::db::Store;

use super::{date, fetched_at, SYMBOLS};

pub const AGENT: &str = "agent-under-test";
pub const PRIMARY_SEED: i64 = 1;
pub const ALL_BIH: &str = r#"{"allocation":{"bh-volscaled-v1":"1","tsmom-v1":"0"},"cash":"0"}"#;
const BUNDLE: &str = "0000000000000000000000000000000000000000000000000000000000000000";

/// The fixture config with the agent enabled, seeds 1 and 2, and the given cutoff.
pub fn agent_config(training_cutoff: &str) -> Config {
    let mut text = String::new();
    for s in SYMBOLS {
        text.push_str(&format!(
            "[[universe]]\nsymbol = \"{s}\"\nasset_class = \"equity\"\nshortable = true\n\n"
        ));
    }
    text.push_str(&format!(
        "[data]\nfeed = \"csv:synth\"\n\n\
         [strategy]\nlookback_months = [1]\nvol_min_obs = 10\nvol_max_obs = 40\n\n\
         [sizing]\nmax_weight = 0.3\n\n[risk]\nmax_order_notional = 1000000\n\n\
         [agent]\nenabled = true\ntools = [\"tsmom-v1\", \"bh-volscaled-v1\"]\n\n\
         [model]\nendpoint = \"http://127.0.0.1:9\"\nname = \"m\"\n\
         weights_sha256 = \"{}\"\ntraining_cutoff = \"{training_cutoff}\"\nseeds = [1, 2]\n",
        "ab".repeat(32)
    ));
    parse(&text).expect("the agent config parses")
}

/// Store one proposal of `status` for the agent, the session and the seed.
pub fn put(store: &Store, agent: &str, session: NaiveDate, seed: i64, status: &str) {
    let valid = status == "valid";
    let stored = store
        .put_proposal(&NewProposal {
            agent_id: agent,
            session,
            seed,
            bundle_sha256: BUNDLE,
            status,
            reason: if valid { None } else { Some("not_json") },
            allocation_json: if valid { Some(ALL_BIH) } else { None },
            allocatable_json: r#"["bh-volscaled-v1","tsmom-v1"]"#,
            created_at: fetched_at(),
        })
        .expect("proposal stored");
    assert!(stored, "a fresh proposal row");
}

/// A valid primary-seed proposal on every weekday from `from` to `to`.
pub fn put_range(store: &Store, agent: &str, from: NaiveDate, to: NaiveDate) {
    let days = from
        .iter_days()
        .take_while(|d| *d <= to)
        .filter(|d| !matches!(d.weekday(), Weekday::Sat | Weekday::Sun));
    for d in days {
        put(store, agent, d, PRIMARY_SEED, "valid");
    }
}

/// The proposals of R-848: 2024-02-26 to 2024-03-08.
pub fn seeded_store() -> Store {
    let store = super::store();
    put_range(&store, AGENT, date(2024, 2, 26), date(2024, 3, 8));
    store
}
