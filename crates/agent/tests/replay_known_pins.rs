//! R-980: the bundle of a session does not change when a row available before its cut becomes
//! known after its `created_at` (D-297, D-285, S65-F03, S65-X02). The knowledge axis of the
//! replay check: R-980 (1) baseline, (2) late rows, (3) control, a `sestm_score` row computed at `created_at`.

use std::collections::{BTreeMap, BTreeSet};

use chrono::{DateTime, Duration, NaiveDate, Utc};
use pt_agent::bundle::{build, BundleInputs};
use pt_agent::store_view::load_inputs;
use pt_config::config::parse;
use pt_core::money::Price;
use pt_core::types::{Adjustment, Bar, Symbol};
use pt_store::agent::NewProposal;
use pt_store::db::Store;
use pt_store::market::BarRow;
use pt_store::pit::RecordKind as K;
use pt_store::pit::{NewDocument, NewFeature, NewRecord, RecordQuery, UniverseMember};
use rust_decimal::Decimal;

const CONFIG: &str =
    "[[universe]]\nsymbol = \"SPY\"\nasset_class = \"equity\"\nshortable = true\n\n\
[[universe]]\nsymbol = \"AAPL\"\nasset_class = \"equity\"\nshortable = true\n\n\
[agent]\ntools = [\"tsmom-v1\"]\nprice_sessions = 3\n\n[model]\nseeds = [7, 8]\n";
const AGENT_ID: &str = "agent-0123456789abcdef";
const CUT: &str = "2024-03-01T21:00:00Z";
const CREATED: &str = "2024-03-01T22:30:00Z";
const MAX_BYTES: usize = 1_000_000;
const SEEDS: [u64; 3] = [11, 4242, 987_654_321];
const B: &str = r#"{"allocation":{"tsmom-v1":"0.1"},"cash":"0.9"}"#;
const NAMES: [&str; 3] = ["gpa", "sim_cosine", "sestm_score"];
const PERIODS: [&str; 3] = ["2023-12-30", "0001", "2024-03-01"];
const ENTITIES: [&str; 3] = ["SPY", "AAPL", "ZZZ"];

fn at(text: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(text)
        .expect("an instant")
        .with_timezone(&Utc)
}

fn day(text: &str) -> NaiveDate {
    text.parse().expect("a date")
}
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let z = (self.0 ^ (self.0 >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        let z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn below(&mut self, bound: u64) -> u64 {
        self.next() % bound
    }

    fn below_i64(&mut self, bound: u64) -> i64 {
        i64::try_from(self.below(bound)).expect("a small number")
    }

    fn pick<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        &items[usize::try_from(self.below(items.len() as u64)).expect("an index")]
    }

    /// At the cut one time in three, else up to ten days after it.
    fn not_before_cut(&mut self) -> DateTime<Utc> {
        let seconds = self.below_i64(864_000) * i64::from(self.below(3) != 0);
        at(CUT) + Duration::seconds(seconds)
    }

    /// `created_at` plus one second one time in three, else up to ten days after that.
    fn late(&mut self) -> DateTime<Utc> {
        let seconds = 1 + self.below_i64(864_000) * i64::from(self.below(3) != 0);
        at(CREATED) + Duration::seconds(seconds)
    }

    /// An instant from 16:00:01Z to 20:59:59Z on the day of the cut.
    fn early(&mut self) -> DateTime<Utc> {
        at("2024-03-01T16:00:01Z") + Duration::seconds(self.below_i64(17_999))
    }
}

fn record(entity: &str, external_id: &str, kind: K, received: &str) -> NewRecord {
    let fields: BTreeMap<String, String> = [
        ("date", "2024-02-29"),
        ("value", "4.25"),
        ("form", "10-K"),
        ("period_end", "2023-12-30"),
        ("name", "CPI"),
        ("scheduled_at", "2024-03-05T14:00:00Z"),
    ]
    .into_iter()
    .map(|(k, v)| (k.to_string(), v.to_string()))
    .collect();
    NewRecord {
        source: "wire".into(),
        kind,
        external_id: external_id.into(),
        entity: entity.into(),
        published_at: None,
        received_at: at(received),
        payload_sha256: "p".into(),
        fields,
    }
}

fn document(record_id: i64, text: &str, times: (DateTime<Utc>, DateTime<Utc>)) -> NewDocument<'_> {
    NewDocument {
        record_id,
        sanitizer_version: 1,
        text,
        text_sha256: "t",
        truncated: false,
        duplicate_of: None,
        stale: None,
        available_at: times.0,
        computed_at: times.1,
    }
}

fn feature<'a>(who: (&'a str, &'a str), period: &'a str, value: f64, when: &str) -> NewFeature<'a> {
    NewFeature {
        entity: who.0,
        name: who.1,
        version: 1,
        period,
        value,
        available_at: at(when),
        computed_at: at(when),
        inputs_sha256: "i",
    }
}

