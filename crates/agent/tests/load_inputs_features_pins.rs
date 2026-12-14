//! R-978: `sim_cosine` of a filing and `gpa` of a fundamental row come from the last feature row
//! by `available_at`, then `id`, of the stored entity (D-289, D-286, S65-X02; Arch 6.9
//! "`load_inputs`, exact"). Every call is for session 2024-03-01 (cut 2024-03-01T21:00:00Z) with
//! `created_at` 2024-03-01T22:30:00Z.

use std::collections::{BTreeMap, BTreeSet};

use chrono::{DateTime, NaiveDate, Utc};
use pt_agent::bundle::BundleInputs;
use pt_agent::store_view::load_inputs;
use pt_config::config::{parse, Config};
use pt_store::db::Store;
use pt_store::pit::{NewFeature, NewRecord, RecordKind};

const CONFIG: &str =
    "[[universe]]\nsymbol = \"SPY\"\nasset_class = \"equity\"\nshortable = true\n\n\
[[universe]]\nsymbol = \"AAPL\"\nasset_class = \"equity\"\nshortable = true\n\n\
[[universe]]\nsymbol = \"NVDA\"\nasset_class = \"equity\"\nshortable = true\n\n\
[[stocks]]\nsymbol = \"AAPL\"\ncik = \"320193\"\nsic = 3571\n\n\
[agent]\ntools = [\"tsmom-v1\"]\n";
const FEB20: &str = "2024-02-20T12:00:00Z";
const FEB21: &str = "2024-02-21T12:00:00Z";
/// R-978: a value is compared within 1e-9.
const TOL: f64 = 1e-9;

fn at(text: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(text)
        .expect("an instant")
        .with_timezone(&Utc)
}

fn day(text: &str) -> NaiveDate {
    text.parse().expect("a date")
}

fn config() -> Config {
    parse(CONFIG).expect("the config parses")
}

/// A `filing` record of source `edgar`, never published, received at `received`; `ids` is
/// (entity, external ID).
fn filing(ids: (&str, &str), received: &str) -> NewRecord {
    NewRecord {
        source: "edgar".into(),
        kind: RecordKind::Filing,
        external_id: ids.1.into(),
        entity: ids.0.into(),
        published_at: None,
        received_at: at(received),
        payload_sha256: "p".into(),
        fields: BTreeMap::new(),
    }
}

/// A version 1 feature of `key` (entity, name, period), available at `available`, computed
/// 2024-03-01T20:00:00Z, its `inputs_sha256` being `sha`.
fn feature<'a>(key: [&'a str; 3], value: f64, available: &str, sha: &'a str) -> NewFeature<'a> {
    NewFeature {
        entity: key[0],
        name: key[1],
        version: 1,
        period: key[2],
        value,
        available_at: at(available),
        computed_at: at("2024-03-01T20:00:00Z"),
        inputs_sha256: sha,
    }
}

/// `load_inputs` on a store of the given records and features, with the calendar stored.
fn run(records: &[NewRecord], features: &[NewFeature]) -> BundleInputs {
    let store = Store::open_in_memory().expect("a store");
    store
        .put_sessions(&[day("2024-02-28"), day("2024-02-29"), day("2024-03-01")])
        .expect("sessions stored");
    store.put_records(records).expect("records stored");
    store.put_features(features).expect("features stored");
    load_inputs(
        &store,
        &config(),
        "agent-0123456789abcdef",
        &BTreeSet::new(),
        day("2024-03-01"),
        at("2024-03-01T22:30:00Z"),
    )
    .expect("load_inputs succeeds")
}

fn near(actual: Option<f64>, want: f64) -> bool {
    actual.is_some_and(|v| (v - want).abs() < TOL)
}

/// The (symbol, sim_cosine) of the one filing row.
fn only_filing(inputs: &BundleInputs) -> (&str, Option<f64>) {
    assert_eq!(inputs.filings.len(), 1);
    (
        inputs.filings[0].symbol.as_str(),
        inputs.filings[0].sim_cosine,
    )
}

