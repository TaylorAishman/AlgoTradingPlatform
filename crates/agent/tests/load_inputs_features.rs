//! R-736: `load_inputs` fills `events`, `filings` and `fundamentals` from rows known at
//! `created_at` (D-133, D-134, D-261, D-263, D-269, S65-X02; Arch 6.9 "`BundleInputs`, filled",
//! rows `events`, `filings`, `fundamentals`).

use std::collections::{BTreeMap, BTreeSet};

use chrono::{DateTime, NaiveDate, Utc};
use pt_agent::bundle::{build, BundleInputs};
use pt_agent::store_view::load_inputs;
use pt_config::config::{parse, Config};
use pt_store::db::Store;
use pt_store::pit::{FetchLog, NewFeature, NewRecord, RecordKind};

const UNIVERSE: &str =
    "[[universe]]\nsymbol = \"SPY\"\nasset_class = \"equity\"\nshortable = true\n\n\
[[universe]]\nsymbol = \"AAPL\"\nasset_class = \"equity\"\nshortable = true\n\n\
[[universe]]\nsymbol = \"NVDA\"\nasset_class = \"equity\"\nshortable = true\n\n";
const STOCKS: &str = "[[stocks]]\nsymbol = \"AAPL\"\ncik = \"320193\"\nsic = 3571\n\n";
const AGENT: &str = "[agent]\ntools = [\"tsmom-v1\"]\n";
/// A feature value is stored as a SQLite REAL and read back unchanged.
const TOL: f64 = 1e-12;

fn at(text: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(text)
        .expect("an instant")
        .with_timezone(&Utc)
}

fn config(stocks: bool) -> Config {
    let stocks = if stocks { STOCKS } else { "" };
    parse(&format!("{UNIVERSE}{stocks}{AGENT}")).expect("the config parses")
}

/// A record of source `edgar`, `who` being its entity and external ID, never published.
fn rec(kind: RecordKind, who: (&str, &str), received: &str, fields: &[(&str, &str)]) -> NewRecord {
    NewRecord {
        source: "edgar".into(),
        kind,
        external_id: who.1.into(),
        entity: who.0.into(),
        published_at: None,
        received_at: at(received),
        payload_sha256: "p".into(),
        fields: fields
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect::<BTreeMap<_, _>>(),
    }
}

fn event(name: &str, received: &str, scheduled: Option<&str>) -> NewRecord {
    let fields: Vec<(&str, &str)> = [("name", name)]
        .into_iter()
        .chain(scheduled.map(|s| ("scheduled_at", s)))
        .collect();
    rec(RecordKind::Event, ("FOMC", name), received, &fields)
}

fn filing(entity: &str, received: &str, period_end: Option<&str>) -> NewRecord {
    let fields: Vec<(&str, &str)> = period_end
        .map(|p| [("form", "10-K"), ("period_end", p)])
        .into_iter()
        .flatten()
        .collect();
    rec(RecordKind::Filing, (entity, "x-1"), received, &fields)
}

/// A feature version of `key` (entity, name, period) with `times` (available, computed).
fn feat<'a>(key: [&'a str; 3], value: f64, times: (&'a str, &'a str)) -> NewFeature<'a> {
    NewFeature {
        entity: key[0],
        name: key[1],
        version: 1,
        period: key[2],
        value,
        available_at: at(times.0),
        computed_at: at(times.1),
        inputs_sha256: times.1,
    }
}

fn load(store: &Store, cfg: &Config) -> BundleInputs {
    load_inputs(
        store,
        cfg,
        "agent-0123456789abcdef",
        &BTreeSet::new(),
        NaiveDate::from_ymd_opt(2024, 3, 1).expect("a date"),
        at("2024-03-01T22:30:00Z"),
    )
    .expect("load_inputs succeeds")
}

fn near(actual: Option<f64>, want: f64) -> bool {
    actual.is_some_and(|v| (v - want).abs() < TOL)
}

