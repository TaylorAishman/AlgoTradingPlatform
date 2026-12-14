//! R-870 (D-156, D-188, D-193; Arch 8.3): `tick` over 20 sources none of which is due returns in
//! under 1 s in the release profile. `#[ignore]`: the scheduled timing job runs it (R-904).

use std::time::{Duration, Instant};

use chrono::{DateTime, TimeDelta, TimeZone, Utc};
use pt_config::config::{parse, Config};
use pt_config::sources::SourceCfg;
use pt_core::clock::FixedClock;
use pt_sources::error::SourcesError;
use pt_sources::tick::{tick, Transports};
use pt_sources::transport::{Fetched, Transport};
use pt_store::db::Store;

const SOURCES: usize = 20;
const BODY: &str = r#"{"synthetic": true, "observations":[{"id":"a1","realtime":"2024-03-01"}]}"#;
const HEAD: &str = "[ingest]\nuser_agent = \"pt-test/1.0\"\n\n[[universe]]\nsymbol = \"SPY\"\nasset_class = \"equity\"\nshortable = true\n";

/// Serves the same synthetic body to every request.
struct Canned;

impl Transport for Canned {
    fn get(&self, _source: &SourceCfg, _request: &str) -> Result<Fetched, SourcesError> {
        Ok(Fetched {
            status: 200,
            body: BODY.as_bytes().to_vec(),
        })
    }
}

fn config() -> Config {
    let sources: String = (0..SOURCES)
        .map(|index| format!("\n[[sources]]\nname = \"src{index}\"\ntransport = \"http\"\nhost = \"https://data.example.invalid\"\nrequest = \"/observations\"\nmin_interval_minutes = 60\nformat = \"json_rows\"\nrecord_kind = \"observation\"\nrows = \"/observations\"\nfields = {{ external_id = \"/id\", published_at = \"/realtime\" }}\n"))
        .collect();
    parse(&format!("{HEAD}{sources}")).expect("the fixture config parses")
}

fn first_tick() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2024, 3, 5, 10, 0, 0).unwrap()
}

#[test]
#[ignore]
fn tick_of_twenty_sources_none_due_takes_under_one_second() {
    // R-870 acceptance, measure 1: `tick` with 20 sources not due, under 1 s (D-188: release bound)
    let store = Store::open_in_memory().unwrap();
    let cfg = config();
    let transports = Transports {
        http: Some(&Canned),
        alpaca: None,
        file: None,
    };
    let seeded = tick(&store, &cfg, &transports, &FixedClock(first_tick())).unwrap();
    assert_eq!(
        seeded.iter().map(|r| r.fetched).sum::<u32>(),
        SOURCES as u32
    );

    let later = FixedClock(first_tick() + TimeDelta::minutes(1));
    let started = Instant::now();
    let reports = tick(&store, &cfg, &transports, &later).unwrap();
    let elapsed = started.elapsed();

    assert_eq!(reports.len(), SOURCES);
    assert!(reports.iter().all(|r| r.fetched == 0 && r.not_due == 1));
    assert!(elapsed < Duration::from_secs(1), "took {elapsed:?}");
}
