//! R-759: `load_inputs` fills the identity, the universe, the strategies and `macro`, reading
//! records strictly before the cut (S65-X01, S65-X02, D-133, D-158; Arch 6.9 "`BundleInputs`,
//! filled", D-262, D-263).

use std::collections::{BTreeMap, BTreeSet};

use chrono::{DateTime, Duration, NaiveDate, Utc};
use pt_agent::bundle::{BundleInputs, MacroRow, StrategyRow, UniverseRow};
use pt_agent::store_view::load_inputs;
use pt_config::config::{parse, Config};
use pt_store::db::Store;
use pt_store::pit::{FetchLog, NewRecord, RecordKind};

const CONFIG: &str =
    "[[universe]]\nsymbol = \"TLT\"\nasset_class = \"treasury\"\nshortable = false\n\n\
[[universe]]\nsymbol = \"SPY\"\nasset_class = \"equity\"\nshortable = true\n\n\
[agent]\ntools = [\"xsmom-v1\", \"tsmom-v1\"]\n";
const AGENT_ID: &str = "agent-0123456789abcdef";

fn at(text: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(text)
        .expect("an instant")
        .with_timezone(&Utc)
}

fn cut() -> DateTime<Utc> {
    at("2024-03-01T21:00:00Z")
}

fn config() -> Config {
    parse(CONFIG).expect("the config parses")
}

fn observation(
    id: &str,
    entity: &str,
    available: DateTime<Utc>,
    fields: &[(&str, &str)],
) -> NewRecord {
    NewRecord {
        source: "fred".into(),
        kind: RecordKind::Observation,
        external_id: id.into(),
        entity: entity.into(),
        published_at: None,
        received_at: available,
        payload_sha256: "p".into(),
        fields: fields
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect::<BTreeMap<_, _>>(),
    }
}

fn row(series: &str, date: &str, value: &str, available: &str, backfilled: bool) -> MacroRow {
    MacroRow {
        series: series.into(),
        date: date.into(),
        value: value.into(),
        available_at: at(available),
        backfilled,
    }
}

fn load(store: &Store, allocatable: &[&str]) -> BundleInputs {
    let allocatable: BTreeSet<String> = allocatable.iter().map(|s| s.to_string()).collect();
    let session = NaiveDate::from_ymd_opt(2024, 3, 1).expect("a date");
    load_inputs(
        store,
        &config(),
        AGENT_ID,
        &allocatable,
        session,
        at("2024-03-01T22:30:00Z"),
    )
    .expect("load_inputs succeeds")
}

#[test]
fn identity_universe_and_strategies_come_from_the_arguments_and_the_config() {
    // R-759: cut_at 2024-03-01T21:00:00Z; SPY and TLT as etf, in symbol order; two agent.tools
    // in id order; the allocatable argument sets the flag; every other section empty (D-263).
    let store = Store::open_in_memory().expect("a store");
    let inputs = load(&store, &["tsmom-v1"]);
    let expected = BundleInputs {
        agent_id: AGENT_ID.to_string(),
        session: NaiveDate::from_ymd_opt(2024, 3, 1).expect("a date"),
        cut_at: cut(),
        created_at: at("2024-03-01T22:30:00Z"),
        universe: ["SPY", "TLT"]
            .map(|s| UniverseRow {
                symbol: s.into(),
                kind: "etf".into(),
            })
            .to_vec(),
        strategies: [("tsmom-v1", true), ("xsmom-v1", false)]
            .map(|(id, allocatable)| StrategyRow {
                id: id.into(),
                allocatable,
            })
            .to_vec(),
        previous_allocation: None,
        prices: vec![],
        macro_rows: vec![],
        events: vec![],
        filings: vec![],
        fundamentals: vec![],
        headlines: vec![],
    };
    assert_eq!(inputs, expected);
}

#[test]
fn an_empty_allocatable_set_marks_every_strategy_false() {
    // R-759, edge row E: no allocatable ID gives allocatable false for both tools.
    let store = Store::open_in_memory().expect("a store");
    let flags: Vec<(String, bool)> = load(&store, &[])
        .strategies
        .into_iter()
        .map(|s| (s.id, s.allocatable))
        .collect();
    assert_eq!(
        flags,
        [
            ("tsmom-v1".to_string(), false),
            ("xsmom-v1".to_string(), false)
        ]
    );
}

