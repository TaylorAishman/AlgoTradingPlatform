//! R-750: the bundle of a session does not change when anything at or after its cut changes
//! (S65-F03, S155-R18, S65-X02, D-153). Replay check: three seeded rounds of random future
//! records, documents, features and bars leave `load_inputs` and `build` byte-identical; one
//! headline available one second before the cut changes the bytes.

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
const ENTITIES: [&str; 3] = ["SPY", "AAPL", "ZZZ"];
const KINDS: [K; 6] = [
    K::Observation,
    K::Filing,
    K::Fundamental,
    K::Headline,
    K::Event,
    K::Document,
];

/// A document's `available_at` and `computed_at`.
type Span = (DateTime<Utc>, DateTime<Utc>);

fn at(text: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(text)
        .expect("an instant")
        .with_timezone(&Utc)
}

fn day(text: &str) -> NaiveDate {
    text.parse().expect("a date")
}

/// A splitmix64 generator: the same seed always gives the same sequence.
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

    // At the cut one time in three, else up to ten days after it.
    fn not_before_cut(&mut self) -> DateTime<Utc> {
        let seconds = self.below_i64(864_000) * i64::from(self.below(3) != 0);
        at(CUT) + Duration::seconds(seconds)
    }

    fn pick<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        &items[usize::try_from(self.below(items.len() as u64)).expect("an index")]
    }

    /// A price between 200.00 and 1099.99.
    fn price(&mut self) -> Decimal {
        Decimal::new(self.below_i64(90_000) + 20_000, 2)
    }

    /// An instant between 2024-03-01T00:00:00Z and `created_at`.
    fn computed(&mut self) -> DateTime<Utc> {
        at("2024-03-01T00:00:00Z") + Duration::seconds(self.below_i64(22 * 3600 + 1800))
    }
}

