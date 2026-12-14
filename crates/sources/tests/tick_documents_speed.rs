//! R-990 (D-306, D-188): a `tick` over one `record` source whose `of` source holds 20,000 records,
//! each with a stored `document` record, and with no request due, returns in under 1 s in the
//! release profile. `#[ignore]`: the scheduled timing job runs it (R-904).

use std::cell::Cell;
use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use chrono::{DateTime, TimeZone, Utc};
use pt_config::config::{parse, Config};
use pt_config::sources::SourceCfg;
use pt_core::clock::FixedClock;
use pt_sources::error::SourcesError;
use pt_sources::tick::{tick, Transports};
use pt_sources::transport::{Fetched, Transport};
use pt_store::db::Store;
use pt_store::pit::{NewRecord, RecordKind};

const BATCHES: usize = 20;
const PER_BATCH: usize = 1_000;
const CONFIG: &str = r#"
[ingest]
user_agent = "pt-test/1.0"

[[universe]]
symbol = "SPY"
asset_class = "equity"
shortable = true

[[sources]]
name = "filings"
transport = "http"
host = "https://data.example.invalid"
request = "/filings"
format = "json_rows"
record_kind = "filing"
rows = "/filings"
fields = { external_id = "/id", published_at = "/filed", document_url = "/url" }

[[sources]]
name = "docs"
transport = "http"
host = "https://data.example.invalid"
request = "/doc"
for_each = "record"
of = "filings"
format = "document"
record_kind = "document"
"#;

/// Answers every request with an empty `filings` body and counts the calls.
struct Counting {
    calls: Cell<u32>,
}

impl Transport for Counting {
    fn get(&self, _source: &SourceCfg, _request: &str) -> Result<Fetched, SourcesError> {
        self.calls.set(self.calls.get() + 1);
        Ok(Fetched {
            status: 200,
            body: br#"{"synthetic": true, "filings": []}"#.to_vec(),
        })
    }
}

fn config() -> Config {
    parse(CONFIG).expect("the fixture config parses")
}

fn seeded_at() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2024, 3, 5, 10, 0, 0).unwrap()
}

/// One batch of 1,000 records of `source` and `kind`, `external_id` `f<n>` from `first`.
fn batch(source: &str, kind: RecordKind, first: usize) -> Vec<NewRecord> {
    (first..first + PER_BATCH)
        .map(|n| NewRecord {
            source: source.to_string(),
            kind,
            external_id: format!("f{n}"),
            entity: "AAPL".to_string(),
            published_at: None,
            received_at: seeded_at(),
            payload_sha256: String::new(),
            fields: match kind {
                RecordKind::Filing => {
                    BTreeMap::from([("document_url".to_string(), format!("/doc/f{n}"))])
                }
                _ => BTreeMap::new(),
            },
        })
        .collect()
}

#[test]
#[ignore]
fn tick_of_a_record_source_with_twenty_thousand_documented_records_takes_under_one_second() {
    // R-990 acceptance, D-306, D-188: 20,000 records each with its document, nothing due: < 1 s
    let store = Store::open_in_memory().unwrap();
    let cfg = config();
    let seeding = Counting {
        calls: Cell::new(0),
    };
    let transports = Transports {
        http: Some(&seeding),
        alpaca: None,
        file: None,
    };
    let seeded = tick(&store, &cfg, &transports, &FixedClock(seeded_at())).unwrap();
    assert_eq!(seeded[0].name, "filings");
    assert_eq!(seeded[0].fetched, 1);

    for (kind, source) in [
        (RecordKind::Filing, "filings"),
        (RecordKind::Document, "docs"),
    ] {
        for index in 0..BATCHES {
            let stats = store
                .put_records(&batch(source, kind, index * PER_BATCH))
                .unwrap();
            assert_eq!(stats.inserted, PER_BATCH);
        }
    }

    let transport = Counting {
        calls: Cell::new(0),
    };
    let transports = Transports {
        http: Some(&transport),
        alpaca: None,
        file: None,
    };
    let later = FixedClock(seeded_at() + chrono::TimeDelta::minutes(1));
    let started = Instant::now();
    let reports = tick(&store, &cfg, &transports, &later).unwrap();
    let elapsed = started.elapsed();

    assert_eq!(reports.len(), 2);
    assert_eq!(reports[0].name, "filings");
    assert_eq!((reports[0].fetched, reports[0].not_due), (0, 1));
    let docs = &reports[1];
    assert_eq!(docs.name, "docs");
    assert_eq!(
        (
            docs.fetched,
            docs.not_due,
            docs.payloads_new,
            docs.records_new,
            docs.duplicates,
            docs.rejected,
            docs.errors
        ),
        (0, 0, 0, 0, 0, 0, 0)
    );
    assert_eq!(transport.calls.get(), 0);
    println!("measured: {elapsed:?}");
    assert!(elapsed < Duration::from_secs(1), "took {elapsed:?}");
}
