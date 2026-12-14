//! R-961: `load_inputs` reads 50,000 `observation` records of 20 entities in under 1 s in the
//! release profile (D-267, D-188). The timing test is T3 and runs only under `--ignored`.

use std::collections::{BTreeMap, BTreeSet};
use std::time::{Duration, Instant};

use chrono::{DateTime, NaiveDate, TimeDelta, Utc};
use pt_agent::store_view::load_inputs;
use pt_config::config::parse;
use pt_store::db::Store;
use pt_store::pit::{NewRecord, RecordKind};

const CONFIG: &str =
    "[[universe]]\nsymbol = \"SPY\"\nasset_class = \"equity\"\nshortable = true\n\n\
[agent]\ntools = [\"tsmom-v1\"]\n";

fn at(text: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(text)
        .expect("an instant")
        .with_timezone(&Utc)
}

/// Batch `b` of 1,000 observations: record `r` has the entity `S00` to `S19` numbered `r mod 20`
/// and is received `b` hours after 2024-01-01T00:00:00Z.
fn batch(b: i64) -> Vec<NewRecord> {
    let received_at = at("2024-01-01T00:00:00Z") + TimeDelta::hours(b);
    (0..1000_i64)
        .map(|r| NewRecord {
            source: "fred".into(),
            kind: RecordKind::Observation,
            external_id: format!("b{b}-r{r}"),
            entity: format!("S{:02}", r % 20),
            published_at: None,
            received_at,
            payload_sha256: "p".into(),
            fields: BTreeMap::from([
                ("date".to_string(), "2024-01-01".to_string()),
                ("value".to_string(), format!("{r}")),
            ]),
        })
        .collect()
}

// R-961: 50 calls of `put_records` with 1,000 records each, untimed; the one `load_inputs` call
// is timed and returns 60 rows (20 entities, the latest three of each, R-759) in under 1 s.
#[test]
#[ignore = "T3: wall clock"]
fn load_inputs_reads_50000_observations_in_under_one_second() {
    let store = Store::open_in_memory().expect("a store");
    (0..50_i64).for_each(|b| {
        store.put_records(&batch(b)).expect("stored");
    });
    let cfg = parse(CONFIG).expect("the config parses");
    let session = NaiveDate::from_ymd_opt(2024, 3, 1).expect("a date");
    let started = Instant::now();
    let inputs = load_inputs(
        &store,
        &cfg,
        "agent-0123456789abcdef",
        &BTreeSet::new(),
        session,
        at("2024-03-01T22:00:00Z"),
    )
    .expect("load_inputs succeeds");
    let elapsed = started.elapsed();
    assert_eq!(inputs.macro_rows.len(), 60);
    assert!(
        elapsed < Duration::from_secs(1),
        "load_inputs took {elapsed:?}, the bound is 1 s"
    );
}