fn record(entity: &str, external_id: &str, kind: K, received: &str) -> NewRecord {
    let fields = [
        ("date", "2024-02-29"),
        ("value", "4.25"),
        ("form", "10-K"),
        ("period_end", "2023-12-30"),
        ("name", "CPI"),
        ("scheduled_at", "2024-03-05T14:00:00Z"),
    ]
    .map(|(k, v)| (k.to_string(), v.to_string()));
    let fields = BTreeMap::from(fields);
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

fn document(record_id: i64, text: &str, times: Span) -> NewDocument<'_> {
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

fn bar_row(symbol: &str, date: NaiveDate, close: Decimal) -> BarRow {
    let price = Price::new(close).expect("a price");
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
                .map(|d| bar_row(symbol, day(d), Decimal::new(10_000, 2)))
        })
        .collect();
    store
        .upsert_bars(&bars, at("2024-03-01T22:00:00Z"))
        .expect("bars stored");
    let previous = NewProposal {
        agent_id: AGENT_ID,
        session: day("2024-02-29"),
        seed: 7,
        bundle_sha256: "b",
        status: "valid",
        reason: None,
        allocation_json: Some(r#"{"allocation":{"tsmom-v1":"0.6"},"cash":"0.4"}"#),
        allocatable_json: "[]",
        created_at: at("2024-02-29T22:30:00Z"),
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

fn insert_future(store: &Store, round: i64, seed: u64) -> usize {
    let mut rng = Rng(seed);
    let rng = &mut rng;
    let records: Vec<NewRecord> = KINDS
        .iter()
        .flat_map(|kind| (0..8u64).map(move |n| (*kind, n)))
        .map(|(kind, n)| NewRecord {
            published_at: [None, Some(at("2024-02-01T00:00:00Z"))][usize::from(n % 2 == 0)],
            received_at: rng.not_before_cut(),
            entity: rng.pick(&ENTITIES).to_string(),
            ..record(
                "X",
                &format!("r{seed}-{}-{n}", kind.as_str()),
                kind,
                "2024-03-01T21:00:00Z",
            )
        })
        .collect();
    let stored = store
        .put_records(&records)
        .expect("records stored")
        .inserted;
    let ids: Vec<i64> = KINDS
        .iter()
        .flat_map(|kind| record_ids(store, *kind).into_values())
        .collect();
    let documents: Vec<NewDocument> = ids
        .iter()
        .map(|id| document(*id, "future", (rng.not_before_cut(), rng.computed())))
        .collect();
    documents.iter().for_each(|d| {
        store.put_document(d).expect("document stored");
    });
    let h1 = record_ids(store, K::Headline)["h1"];
    let newer = document(h1, "rewritten", (rng.not_before_cut(), rng.computed()));
    let newer = NewDocument {
        sanitizer_version: 2,
        ..newer
    };
    store.put_document(&newer).expect("document stored");
    let periods = ["2024-03-01", "0001", "2023-12-30", "2024-06-30"];
    let features: Vec<NewFeature> = (0..24)
        .map(|_| NewFeature {
            version: 2 + u32::try_from(rng.below(8)).expect("version"),
            available_at: rng.not_before_cut(),
            computed_at: rng.computed(),
            ..feature(
                (
                    rng.pick(&ENTITIES),
                    rng.pick(&["gpa", "sim_cosine", "sestm_score"]),
                ),
                rng.pick(&periods),
                f64::from(u32::try_from(rng.below(10_000)).expect("value")) / 100.0,
                "2024-03-01T21:00:00Z",
            )
        })
        .collect();
    store.put_features(&features).expect("features stored");
    // Bars after the session and newer versions of earlier bars, fetched after `created_at`.
    let fetched =
        at(CREATED) + Duration::days(round + 1) + Duration::seconds(rng.below_i64(86_400));
    let bars: Vec<BarRow> = ["SPY", "AAPL"]
        .iter()
        .flat_map(|symbol| {
            let earlier = ["2024-02-28", "2024-02-29", "2024-03-01"].map(day);
            let later = (0..20).map(|n| day("2024-03-04") + Duration::days(n));
            earlier
                .into_iter()
                .chain(later)
                .map(move |date| (*symbol, date))
        })
        .map(|(symbol, date)| bar_row(symbol, date, rng.price()))
        .collect();
    store.upsert_bars(&bars, fetched).expect("bars stored");
    stored
}

#[test]
fn the_seeded_bundle_lists_a_row_of_every_part() {
    // R-750: the replay check is not vacuous, every part of the bundle holds a row.
    let store = seeded_store();
    let text = build(&load(&store), MAX_BYTES);
    let value: serde_json::Value = serde_json::from_str(&text).expect("json");
    let len = |key: &str| value[key].as_array().map_or(0, Vec::len);
    let parts = [
        "headlines",
        "macro",
        "events",
        "filings",
        "fundamentals",
        "universe",
    ];
    assert_eq!(parts.map(len), [2, 2, 1, 1, 1, 2]);
    assert_eq!(value["prices"]["SPY"].as_array().map(Vec::len), Some(3));
    assert_eq!(value["previous_allocation"]["cash"], "0.4");
}

#[test]
fn random_rows_at_or_after_the_cut_leave_the_bytes_unchanged() {
    // R-750: three seeds, each inserting random records, documents, features and bars of every
    // kind with `available_at >= cut`, later bars and newer bar versions fetched after
    // `created_at`: `load_inputs` and `build` give the same result each time.
    let store = seeded_store();
    let before = load(&store);
    let bytes = build(&before, MAX_BYTES);
    (1i64..).zip(SEEDS).for_each(|(round, seed)| {
        let stored = insert_future(&store, round, seed);
        assert_eq!(stored, 6 * 8, "seed {seed}");
        let after = load(&store);
        assert_eq!(after, before, "seed {seed}");
        assert_eq!(build(&after, MAX_BYTES), bytes, "seed {seed}");
    });
}

#[test]
fn only_a_headline_before_the_cut_changes_the_bytes() {
    // R-750: a headline available at the cut leaves the bytes unchanged; one available 20:59:59Z,
    // one second before the cut, changes them.
    let store = seeded_store();
    let bytes = build(&load(&store), MAX_BYTES);
    add_headline(
        &store,
        ("AAPL", "edge"),
        "Edge news",
        "2024-03-01T21:00:00Z",
    );
    assert_eq!(build(&load(&store), MAX_BYTES), bytes);
    add_headline(
        &store,
        ("AAPL", "early"),
        "Late news",
        "2024-03-01T20:59:59Z",
    );
    let changed = build(&load(&store), MAX_BYTES);
    assert_ne!(changed, bytes);
    assert!(changed.contains("Late news"));
    assert!(!changed.contains("Edge news"));
}
