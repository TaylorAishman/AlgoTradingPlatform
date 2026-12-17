//! R-1097 and R-1098: documents and features computed before `created_at` plus one second are
//! read by `load_inputs` and by the `features` tool, and none computed at or after it
//! (D-381, D-382, D-285, D-335; Arch 6.9 "Knowledge bound, exact"). Each call has its own
//! `Store::open_in_memory()`; every instant is fixed.

use std::collections::{BTreeMap, BTreeSet};

use chrono::{DateTime, NaiveDate, Utc};
use pt_agent::bundle::{build, BundleInputs};
use pt_agent::store_view::load_inputs;
use pt_agent::tools::{execute, ToolEnv};
use pt_agent::toolspec::ToolCall;
use pt_config::config::{parse, Config};
use pt_core::types::Symbol;
use pt_core::view::{FeatureName, MemoryView};
use pt_store::db::Store;
use pt_store::pit::{NewDocument, NewFeature, NewRecord, RecordKind, RecordQuery};
use serde_json::Value;

const CONFIG: &str =
    "[[universe]]\nsymbol = \"SPY\"\nasset_class = \"equity\"\nshortable = true\n\n\
[[universe]]\nsymbol = \"AAPL\"\nasset_class = \"equity\"\nshortable = true\n\n\
[[stocks]]\nsymbol = \"AAPL\"\ncik = \"320193\"\nsic = 3571\n\n\
[agent]\ntools = [\"tsmom-v1\"]\n";
/// The base config of "The tool fixture" (R-1098): SPY, TLT and AAPL in the universe.
const TOOL_CONFIG: &str =
    "[[universe]]\nsymbol = \"SPY\"\nasset_class = \"equity\"\nshortable = true\n\n\
[[universe]]\nsymbol = \"TLT\"\nasset_class = \"equity\"\nshortable = true\n\n\
[[universe]]\nsymbol = \"AAPL\"\nasset_class = \"equity\"\nshortable = true\n\n\
[[stocks]]\nsymbol = \"AAPL\"\ncik = \"320193\"\nsic = 3571\n\n\
[agent]\ntools = [\"tsmom-v1\"]\n";
const CREATED: &str = "2024-03-01T22:30:00Z";
const INSIDE: &str = "2024-03-01T22:30:00.5Z";
const LAST_NS: &str = "2024-03-01T22:30:00.999999999Z";
const BOUND: &str = "2024-03-01T22:30:01Z";
/// Tolerances of R-1097 and R-1098.
const TOL_LOAD: f64 = 1e-9;
const TOL_TOOL: f64 = 1e-12;

fn at(text: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(text)
        .expect("an instant")
        .with_timezone(&Utc)
}

fn config() -> Config {
    parse(CONFIG).expect("the config parses")
}

fn load_at(store: &Store, created_at: &str) -> BundleInputs {
    let (cfg, empty, when) = (config(), BTreeSet::new(), at(created_at));
    let session = "2024-03-01".parse::<NaiveDate>().expect("a date");
    load_inputs(store, &cfg, "agent-0123456789abcdef", &empty, session, when)
        .expect("load_inputs succeeds")
}

fn load(store: &Store) -> BundleInputs {
    load_at(store, CREATED)
}

/// Stores one record of AAPL of the kind, source and external ID, received at `received`.
fn put_record(store: &Store, kind: RecordKind, source: &str, id: &str, received: &str) {
    let record = NewRecord {
        source: source.into(),
        kind,
        external_id: id.into(),
        entity: "AAPL".into(),
        published_at: None,
        received_at: at(received),
        payload_sha256: format!("p-{id}"),
        fields: BTreeMap::new(),
    };
    store.put_records(&[record]).expect("record stored");
}

/// Stores a document of the first headline record: (version, text, computed_at).
fn put_document(store: &Store, doc: (u32, &str, &str)) {
    let query = RecordQuery {
        kind: RecordKind::Headline,
        entity: None,
        cut: at("2030-01-01T00:00:00Z"),
        available_from: None,
        limit: u32::MAX,
    };
    let record_id = store.records_before(&query).expect("records read")[0].id;
    let document = NewDocument {
        record_id,
        sanitizer_version: doc.0,
        text: doc.1,
        text_sha256: &format!("t-{}", doc.0),
        truncated: false,
        duplicate_of: None,
        stale: None,
        available_at: at("2024-03-01T15:00:00Z"),
        computed_at: at(doc.2),
    };
    assert!(store.put_document(&document).expect("document stored"));
}

