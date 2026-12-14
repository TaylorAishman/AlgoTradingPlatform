//! R-827: `load_inputs` fills `headlines` from the non-duplicate documents of the session, strictly
//! before the cut (D-133, D-237, D-262, D-269, S65-X02, S167-X04; Arch 6.8 "Document readers,
//! exact" row Bundle `headlines`; 6.9 "`BundleInputs`, filled" row `headlines`).

use std::collections::{BTreeMap, BTreeSet};

use chrono::{DateTime, NaiveDate, Utc};
use pt_agent::bundle::{build, BundleInputs, HeadlineRow};
use pt_agent::store_view::load_inputs;
use pt_config::config::parse;
use pt_store::db::Store;
use pt_store::pit::{
    DocumentScope, FetchLog, NewDocument, NewFeature, NewRecord, RecordKind, RecordQuery,
};

const CONFIG: &str =
    "[[universe]]\nsymbol = \"SPY\"\nasset_class = \"equity\"\nshortable = true\n\n\
[agent]\ntools = [\"tsmom-v1\"]\nmax_text_chars = 50\n";
/// A feature value is stored as a SQLite REAL and read back unchanged.
const TOL: f64 = 1e-12;

fn at(text: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(text)
        .expect("an instant")
        .with_timezone(&Utc)
}

/// A headline record of source `wire` received at `received`, published at `published`.
fn headline(who: (&str, &str), received: &str, published: Option<&str>) -> NewRecord {
    NewRecord {
        source: "wire".into(),
        kind: RecordKind::Headline,
        external_id: who.1.into(),
        entity: who.0.into(),
        published_at: published.map(at),
        received_at: at(received),
        payload_sha256: "p".into(),
        fields: BTreeMap::new(),
    }
}

fn doc<'a>(record_id: i64, text: &'a str, times: (&str, &str)) -> NewDocument<'a> {
    NewDocument {
        record_id,
        sanitizer_version: 1,
        text,
        text_sha256: "t",
        truncated: false,
        duplicate_of: None,
        stale: None,
        available_at: at(times.0),
        computed_at: at(times.1),
    }
}

/// The record IDs by external ID.
fn record_ids(store: &Store) -> BTreeMap<String, i64> {
    let q = RecordQuery {
        kind: RecordKind::Headline,
        entity: None,
        cut: at("2030-01-01T00:00:00Z"),
        available_from: None,
        limit: u32::MAX,
    };
    let rows = store.records_before(&q).expect("records read");
    rows.into_iter().map(|r| (r.external_id, r.id)).collect()
}

/// The ID of the stored document of each (external ID, sanitiser version).
fn doc_ids(store: &Store) -> BTreeMap<(String, u32), i64> {
    let q = DocumentScope {
        kind: RecordKind::Headline,
        entity: None,
        available_from: None,
        cut: at("2030-01-01T00:00:00Z"),
        known_by: None,
    };
    let rows = store.documents_of(&q).expect("documents read");
    let key = |r: pt_store::pit::ScopedDocument| {
        ((r.external_id, r.document.sanitizer_version), r.document.id)
    };
    rows.into_iter().map(key).collect()
}

fn load(store: &Store) -> BundleInputs {
    load_inputs(
        store,
        &parse(CONFIG).expect("the config parses"),
        "agent-0123456789abcdef",
        &BTreeSet::new(),
        NaiveDate::from_ymd_opt(2024, 3, 1).expect("a date"),
        at("2024-03-01T22:30:00Z"),
    )
    .expect("load_inputs succeeds")
}

fn sorted_headlines(store: &Store) -> Vec<HeadlineRow> {
    let mut rows = load(store).headlines;
    rows.sort_by_key(|r| r.id);
    rows
}

