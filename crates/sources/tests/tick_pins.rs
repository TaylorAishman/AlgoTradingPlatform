//! R-951 (D-249, D-250, D-251, D-253, S1-X13): the request key, a missing transport, a failed
//! `get`, a status other than 200 and a store failure, as `tick` builds them.

use std::sync::Mutex;

use chrono::{TimeZone, Utc};
use pt_config::config::parse;
use pt_config::sources::SourceCfg;
use pt_core::clock::FixedClock;
use pt_sources::error::SourcesError;
use pt_sources::tick::{tick, SourceReport, Transports};
use pt_sources::transport::{Fetched, Transport};
use pt_store::db::Store;
use rusqlite::Connection;

const BODY: &str = r#"{"synthetic":true,"observations":[{"id":"a1","realtime":"2024-03-01"},{"id":"a2","realtime":"2024-03-01"}]}"#;
const H: &str = "cd8431c47cb6959ca9a936d08bb39274ff63318b0b44632ca2e61b30816cad8e";
const CLOCK: &str = "2024-03-05T12:00:00.000000000Z";

struct Fake {
    result: Result<Fetched, SourcesError>,
    calls: Mutex<Vec<(String, String)>>,
}

impl Transport for Fake {
    fn get(&self, source: &SourceCfg, request: &str) -> Result<Fetched, SourcesError> {
        self.calls
            .lock()
            .unwrap()
            .push((source.name.clone(), request.to_string()));
        self.result.clone()
    }
}

fn reply(status: u16) -> Result<Fetched, SourcesError> {
    Ok(Fetched {
        status,
        body: BODY.as_bytes().to_vec(),
    })
}

fn clock() -> FixedClock {
    FixedClock(Utc.with_ymd_and_hms(2024, 3, 5, 12, 0, 0).unwrap())
}

struct Ran {
    out: Result<Vec<SourceReport>, SourcesError>,
    calls: Vec<(String, String)>,
    store: Store,
    dir: tempfile::TempDir,
}

/// One tick over `sources` (name, transport, request) on a file store.
fn run(
    sources: &[(&str, &str, &str)],
    result: Result<Fetched, SourcesError>,
    trigger: bool,
) -> Ran {
    let mut text = "[ingest]\nuser_agent = \"pt-test/1.0\"\n\n[[universe]]\nsymbol = \"SPY\"\nasset_class = \"equity\"\nshortable = true\n".to_string();
    for (name, transport, request) in sources {
        let host = if *transport == "http" {
            "host = \"https://data.example.invalid\"\n"
        } else {
            ""
        };
        text += &format!("\n[[sources]]\nname = \"{name}\"\ntransport = \"{transport}\"\n{host}request = \"{request}\"\nformat = \"json_rows\"\nrecord_kind = \"observation\"\nrows = \"/observations\"\nfields = {{ external_id = \"/id\", published_at = \"/realtime\" }}\n");
    }
    let cfg = parse(&text).expect("the fixture config parses");
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("pit.db")).unwrap();
    if trigger {
        store
            .execute_raw("CREATE TRIGGER records_refused BEFORE INSERT ON records BEGIN SELECT RAISE(ABORT, 'records refused'); END")
            .unwrap();
    }
    let fake = Fake {
        result,
        calls: Mutex::new(Vec::new()),
    };
    let t = Transports {
        http: Some(&fake),
        alpaca: None,
        file: None,
    };
    let out = tick(&store, &cfg, &t, &clock());
    let calls = fake.calls.into_inner().unwrap();
    Ran {
        out,
        calls,
        store,
        dir,
    }
}

fn counts(r: &SourceReport) -> [u32; 7] {
    [
        r.fetched,
        r.not_due,
        r.payloads_new,
        r.records_new,
        r.duplicates,
        r.rejected,
        r.errors,
    ]
}

type Fetch = (String, String, i64, Option<String>, Option<String>);

fn fetches(dir: &tempfile::TempDir) -> Vec<Fetch> {
    let conn = Connection::open(dir.path().join("pit.db")).unwrap();
    let mut stmt = conn
        .prepare("SELECT source, request_key, status, sha256, error FROM fetches ORDER BY rowid")
        .unwrap();
    let mapped = stmt
        .query_map([], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?))
        })
        .unwrap();
    mapped.map(|r| r.unwrap()).collect()
}

fn payloads(dir: &tempfile::TempDir) -> Vec<[String; 4]> {
    let conn = Connection::open(dir.path().join("pit.db")).unwrap();
    let mut stmt = conn
        .prepare("SELECT source, request_key, received_at, sha256 FROM payloads")
        .unwrap();
    let mapped = stmt
        .query_map([], |r| Ok([r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?]))
        .unwrap();
    mapped.map(|r| r.unwrap()).collect()
}

fn n(dir: &tempfile::TempDir, table: &str) -> i64 {
    let conn = Connection::open(dir.path().join("pit.db")).unwrap();
    conn.query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |r| r.get(0))
        .unwrap()
}