fn sim_features<'a>(period: &'a str, with_computed_now: bool) -> Vec<NewFeature<'a>> {
    let key = ["AAPL", "sim_cosine", period];
    let now = NewFeature {
        computed_at: at("2024-03-01T22:30:00Z"),
        ..feature(key, 0.625, FEB21, "s3")
    };
    [
        Some(feature(key, 0.25, FEB20, "s1")),
        Some(feature(key, 0.5, FEB21, "s2")),
        with_computed_now.then_some(now),
        Some(feature(key, 0.75, "2024-03-01T21:00:00Z", "s4")),
    ]
    .into_iter()
    .flatten()
    .collect()
}

#[test]
fn sim_cosine_is_the_last_feature_known_at_created_at_by_available_at_then_id() {
    // R-978 (1): 0.75 is available at the cut, not read; 0.625 (computed at created_at, read)
    // and 0.5 share an available_at and the later stored wins; without it, 0.5.
    let rows = [filing(("AAPL", "f1"), FEB20)];
    let with = run(&rows, &sim_features("f1", true));
    let (symbol, sim) = only_filing(&with);
    assert_eq!(symbol, "AAPL");
    assert!(near(sim, 0.625), "got {sim:?}");
    let without = run(&rows, &sim_features("f1", false));
    assert!(near(only_filing(&without).1, 0.5));
}

#[test]
fn sim_cosine_matches_the_entity_and_external_id_as_stored() {
    // R-978 (2), Q-R29: a feature of another entity only gives None; a control character in an
    // entity or an external ID is kept when matching.
    let weird = "AA\u{7}PL";
    let other = run(
        &[filing((weird, "f2"), FEB20)],
        &[feature(["AAPL", "sim_cosine", "f2"], 0.5, FEB20, "a")],
    );
    assert_eq!(only_filing(&other), ("AAPL", None));
    let same = run(
        &[filing((weird, "f2"), FEB20)],
        &[feature([weird, "sim_cosine", "f2"], 0.5, FEB20, "a")],
    );
    assert!(near(only_filing(&same).1, 0.5));
    let cik = run(
        &[filing(("0000320193", "f3"), FEB20)],
        &[feature(["AAPL", "sim_cosine", "f3"], 0.5, FEB20, "a")],
    );
    assert_eq!(only_filing(&cik), ("0000320193", None));
    let id = run(
        &[filing(("AAPL", "f\u{7}4"), FEB20)],
        &[feature(["AAPL", "sim_cosine", "f4"], 0.5, FEB20, "a")],
    );
    assert_eq!(only_filing(&id).1, None);
}

#[test]
fn fundamentals_take_the_latest_gpa_by_available_at_then_id_of_a_stock_only() {
    // R-978 (3): 0.3 (available later) wins over 0.35; a third of the same available_at, stored
    // later, wins; NVDA and SPY are no stocks, so no row.
    let (first, second) = (
        feature(
            ["AAPL", "gpa", "2023-12-30"],
            0.35,
            "2024-02-01T12:00:00Z",
            "g1",
        ),
        feature(
            ["AAPL", "gpa", "2023-09-30"],
            0.3,
            "2024-02-10T12:00:00Z",
            "g2",
        ),
    );
    let third = feature(
        ["AAPL", "gpa", "2023-06-30"],
        0.4,
        "2024-02-10T12:00:00Z",
        "g3",
    );
    let others = ["NVDA", "SPY"].map(|entity| {
        feature(
            [entity, "gpa", "2023-12-30"],
            0.9,
            "2024-02-01T12:00:00Z",
            entity,
        )
    });
    let shown = |inputs: &BundleInputs| {
        inputs
            .fundamentals
            .iter()
            .map(|r| (r.symbol.clone(), r.gpa, r.period_end.clone()))
            .collect::<Vec<_>>()
    };
    let two = shown(&run(
        &[],
        &[
            first.clone(),
            second.clone(),
            others[0].clone(),
            others[1].clone(),
        ],
    ));
    assert_eq!(two.len(), 1);
    assert_eq!(
        (two[0].0.as_str(), two[0].2.as_str()),
        ("AAPL", "2023-09-30")
    );
    assert!(near(Some(two[0].1), 0.3));
    let three = shown(&run(&[], &[first, second, third]));
    assert_eq!(three.len(), 1);
    assert_eq!(
        (three[0].0.as_str(), three[0].2.as_str()),
        ("AAPL", "2023-06-30")
    );
    assert!(near(Some(three[0].1), 0.4));
}