#[test]
fn macro_reads_observations_strictly_before_the_cut() {
    // R-759: available 20:59:59Z is in; 21:00:00Z and 21:00:01Z are not.
    let store = Store::open_in_memory().expect("a store");
    let one = Duration::seconds(1);
    store
        .put_records(&[
            observation(
                "a",
                "CPI",
                cut() - one,
                &[("date", "2024-02-01"), ("value", "3.1")],
            ),
            observation(
                "b",
                "CPI",
                cut(),
                &[("date", "2024-02-02"), ("value", "3.2")],
            ),
            observation(
                "c",
                "CPI",
                cut() + one,
                &[("date", "2024-02-03"), ("value", "3.3")],
            ),
        ])
        .expect("records stored");
    let expected = [row(
        "CPI",
        "2024-02-01",
        "3.1",
        "2024-03-01T20:59:59Z",
        false,
    )];
    assert_eq!(load(&store, &[]).macro_rows, expected);
}

#[test]
fn macro_lists_the_latest_three_observations_of_each_entity() {
    // R-759: four observations of one entity before the cut give the latest three, and the
    // other entities keep their own rows.
    let store = Store::open_in_memory().expect("a store");
    let day = |n: i64| at("2024-02-26T10:00:00Z") + Duration::days(n);
    let mut records: Vec<NewRecord> = (0..4)
        .map(|n| {
            let date = format!("2024-02-{}", 23 + n);
            let value = format!("4.{n}");
            observation(
                &format!("d{n}"),
                "DGS10",
                day(n),
                &[("date", &date), ("value", &value)],
            )
        })
        .collect();
    records.push(observation(
        "u0",
        "UNRATE",
        day(0),
        &[("date", "2024-01"), ("value", "3.7")],
    ));
    store.put_records(&records).expect("records stored");
    let mut rows = load(&store, &[]).macro_rows;
    rows.sort_by(|a, b| (&a.series, &a.date).cmp(&(&b.series, &b.date)));
    let expected = [
        row("DGS10", "2024-02-24", "4.1", "2024-02-27T10:00:00Z", false),
        row("DGS10", "2024-02-25", "4.2", "2024-02-28T10:00:00Z", false),
        row("DGS10", "2024-02-26", "4.3", "2024-02-29T10:00:00Z", false),
        row("UNRATE", "2024-01", "3.7", "2024-02-26T10:00:00Z", false),
    ];
    assert_eq!(rows, expected);
}

#[test]
fn macro_cleans_the_value_and_reads_a_missing_date_as_empty() {
    // R-759: a control character is dropped from `value`; no field `date` gives "" (D-263).
    let store = Store::open_in_memory().expect("a store");
    store
        .put_records(&[observation(
            "v",
            "VIX",
            at("2024-02-29T12:00:00Z"),
            &[("value", "1\u{7}2.5")],
        )])
        .expect("records stored");
    let expected = [row("VIX", "", "12.5", "2024-02-29T12:00:00Z", false)];
    assert_eq!(load(&store, &[]).macro_rows, expected);
}

#[test]
fn macro_carries_the_backfilled_flag_of_the_record() {
    // R-759 (D-261, D-263): published before the first status-200 fetch of the source gives
    // backfilled true; a record of a source with no such fetch gives false.
    let store = Store::open_in_memory().expect("a store");
    store
        .log_fetch(&FetchLog {
            source: "fred",
            request_key: "k",
            started_at: at("2024-02-20T00:00:00Z"),
            status: 200,
            sha256: None,
            error: None,
        })
        .expect("fetch logged");
    let mut old = observation(
        "old",
        "PMI",
        at("2024-02-28T10:00:00Z"),
        &[("date", "2024-01")],
    );
    old.published_at = Some(at("2024-01-10T00:00:00Z"));
    store.put_records(&[old]).expect("records stored");
    let expected = [row("PMI", "2024-01", "", "2024-02-28T10:00:00Z", true)];
    assert_eq!(load(&store, &[]).macro_rows, expected);
}