fn row(source: &str, key: &str, status: i64, sha: Option<&str>, error: Option<&str>) -> Fetch {
    (
        source.into(),
        key.into(),
        status,
        sha.map(String::from),
        error.map(String::from),
    )
}

#[test]
fn request_key_is_the_request_as_written_in_fetches_and_payloads() {
    // R-951 (1), D-249; edge rows "one body from two sources", "request with ? and =", clock to the nanosecond
    let src = [("a", "http", "/a?limit=2"), ("b", "http", "/b")];
    let ran = run(&src, reply(200), false);
    let (calls, store, dir) = (ran.calls, ran.store, ran.dir);
    let reports = ran.out.unwrap();
    assert_eq!(
        calls,
        [
            ("a".to_string(), "/a?limit=2".to_string()),
            ("b".to_string(), "/b".to_string())
        ]
    );
    assert_eq!(counts(&reports[0]), [1, 0, 1, 2, 0, 0, 0]);
    assert_eq!(counts(&reports[1]), [1, 0, 0, 2, 0, 0, 0]);
    assert_eq!(
        fetches(&dir),
        [
            row("a", "/a?limit=2", 200, Some(H), None),
            row("b", "/b", 200, Some(H), None)
        ]
    );
    let first = ["a", "/a?limit=2", CLOCK, H].map(String::from);
    assert_eq!(payloads(&dir), [first]);
    assert_eq!(
        store.last_fetch_ok("a", "/a?limit=2").unwrap(),
        Some(clock().0)
    );
    assert_eq!(store.last_fetch_ok("a", "/a").unwrap(), None);
}

#[test]
fn source_without_a_transport_counts_and_logs_an_error_and_the_next_source_runs() {
    // R-951 (2), D-253; edge row "a transport present and None"
    let src = [("news", "alpaca", "/v1beta1/o"), ("fred", "http", "/o")];
    let ran = run(&src, reply(200), false);
    let (calls, dir) = (ran.calls, ran.dir);
    let reports = ran.out.unwrap();
    assert_eq!(counts(&reports[0]), [0, 0, 0, 0, 0, 0, 1]);
    assert_eq!(counts(&reports[1]), [1, 0, 1, 2, 0, 0, 0]);
    assert_eq!(calls, [("fred".to_string(), "/o".to_string())]);
    let logged = fetches(&dir);
    assert_eq!(logged.len(), 2);
    let first = &logged[0];
    assert_eq!(
        (&first.0[..], &first.1[..], first.2, &first.3),
        ("news", "/v1beta1/o", 0, &None)
    );
    assert!(!first.4.as_deref().unwrap_or("").is_empty());
    assert_eq!((n(&dir, "payloads"), n(&dir, "records")), (1, 2));
}

#[test]
fn failed_get_counts_one_error_and_logs_its_display_text() {
    // R-951 (3), D-253; edge row "a failed get: Transport, Secret, Path"
    let cases = [
        (
            SourcesError::Transport("boom".into()),
            "transport error: boom",
        ),
        (
            SourcesError::Secret("fred".into()),
            "missing source secret: fred",
        ),
        (SourcesError::Path("x".into()), "invalid path: x"),
    ];
    for (err, text) in cases {
        let ran = run(&[("fred", "http", "/o")], Err(err), false);
        let dir = ran.dir;
        assert_eq!(counts(&ran.out.unwrap()[0]), [1, 0, 0, 0, 0, 0, 1]);
        assert_eq!(fetches(&dir), [row("fred", "/o", 0, None, Some(text))]);
        assert_eq!((n(&dir, "payloads"), n(&dir, "records")), (0, 0));
    }
}

#[test]
fn status_other_than_200_stores_no_body_and_logs_the_status() {
    // R-951 (4), D-250; edge row "status 500, 404, 204"
    for status in [500u16, 404, 204] {
        let ran = run(&[("fred", "http", "/o")], reply(status), false);
        let dir = ran.dir;
        assert_eq!(counts(&ran.out.unwrap()[0]), [1, 0, 0, 0, 0, 0, 1]);
        let text = format!("unexpected HTTP status {status}");
        let want = row("fred", "/o", i64::from(status), None, Some(&text));
        assert_eq!(fetches(&dir), [want]);
        assert_eq!((n(&dir, "payloads"), n(&dir, "records")), (0, 0));
    }
}

#[test]
fn failed_put_records_ends_the_tick_with_store_error_and_keeps_fetch_and_payload() {
    // R-951 (5), D-251; edge row "a failed put_records"
    let src = [("a", "http", "/a"), ("b", "http", "/b")];
    let ran = run(&src, reply(200), true);
    let (calls, dir) = (ran.calls, ran.dir);
    match ran.out {
        Err(SourcesError::Store(t)) => assert!(t.contains("records refused"), "{t}"),
        other => panic!("expected SourcesError::Store, got {other:?}"),
    }
    assert_eq!(calls, [("a".to_string(), "/a".to_string())]);
    assert_eq!(fetches(&dir), [row("a", "/a", 200, Some(H), None)]);
    assert_eq!(payloads(&dir), [["a", "/a", CLOCK, H].map(String::from)]);
    assert_eq!(n(&dir, "records"), 0);
}