/// Stores a version 1 feature of AAPL: (name, period, value, available_at, computed_at).
fn put_feature(store: &Store, row: (&str, &str, f64, &str, &str)) {
    let feature = NewFeature {
        entity: "AAPL",
        name: row.0,
        version: 1,
        period: row.1,
        value: row.2,
        available_at: at(row.3),
        computed_at: at(row.4),
        inputs_sha256: &format!("sha-{}-{}-{}", row.0, row.1, row.4),
    };
    store.put_features(&[feature]).expect("feature stored");
}

/// A store with one headline of AAPL and the documents (version, text, computed_at).
fn headline_store(docs: &[(u32, &str, &str)]) -> Store {
    let store = Store::open_in_memory().expect("a store");
    put_record(
        &store,
        RecordKind::Headline,
        "wire",
        "h1",
        "2024-03-01T15:00:00Z",
    );
    docs.iter().for_each(|doc| put_document(&store, *doc));
    store
}

fn texts(inputs: &BundleInputs) -> Vec<String> {
    inputs.headlines.iter().map(|h| h.text.clone()).collect()
}
fn close(got: Option<f64>, want: Option<f64>, tol: f64) {
    match (got, want) {
        (Some(g), Some(w)) => assert!((g - w).abs() < tol, "got {g}, want {w}"),
        _ => assert_eq!(got, want),
    }
}

fn doc_texts(computed: &str, created_at: &str) -> Vec<String> {
    texts(&load_at(
        &headline_store(&[(1, "in the second", computed)]),
        created_at,
    ))
}

fn sestm_at(computed: &str) -> Option<f64> {
    let store = headline_store(&[(1, "text", "2024-03-01T16:00:00Z")]);
    let row = (
        "sestm_score",
        "2024-03-01",
        0.5,
        "2024-03-01T20:00:00Z",
        computed,
    );
    put_feature(&store, row);
    let inputs = load(&store);
    assert_eq!(inputs.headlines.len(), 1);
    inputs.headlines[0].sestm
}

fn sim_cosine_at(computed: &str) -> Option<f64> {
    let store = Store::open_in_memory().expect("a store");
    put_record(
        &store,
        RecordKind::Filing,
        "edgar",
        "f1",
        "2024-02-20T12:00:00Z",
    );
    put_feature(
        &store,
        ("sim_cosine", "f1", 0.5, "2024-02-20T12:00:00Z", computed),
    );
    let inputs = load(&store);
    assert_eq!(inputs.filings.len(), 1);
    assert_eq!(inputs.filings[0].symbol, "AAPL");
    inputs.filings[0].sim_cosine
}

fn gpa_rows(computed: &str) -> Vec<(String, f64, String)> {
    let store = Store::open_in_memory().expect("a store");
    put_feature(
        &store,
        ("gpa", "2023-12-30", 0.3, "2024-02-01T12:00:00Z", computed),
    );
    let rows = load(&store).fundamentals;
    rows.into_iter()
        .map(|r| (r.symbol, r.gpa, r.period_end))
        .collect()
}

#[test]
fn a_document_is_read_before_the_bound_and_not_at_it() {
    // R-1097 (1), D-381, D-382: T 22:30:00.5Z and 22:30:00.999999999Z in, 22:30:01Z out.
    let want = vec!["in the second".to_string()];
    assert_eq!(doc_texts(INSIDE, CREATED), want);
    assert_eq!(doc_texts(LAST_NS, CREATED), want);
    assert_eq!(doc_texts(BOUND, CREATED), Vec::<String>::new());
    let rows = load(&headline_store(&[(1, "in the second", INSIDE)])).headlines;
    assert_eq!((rows[0].id, rows[0].symbol.as_str()), (1, "AAPL"));
}

#[test]
fn the_version_read_is_the_greatest_computed_before_the_bound() {
    // R-1097 (2): version 2 computed in the second wins; at the bound version 1 is read.
    let old = (1, "old", "2024-03-01T16:00:00Z");
    assert_eq!(
        texts(&load(&headline_store(&[old, (2, "new", INSIDE)]))),
        ["new"]
    );
    assert_eq!(
        texts(&load(&headline_store(&[old, (2, "new", BOUND)]))),
        ["old"]
    );
}

#[test]
fn sestm_is_read_before_the_bound_and_not_at_it() {
    // R-1097 (3)
    close(sestm_at(INSIDE), Some(0.5), TOL_LOAD);
    assert_eq!(sestm_at(BOUND), None);
}

#[test]
fn sim_cosine_is_read_before_the_bound_and_not_at_it() {
    // R-1097 (4): at the bound the filing row stays, with `None`.
    close(sim_cosine_at(LAST_NS), Some(0.5), TOL_LOAD);
    assert_eq!(sim_cosine_at(BOUND), None);
}