fn bar_row(symbol: &str, date: NaiveDate) -> BarRow {
    let price = Price::new(Decimal::new(10_000, 2)).expect("a price");
    BarRow {
        bar: Bar {
            symbol: Symbol::new(symbol).expect("a symbol"),
            date,
            open: price,
            high: price,
            low: price,
            close: price,
            volume: 1,
        },
        adjustment: Adjustment::All,
        feed: "sip".to_string(),
    }
}

fn record_ids(store: &Store, kind: K) -> BTreeMap<String, i64> {
    let rows = store
        .records_before(&RecordQuery {
            kind,
            entity: None,
            cut: at("2031-01-01T00:00:00Z"),
            available_from: None,
            limit: u32::MAX,
        })
        .expect("records read");
    rows.into_iter().map(|r| (r.external_id, r.id)).collect()
}

/// Stores a headline of `who` (entity, external ID) and its document, both available at `when`.
fn add_headline(store: &Store, who: (&str, &str), text: &str, when: &str) {
    store
        .put_records(&[record(who.0, who.1, K::Headline, when)])
        .expect("record stored");
    let id = record_ids(store, K::Headline)[who.1];
    let doc = document(id, text, (at(when), at(when)));
    assert!(store.put_document(&doc).expect("document stored"));
}

/// A store whose every row is available before the cut and known at `created_at`.
fn seeded_store() -> Store {
    let store = Store::open_in_memory().expect("a store");
    let sessions = ["2024-02-28", "2024-02-29", "2024-03-01", "2024-03-04"].map(day);
    store.put_sessions(&sessions).expect("sessions stored");
    let member = |symbol: &str, kind: &str| UniverseMember {
        symbol: symbol.to_string(),
        kind: kind.to_string(),
        tradable: true,
    };
    store
        .put_universe_snapshot(
            day("2024-03-01"),
            &[member("SPY", "etf"), member("AAPL", "stock")],
        )
        .expect("universe stored");
    let rows = [
        ("DGS10", "obs-1", K::Observation, "2024-03-01T12:00:00Z"),
        ("DGS10", "obs-2", K::Observation, "2024-03-01T13:00:00Z"),
        ("AAPL", "0001", K::Filing, "2024-02-20T12:00:00Z"),
        ("CPI", "ev-1", K::Event, "2024-03-01T10:00:00Z"),
    ];
    let records: Vec<NewRecord> = rows.iter().map(|r| record(r.0, r.1, r.2, r.3)).collect();
    store.put_records(&records).expect("records stored");
    add_headline(
        &store,
        ("AAPL", "h1"),
        "Apple ships",
        "2024-03-01T15:00:00Z",
    );
    add_headline(&store, ("SPY", "h2"), "Index rises", "2024-03-01T16:00:00Z");
    let features = [
        feature(("AAPL", "gpa"), "2023-12-30", 0.31, "2024-02-20T13:00:00Z"),
        feature(("AAPL", "sim_cosine"), "0001", 0.87, "2024-02-20T13:00:00Z"),
        feature(
            ("AAPL", "sestm_score"),
            "2024-03-01",
            0.4,
            "2024-03-01T15:30:00Z",
        ),
    ];
    store.put_features(&features).expect("features stored");
    let bars: Vec<BarRow> = ["SPY", "AAPL"]
        .into_iter()
        .flat_map(|symbol| {
            ["2024-02-27", "2024-02-28", "2024-02-29", "2024-03-01"]
                .map(|d| bar_row(symbol, day(d)))
        })
        .collect();
    store
        .upsert_bars(&bars, at("2024-03-01T22:00:00Z"))
        .expect("bars stored");
    let previous = NewProposal {
        agent_id: AGENT_ID,
        session: day("2024-02-28"),
        seed: 7,
        bundle_sha256: "b",
        status: "valid",
        reason: None,
        allocation_json: Some(r#"{"allocation":{"tsmom-v1":"0.6"},"cash":"0.4"}"#),
        allocatable_json: "[]",
        created_at: at("2024-02-28T22:30:00Z"),
    };
    assert!(store.put_proposal(&previous).expect("proposal stored"));
    store
}

fn load(store: &Store) -> BundleInputs {
    load_inputs(
        store,
        &parse(CONFIG).expect("the config parses"),
        AGENT_ID,
        &BTreeSet::new(),
        day("2024-03-01"),
        at(CREATED),
    )
    .expect("load_inputs succeeds")
}

fn parsed(store: &Store) -> serde_json::Value {
    serde_json::from_str(&build(&load(store), MAX_BYTES)).expect("json")
}

fn close(value: &serde_json::Value, expected: f64) -> bool {
    value
        .as_f64()
        .is_some_and(|found| (found - expected).abs() < 1e-9)
}

fn sestm_of_aapl(value: &serde_json::Value) -> &serde_json::Value {
    value["headlines"]
        .as_array()
        .and_then(|rows| rows.iter().find(|row| row["symbol"] == "AAPL"))
        .map_or(&serde_json::Value::Null, |row| &row["sestm"])
}

/// Inserts rows available before the cut and known after `created_at`; returns the number of
/// features stored.
fn insert_late(store: &Store, seed: u64) -> usize {
    let mut rng = Rng(seed);
    let rng = &mut rng;
    ["h1", "h2"].iter().for_each(|external| {
        let id = record_ids(store, K::Headline)[*external];
        let newer = NewDocument {
            sanitizer_version: 2,
            ..document(id, "rewritten", (rng.early(), rng.late()))
        };
        assert!(
            store.put_document(&newer).expect("document stored"),
            "seed {seed}"
        );
    });
    let records: Vec<NewRecord> = (0..4)
        .map(|n| NewRecord {
            received_at: rng.not_before_cut(),
            entity: rng.pick(&ENTITIES[..2]).to_string(),
            ..record("X", &format!("late{seed}-{n}"), K::Headline, CUT)
        })
        .collect();
    store.put_records(&records).expect("records stored");
    let ids = record_ids(store, K::Headline);
    (0..4).for_each(|n| {
        let doc = document(
            ids[&format!("late{seed}-{n}")],
            "late news",
            (rng.early(), rng.late()),
        );
        assert!(
            store.put_document(&doc).expect("document stored"),
            "seed {seed}"
        );
    });
    let keys: Vec<(&str, &str, &str)> = [
        ("AAPL", "gpa", "2023-12-30"),
        ("AAPL", "sim_cosine", "0001"),
        ("AAPL", "sestm_score", "2024-03-01"),
    ]
    .into_iter()
    .chain((0..21).map(|_| (*rng.pick(&ENTITIES), *rng.pick(&NAMES), *rng.pick(&PERIODS))))
    .collect();
    let hashes: Vec<String> = (0..keys.len())
        .map(|n| format!("late-{seed}-{n}"))
        .collect();
    let features: Vec<NewFeature> = keys
        .iter()
        .zip(&hashes)
        .map(|(key, hash)| NewFeature {
            version: 2,
            available_at: rng.early(),
            computed_at: rng.late(),
            inputs_sha256: hash,
            ..feature(
                (key.0, key.1),
                key.2,
                f64::from(u32::try_from(rng.below(10_000)).expect("value")) / 100.0,
                CUT,
            )
        })
        .collect();
    let stored = store.put_features(&features).expect("features stored");
    // A valid proposal of session 2024-02-29 stored one second after `created_at` or later.
    let proposal = NewProposal {
        agent_id: AGENT_ID,
        session: day("2024-02-29"),
        seed: 7,
        bundle_sha256: "b",
        status: "valid",
        reason: None,
        allocation_json: Some(B),
        allocatable_json: "[]",
        created_at: rng.late(),
    };
    assert!(
        store.put_proposal(&proposal).expect("proposal stored"),
        "seed {seed}"
    );
    stored.inserted
}

#[test]
fn the_seeded_store_bundle_holds_the_rows_the_pins_rely_on() {
    let value = parsed(&seeded_store());
    assert_eq!(value["headlines"].as_array().map(Vec::len), Some(2));
    assert!(close(sestm_of_aapl(&value), 0.4), "{value}");
    assert_eq!(value["filings"].as_array().map(Vec::len), Some(1));
    assert!(close(&value["filings"][0]["sim_cosine"], 0.87));
    assert_eq!(value["fundamentals"].as_array().map(Vec::len), Some(1));
    assert!(close(&value["fundamentals"][0]["gpa"], 0.31));
    assert_eq!(value["previous_allocation"]["cash"], "0.4");
}

#[test]
fn rows_available_before_the_cut_and_known_after_created_at_leave_the_bytes_unchanged() {
    // R-980 (2), D-297, D-285: three seeds, each on its own seeded store, insert late documents,
    // features and a proposal; `load_inputs` and `build` give the same result.
    SEEDS.iter().for_each(|seed| {
        let store = seeded_store();
        let before = load(&store);
        let bytes = build(&before, MAX_BYTES);
        assert_eq!(insert_late(&store, *seed), 24, "seed {seed}");
        let after = load(&store);
        assert_eq!(after, before, "seed {seed}");
        assert_eq!(build(&after, MAX_BYTES), bytes, "seed {seed}");
    });
}

#[test]
fn a_sestm_score_computed_at_created_at_changes_the_bytes() {
    let store = seeded_store();
    let bytes = build(&load(&store), MAX_BYTES);
    let row = NewFeature {
        version: 2,
        available_at: at("2024-03-01T20:00:00Z"),
        computed_at: at(CREATED),
        inputs_sha256: "control",
        ..feature(("AAPL", "sestm_score"), "2024-03-01", 0.9, CUT)
    };
    assert_eq!(
        store.put_features(&[row]).expect("feature stored").inserted,
        1
    );
    let changed = build(&load(&store), MAX_BYTES);
    assert_ne!(changed, bytes);
    let value: serde_json::Value = serde_json::from_str(&changed).expect("json");
    assert!(close(sestm_of_aapl(&value), 0.9), "{value}");
}