#[test]
fn headlines_of_the_session_known_at_created_at_become_rows() {
    // R-827: the window is [02-29T21:00:00Z, 03-01T21:00:00Z); 20:59:59Z is in, 21:00:00Z and
    // 02-29T20:00:00Z are out, a duplicate and a document computed 23:00:00Z are out; the text is
    // cut to 50 characters; the symbol is cleaned (D-269); `sestm` is the feature of period
    // 2024-03-01 computed by `created_at`, else null.
    let store = Store::open_in_memory().expect("a store");
    let date = |m, d| NaiveDate::from_ymd_opt(2024, m, d).expect("a date");
    store
        .put_sessions(&[date(2, 29), date(3, 1)])
        .expect("sessions stored");
    let r = |who, id, at| headline((who, id), at, None);
    let records = [
        r("AAPL", "in", "2024-03-01T20:59:59Z"),
        r("AAPL", "edge", "2024-03-01T21:00:00Z"),
        r("AAPL", "old", "2024-02-29T20:00:00Z"),
        r("AAPL", "dup", "2024-03-01T15:00:00Z"),
        r("AAPL", "late", "2024-03-01T15:00:00Z"),
        r("MSFT", "start", "2024-02-29T21:00:00Z"),
        r("MS\u{7}FT", "ctl", "2024-03-01T10:00:00Z"),
    ];
    store.put_records(&records).expect("records stored");
    let rid = record_ids(&store);
    let long = "x".repeat(60);
    let day = ("2024-03-01T15:00:00Z", "2024-03-01T16:00:00Z");
    let stored = [
        NewDocument {
            stale: Some(true),
            ..doc(rid["in"], &long, ("2024-03-01T20:59:59Z", day.1))
        },
        doc(rid["edge"], "edge", ("2024-03-01T21:00:00Z", day.1)),
        doc(rid["old"], "old", ("2024-02-29T20:00:00Z", day.1)),
        NewDocument {
            duplicate_of: Some(rid["in"]),
            ..doc(rid["dup"], "dup", day)
        },
        doc(rid["late"], "late", (day.0, "2024-03-01T23:00:00Z")),
        NewDocument {
            stale: Some(false),
            ..doc(rid["start"], "start", ("2024-02-29T21:00:00Z", day.1))
        },
        doc(rid["ctl"], "ctl", ("2024-03-01T10:00:00Z", day.1)),
    ];
    assert!(stored
        .iter()
        .all(|d| store.put_document(d).expect("stored")));
    let feature = |entity, value, computed| NewFeature {
        entity,
        name: "sestm_score",
        version: 1,
        period: "2024-03-01",
        value,
        available_at: at("2024-03-01T20:30:00Z"),
        computed_at: at(computed),
        inputs_sha256: computed,
    };
    store
        .put_features(&[
            feature("AAPL", 0.25, "2024-03-01T21:30:00Z"),
            feature("MSFT", 0.75, "2024-03-01T23:00:00Z"),
        ])
        .expect("features stored");
    let did = doc_ids(&store);
    let row = |key: &str, symbol: &str, text: &str, avail, stale, sestm| HeadlineRow {
        id: did[&(key.to_string(), 1)],
        symbol: symbol.into(),
        available_at: at(avail),
        text: text.into(),
        stale,
        sestm,
        backfilled: false,
    };
    let got = sorted_headlines(&store);
    let want = [
        row(
            "in",
            "AAPL",
            &long[..50],
            "2024-03-01T20:59:59Z",
            Some(true),
            Some(0.25),
        ),
        row(
            "start",
            "MSFT",
            "start",
            "2024-02-29T21:00:00Z",
            Some(false),
            None,
        ),
        row("ctl", "MSFT", "ctl", "2024-03-01T10:00:00Z", None, None),
    ];
    let mut want = want.to_vec();
    want.sort_by_key(|r| r.id);
    assert_eq!(got.len(), want.len());
    for (g, w) in got.iter().zip(&want) {
        assert_eq!((g.id, &g.symbol, &g.text), (w.id, &w.symbol, &w.text));
        assert_eq!((g.available_at, g.stale), (w.available_at, w.stale));
        assert_eq!(g.backfilled, w.backfilled);
        assert_eq!(g.sestm.is_some(), w.sestm.is_some());
        assert!(g
            .sestm
            .zip(w.sestm)
            .is_none_or(|(a, b)| (a - b).abs() < TOL));
    }
}

#[test]
fn the_latest_known_version_of_a_document_is_read() {
    // R-827 (D-237): per record the greatest sanitiser version known at `created_at`; when that
    // version is a duplicate the record gives no row.
    let store = Store::open_in_memory().expect("a store");
    let received = "2024-03-01T15:00:00Z";
    let records = ["two", "dupe", "hidden"].map(|id| headline(("AAPL", id), received, None));
    store.put_records(&records).expect("records stored");
    let rid = record_ids(&store);
    let times = (received, "2024-03-01T16:00:00Z");
    let v2 = |id: i64, text, times| NewDocument {
        sanitizer_version: 2,
        ..doc(id, text, times)
    };
    let stored = [
        doc(rid["two"], "one", times),
        v2(rid["two"], "two", times),
        doc(rid["dupe"], "kept", times),
        NewDocument {
            duplicate_of: Some(rid["two"]),
            ..v2(rid["dupe"], "dupe", times)
        },
        doc(rid["hidden"], "seen", times),
        v2(rid["hidden"], "unseen", (received, "2024-03-01T23:00:00Z")),
    ];
    assert!(stored
        .iter()
        .all(|d| store.put_document(d).expect("stored")));
    let did = doc_ids(&store);
    let got: Vec<_> = sorted_headlines(&store)
        .into_iter()
        .map(|r| (r.id, r.text))
        .collect();
    let want = [
        (did[&("two".to_string(), 2)], "two".to_string()),
        (did[&("hidden".to_string(), 1)], "seen".to_string()),
    ];
    let mut want = want.to_vec();
    want.sort();
    assert_eq!(got, want);
}

#[test]
fn the_backfilled_flag_is_that_of_the_record_of_the_document() {
    // R-827 (D-262): two headlines of one entity and one instant, one published before the first
    // status-200 fetch of its source; only its row is flagged and `build` counts it once.
    let store = Store::open_in_memory().expect("a store");
    let fetch = FetchLog {
        source: "wire",
        request_key: "k",
        started_at: at("2024-02-20T00:00:00Z"),
        status: 200,
        sha256: None,
        error: None,
    };
    store.log_fetch(&fetch).expect("fetch logged");
    let received = "2024-03-01T15:00:00Z";
    let records = [
        headline(("AAPL", "fresh"), received, None),
        headline(("AAPL", "old"), received, Some("2024-01-05T00:00:00Z")),
    ];
    store.put_records(&records).expect("records stored");
    let rid = record_ids(&store);
    let times = (received, "2024-03-01T16:00:00Z");
    for key in ["fresh", "old"] {
        assert!(store
            .put_document(&doc(rid[key], key, times))
            .expect("stored"));
    }
    let inputs = load(&store);
    let mut flags: Vec<_> = inputs
        .headlines
        .iter()
        .map(|r| (r.text.as_str(), r.backfilled))
        .collect();
    flags.sort();
    assert_eq!(flags, [("fresh", false), ("old", true)]);
    assert!(build(&inputs, 1_000_000).contains("\"backfilled\":1,"));
}