#[test]
fn gpa_gives_a_fundamental_row_before_the_bound_and_none_at_it() {
    // R-1097 (5)
    let rows = gpa_rows(INSIDE);
    assert_eq!(rows.len(), 1);
    assert_eq!(
        (rows[0].0.as_str(), rows[0].2.as_str()),
        ("AAPL", "2023-12-30")
    );
    close(Some(rows[0].1), Some(0.3), TOL_LOAD);
    assert!(gpa_rows(BOUND).is_empty());
}

#[test]
fn the_bound_follows_a_created_at_with_a_fraction() {
    // R-1097 (6): created_at 22:30:00.5Z, so the bound is 22:30:01.5Z.
    let created = "2024-03-01T22:30:00.5Z";
    assert_eq!(
        doc_texts("2024-03-01T22:30:01.4Z", created),
        ["in the second"]
    );
    assert!(doc_texts("2024-03-01T22:30:01.5Z", created).is_empty());
}

#[test]
fn rows_computed_after_the_bound_leave_the_rebuilt_text_unchanged() {
    // R-1097 (7): the same call gives the same text after later rows are stored.
    let store = headline_store(&[(1, "in the second", INSIDE)]);
    let first = build(&load(&store), 1_000_000);
    put_feature(
        &store,
        (
            "sestm_score",
            "2024-03-01",
            0.5,
            "2024-03-01T20:00:00Z",
            BOUND,
        ),
    );
    put_document(&store, (2, "newer", BOUND));
    assert_eq!(build(&load(&store), 1_000_000), first);
}

type Stored = (&'static str, f64, &'static str, &'static str);

/// Stores the rows in order and answers `Features { AAPL, gpa }` as (available_at, period, value).
fn answer_of(rows: &[Stored]) -> Vec<(String, String, f64)> {
    let store = Store::open_in_memory().expect("a store");
    rows.iter()
        .for_each(|r| put_feature(&store, ("gpa", r.0, r.1, r.2, r.3)));
    let cfg = parse(TOOL_CONFIG).expect("the tool config parses");
    let (allocatable, view) = (BTreeSet::new(), MemoryView::new());
    let env = ToolEnv {
        store: &store,
        cfg: &cfg,
        view: &view,
        allocatable: &allocatable,
        session: "2024-03-01".parse::<NaiveDate>().expect("a date"),
        cut_at: at("2024-03-01T21:00:00Z"),
        created_at: at(CREATED),
    };
    let call = ToolCall::Features {
        symbol: Symbol::new("AAPL").expect("a symbol"),
        name: FeatureName::new("gpa").expect("a name"),
    };
    let value: Value = serde_json::from_str(&execute(&call, &env)).expect("the answer is JSON");
    let text = |row: &Value, key: &str| row[key].as_str().expect("text").to_string();
    let number = |row: &Value| row["value"].as_f64().expect("a number");
    let rows = value.as_array().expect("an array");
    rows.iter()
        .map(|r| (text(r, "available_at"), text(r, "period"), number(r)))
        .collect()
}

/// Asserts the answer is exactly the rows (available_at, period, value), values within 1e-12.
fn assert_rows(rows: &[Stored], want: &[(&str, &str, f64)]) {
    let got = answer_of(rows);
    let keys: Vec<(&str, &str)> = got.iter().map(|r| (r.0.as_str(), r.1.as_str())).collect();
    assert_eq!(keys, want.iter().map(|w| (w.0, w.1)).collect::<Vec<_>>());
    got.iter()
        .zip(want)
        .for_each(|(g, w)| close(Some(g.2), Some(w.2), TOL_TOOL));
}

#[test]
fn the_tool_reads_a_row_before_the_bound_and_not_at_it() {
    // R-1098 (1), (2), (3)
    let one = [("2024-02-20T14:00:00Z", "2023", 3.25)];
    assert_rows(&[("2023", 3.25, "2024-02-20T14:00:00Z", INSIDE)], &one);
    assert_rows(&[("2023", 3.25, "2024-02-20T14:00:00Z", LAST_NS)], &one);
    assert_rows(&[("2023", 3.25, "2024-02-20T14:00:00Z", BOUND)], &[]);
}

#[test]
fn the_tool_takes_the_later_row_only_when_computed_before_the_bound() {
    // R-1098 (4), (5)
    let first: Stored = ("2023", 3.25, "2024-02-20T14:00:00Z", "2024-02-20T14:05:00Z");
    let second = |computed| ("2023", 3.75, "2024-02-28T10:00:00Z", computed);
    assert_rows(
        &[first, second(INSIDE)],
        &[("2024-02-28T10:00:00Z", "2023", 3.75)],
    );
    assert_rows(
        &[first, second(BOUND)],
        &[("2024-02-20T14:00:00Z", "2023", 3.25)],
    );
}