#[test]
fn events_list_the_next_fourteen_days_by_scheduled_instant() {
    // R-736: the cut is 2024-03-01T21:00:00Z. 03-12 (with an offset) and a later January event
    // are listed; 04-01, 02-28, no field, a date only and a record at the cut are not; no name
    // gives "".
    let store = Store::open_in_memory().expect("a store");
    let jan = "2024-01-10T12:00:00Z";
    let rows = [
        event("FOMC", jan, Some("2024-03-12T14:00:00-04:00")),
        event("Jobs", jan, Some("2024-03-08T13:30:00Z")),
        event("April", jan, Some("2024-04-01T18:00:00Z")),
        event("Past", jan, Some("2024-02-28T18:00:00Z")),
        event("NoField", jan, None),
        event("DateOnly", jan, Some("2024-03-12")),
        event("Late", "2024-03-01T21:00:00Z", Some("2024-03-12T18:00:00Z")),
        rec(
            RecordKind::Event,
            ("FOMC", "n"),
            jan,
            &[("scheduled_at", "2024-03-05T00:00:00Z")],
        ),
    ];
    store.put_records(&rows).expect("stored");
    let mut listed: Vec<_> = load(&store, &config(false))
        .events
        .into_iter()
        .map(|e| (e.name, e.scheduled_at, e.backfilled))
        .collect();
    listed.sort();
    assert_eq!(
        listed,
        vec![
            ("".to_string(), at("2024-03-05T00:00:00Z"), false),
            ("FOMC".to_string(), at("2024-03-12T18:00:00Z"), false),
            ("Jobs".to_string(), at("2024-03-08T13:30:00Z"), false),
        ]
    );
}

#[test]
fn filings_carry_the_sim_cosine_known_at_created_at() {
    // R-736, D-269: AAPL of 02-20 gets the version computed 20:00Z (0.8125), not the one computed
    // 23:00Z (0.5), not the other period; 01-15 is not listed; MSFT, computed 23:00Z only, and
    // a feature available at the cut give null; `AA`, U+0007, `PL` is `AAPL`, with "" fields.
    let store = Store::open_in_memory().expect("a store");
    let day = "2024-02-20T12:00:00Z";
    let rows = [
        filing("AAPL", day, Some("2023-12-30")),
        filing("AAPL", "2024-01-15T12:00:00Z", Some("2023-09-30")),
        filing("MSFT", day, Some("2023-12-31")),
        filing("TSLA", day, Some("2023-12-31")),
        filing("AA\u{7}PL", "2024-02-21T12:00:00Z", None),
    ]
    .map(|f| NewRecord {
        external_id: format!("{}-{}", f.entity, f.received_at.date_naive()),
        ..f
    });
    store.put_records(&rows).expect("stored");
    let (early, late) = ("2024-03-01T20:00:00Z", "2024-03-01T23:00:00Z");
    let features = [
        feat(
            ["AAPL", "sim_cosine", "AAPL-2024-02-20"],
            0.8125,
            (day, early),
        ),
        feat(["AAPL", "sim_cosine", "AAPL-2024-02-20"], 0.5, (day, late)),
        feat(["AAPL", "sim_cosine", "other"], 0.1, (day, early)),
        feat(["MSFT", "sim_cosine", "MSFT-2024-02-20"], 0.7, (day, late)),
        feat(
            ["TSLA", "sim_cosine", "TSLA-2024-02-20"],
            0.6,
            ("2024-03-01T21:00:00Z", early),
        ),
    ];
    store.put_features(&features).expect("features stored");
    let mut listed = load(&store, &config(true)).filings;
    listed.sort_by(|a, b| (&a.symbol, a.available_at).cmp(&(&b.symbol, b.available_at)));
    let shown: Vec<_> = listed
        .iter()
        .map(|f| (f.symbol.as_str(), f.form.as_str(), f.period_end.as_str()))
        .collect();
    assert_eq!(
        shown,
        vec![
            ("AAPL", "10-K", "2023-12-30"),
            ("AAPL", "", ""),
            ("MSFT", "10-K", "2023-12-31"),
            ("TSLA", "10-K", "2023-12-31"),
        ]
    );
    assert_eq!(listed[0].available_at, at(day));
    assert!(near(listed[0].sim_cosine, 0.8125));
    assert_eq!(listed[1].sim_cosine, None);
    assert_eq!(listed[2].sim_cosine, None);
    assert_eq!(listed[3].sim_cosine, None);
}

