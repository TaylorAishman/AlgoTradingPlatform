//! R-959: `load_inputs` lists the three latest observations of an entity in the order
//! `available_at`, `published_at` (none first), `id` (D-265, S65-X02, S1-R65; Q-R22).

use std::collections::{BTreeMap, BTreeSet};

use chrono::{DateTime, NaiveDate, Utc};
use pt_agent::store_view::load_inputs;
use pt_config::config::parse;
use pt_store::db::Store;
use pt_store::pit::{NewRecord, RecordKind};

const CONFIG: &str =
    "[[universe]]\nsymbol = \"SPY\"\nasset_class = \"equity\"\nshortable = true\n\n\
[agent]\ntools = [\"tsmom-v1\"]\n";
const R: &str = "2024-03-01T12:00:00Z";

fn at(text: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(text)
        .expect("an instant")
        .with_timezone(&Utc)
}

/// An observation of `DGS10` named `name` through its field `value`, received at `R`.
fn rec(name: &str, published: Option<&str>) -> NewRecord {
    NewRecord {
        source: "fred".into(),
        kind: RecordKind::Observation,
        external_id: name.into(),
        entity: "DGS10".into(),
        published_at: published.map(at),
        received_at: at(R),
        payload_sha256: "p".into(),
        fields: BTreeMap::from([("value".to_string(), name.to_string())]),
    }
}

fn published(day: &str) -> Option<&str> {
    Some(match day {
        "26" => "2024-02-26T00:00:00Z",
        "27" => "2024-02-27T00:00:00Z",
        "28" => "2024-02-28T00:00:00Z",
        _ => "2024-02-29T00:00:00Z",
    })
}

fn four() -> Vec<NewRecord> {
    ["28", "26", "29", "27"]
        .map(|d| rec(&format!("p{d}"), published(d)))
        .to_vec()
}

/// The `value` texts listed for `series`, as one sorted list, after storing `batch` at once.
fn listed(batch: &[NewRecord], series: &str) -> Vec<String> {
    let store = Store::open_in_memory().expect("a store");
    store.put_records(batch).expect("the batch is stored");
    let session = NaiveDate::from_ymd_opt(2024, 3, 1).expect("a date");
    let inputs = load_inputs(
        &store,
        &parse(CONFIG).expect("the config parses"),
        "agent-0123456789abcdef",
        &BTreeSet::new(),
        session,
        at("2024-03-01T22:30:00Z"),
    )
    .expect("load_inputs succeeds");
    let mut values: Vec<String> = inputs
        .macro_rows
        .into_iter()
        .filter(|m| m.series == series)
        .map(|m| m.value)
        .collect();
    values.sort();
    values
}

fn three(days: &[&str]) -> Vec<NewRecord> {
    days.iter()
        .map(|d| rec(&format!("p{d}"), published(d)))
        .collect()
}

fn expect(names: &[&str]) -> Vec<String> {
    names.iter().map(|s| s.to_string()).collect()
}

#[test]
fn the_latest_three_are_the_latest_published_whatever_the_storage_order() {
    // R-959 (1) and (2): one available_at, so published_at decides; the batch reversed gives the same.
    let mut batch = four();
    assert_eq!(listed(&batch, "DGS10"), expect(&["p27", "p28", "p29"]));
    batch.reverse();
    assert_eq!(listed(&batch, "DGS10"), expect(&["p27", "p28", "p29"]));
}

#[test]
fn a_record_without_published_at_is_before_every_published_one() {
    // R-959 (3): the unpublished fourth record is the earliest, so it is the one dropped.
    let batch = [three(&["28", "29", "27"]), vec![rec("none", None)]].concat();
    assert_eq!(listed(&batch, "DGS10"), expect(&["p27", "p28", "p29"]));
}

#[test]
fn equal_published_at_falls_to_the_store_id_and_so_does_none() {
    // R-959 (4): id order among equal published_at, with and without the instant (pins).
    let names = ["first", "second", "third", "fourth"];
    let with: Vec<NewRecord> = names.map(|n| rec(n, Some("2024-02-28T00:00:00Z"))).to_vec();
    let without: Vec<NewRecord> = names.map(|n| rec(n, None)).to_vec();
    let expected = expect(&["fourth", "second", "third"]);
    assert_eq!(listed(&with, "DGS10"), expected);
    assert_eq!(listed(&without, "DGS10"), expected);
}

#[test]
fn a_later_available_at_wins_whatever_the_published_at() {
    // R-959 (5): `early` is published latest but received 12 hours after the others at R.
    let early = NewRecord {
        received_at: at("2024-02-29T12:00:00Z"),
        ..rec("early", published("29"))
    };
    let batch = [vec![early], three(&["28", "26", "27"])].concat();
    assert_eq!(listed(&batch, "DGS10"), expect(&["p26", "p27", "p28"]));
}

#[test]
fn each_entity_is_counted_on_its_own() {
    // R-959 (6): DGS10 and CPI in one batch; CPI's unpublished c0 is listed with c1.
    let cpi = |name: &str, day: Option<&str>| NewRecord {
        entity: "CPI".into(),
        ..rec(name, day)
    };
    let batch = [
        four(),
        vec![cpi("c1", Some("2024-02-01T00:00:00Z")), cpi("c0", None)],
    ]
    .concat();
    assert_eq!(listed(&batch, "DGS10"), expect(&["p27", "p28", "p29"]));
    assert_eq!(listed(&batch, "CPI"), expect(&["c0", "c1"]));
}