#[test]
fn fundamentals_hold_the_latest_gpa_of_each_stock_known_at_created_at() {
    // R-736: AAPL gets 0.35 of period 2023-12-30 (available 02-01); the row available at the cut
    // and the one computed 23:00Z are not used; NVDA is no stock; without `[[stocks]]` none.
    let store = Store::open_in_memory().expect("a store");
    let (early, late) = ("2024-03-01T20:00:00Z", "2024-03-01T23:00:00Z");
    let features = [
        feat(
            ["AAPL", "gpa", "2022-12-31"],
            0.3,
            ("2023-02-01T12:00:00Z", early),
        ),
        feat(
            ["AAPL", "gpa", "2023-12-30"],
            0.35,
            ("2024-02-01T12:00:00Z", early),
        ),
        feat(
            ["AAPL", "gpa", "2024-02-24"],
            0.4,
            ("2024-03-01T21:00:00Z", early),
        ),
        feat(
            ["AAPL", "gpa", "2024-01-27"],
            0.9,
            ("2024-02-15T12:00:00Z", late),
        ),
        feat(
            ["NVDA", "gpa", "2023-12-31"],
            0.6,
            ("2024-02-01T12:00:00Z", early),
        ),
    ];
    store.put_features(&features).expect("features stored");
    let rows = load(&store, &config(true)).fundamentals;
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].symbol, "AAPL");
    assert_eq!(rows[0].period_end, "2023-12-30");
    assert!(near(Some(rows[0].gpa), 0.35));
    assert!(load(&store, &config(false)).fundamentals.is_empty());
}

#[test]
fn backfilled_flags_of_events_and_filings_are_counted_by_build() {
    // R-736, D-261: one backfilled and one live event and filing; two rows are flagged and
    // `build` writes `"backfilled":2`; empty stores give three empty lists.
    let empty = load(&Store::open_in_memory().expect("a store"), &config(true));
    assert!(empty.events.is_empty() && empty.filings.is_empty() && empty.fundamentals.is_empty());
    let store = Store::open_in_memory().expect("a store");
    store
        .log_fetch(&FetchLog {
            source: "edgar",
            request_key: "k",
            started_at: at("2024-02-01T00:00:00Z"),
            status: 200,
            sha256: None,
            error: None,
        })
        .expect("fetch logged");
    let old = Some(at("2024-01-10T00:00:00Z"));
    let backfilled = |row: NewRecord| NewRecord {
        published_at: old,
        ..row
    };
    let sched = Some("2024-03-05T00:00:00Z");
    let rows = [
        backfilled(event("Old", "2024-02-02T00:00:00Z", sched)),
        event("Live", "2024-02-02T00:00:00Z", sched),
        backfilled(filing("AAPL", "2024-02-20T12:00:00Z", Some("2023-12-30"))),
        NewRecord {
            external_id: "y-2".into(),
            ..filing("AAPL", "2024-02-21T12:00:00Z", Some("2023-12-30"))
        },
    ];
    store.put_records(&rows).expect("stored");
    let inputs = load(&store, &config(true));
    let flagged = |name: &str| inputs.events.iter().any(|e| e.name == name && e.backfilled);
    assert!(flagged("Old") && !flagged("Live") && inputs.events.len() == 2);
    let filed: Vec<_> = inputs.filings.iter().map(|f| f.backfilled).collect();
    assert_eq!(filed.iter().filter(|b| **b).count(), 1);
    assert_eq!(filed.len(), 2);
    assert!(build(&inputs, usize::MAX).contains("\"backfilled\":2"));
}
