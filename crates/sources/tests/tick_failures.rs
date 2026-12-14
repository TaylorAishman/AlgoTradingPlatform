//! R-784: a failure of one source stops no other source; every failure is logged in `fetches`
//! and its body is not stored. Digest card: crates/store/src/pit.rs#log_fetch.

use chrono::{DateTime, TimeZone, Utc};
use pt_config::config::{parse, Config};
use pt_config::sources::SourceCfg;
use pt_core::clock::FixedClock;
use pt_sources::error::SourcesError;
use pt_sources::tick::{tick, SourceReport, Transports};
use pt_sources::transport::{Fetched, Transport};
use pt_store::db::Store;
use rusqlite::Connection;

const GOOD_BODY: &str = r#"{"observations":[{"id":"b1","realtime":"2024-03-01"}]}"#;

/// Answers by source name: `a` 500, `b` 200 with a valid body, `c` a transport error, `d` 302.
struct PerSource;

impl Transport for PerSource {
    fn get(&self, source: &SourceCfg, _request: &str) -> Result<Fetched, SourcesError> {
        let answer = |status: u16, body: &str| Fetched {
            status,
            body: body.as_bytes().to_vec(),
        };
        match source.name.as_str() {
            "a" => Ok(answer(500, "server body a")),
            "b" => Ok(answer(200, GOOD_BODY)),
            "d" => Ok(answer(302, "redirect body d")),
            _ => Err(SourcesError::Transport("connection refused".to_string())),
        }
    }
}

fn section(name: &str) -> String {
    format!("\n[[sources]]\nname = \"{name}\"\ntransport = \"http\"\nhost = \"https://data.example.invalid\"\nrequest = \"/observations\"\nmin_interval_minutes = 60\nformat = \"json_rows\"\nrecord_kind = \"observation\"\nrows = \"/observations\"\nfields = {{ external_id = \"/id\", published_at = \"/realtime\" }}\n")
}

fn config() -> Config {
    let head = "[ingest]\nuser_agent = \"pt-test/1.0\"\n\n[[universe]]\nsymbol = \"SPY\"\nasset_class = \"equity\"\nshortable = true\n";
    let text = ["a", "b", "c", "d"]
        .iter()
        .fold(head.to_string(), |acc, name| acc + &section(name));
    parse(&text).expect("the fixture config parses")
}

fn now() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2024, 3, 5, 10, 0, 0).unwrap()
}

fn run() -> (tempfile::TempDir, Result<Vec<SourceReport>, SourcesError>) {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("pit.db")).unwrap();
    let transport = PerSource;
    let transports = Transports {
        http: Some(&transport),
        alpaca: None,
        file: None,
    };
    let result = tick(&store, &config(), &transports, &FixedClock(now()));
    (dir, result)
}

/// The `fetches` row of `source` as (status, sha256, error).
fn fetch_row(dir: &tempfile::TempDir, source: &str) -> (i64, Option<String>, Option<String>) {
    Connection::open(dir.path().join("pit.db"))
        .unwrap()
        .query_row(
            "SELECT status, sha256, error FROM fetches WHERE source = ?1",
            [source],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .unwrap()
}

#[test]
fn reports_stay_in_config_order_and_the_tick_is_ok_despite_failing_sources() {
    // R-784 acceptance: reports in config order; `tick` returns `Ok`; `b` has records_new above 0
    let (_dir, result) = run();
    let reports = result.expect("a failing source does not fail the tick");
    let names: Vec<&str> = reports.iter().map(|r| r.name.as_str()).collect();
    assert_eq!(names, ["a", "b", "c", "d"]);
    assert_eq!(reports[1].records_new, 1);
    assert_eq!(reports[1].errors, 0);
}

#[test]
fn each_failing_source_counts_one_fetch_and_one_error_and_no_record() {
    // R-784 acceptance (Revision 4, 10): `a`, `c`, `d` have `fetched 1`, `errors 1`, `records_new 0`
    let (_dir, result) = run();
    let reports = result.unwrap();
    for index in [0, 2, 3] {
        let report = &reports[index];
        let counts = [
            report.fetched,
            report.errors,
            report.records_new,
            report.payloads_new,
        ];
        assert_eq!(counts, [1, 1, 0, 0], "source {}", report.name);
    }
}

#[test]
fn a_failing_reply_logs_its_status_text_and_no_hash() {
    // R-784 acceptance (Q-R16, D-250): 500 and 302 rows hold NULL sha256 and the status text
    let (dir, _result) = run();
    let a = fetch_row(&dir, "a");
    assert_eq!(
        a,
        (500, None, Some("unexpected HTTP status 500".to_string()))
    );
    let d = fetch_row(&dir, "d");
    assert_eq!(
        d,
        (302, None, Some("unexpected HTTP status 302".to_string()))
    );
}

#[test]
fn a_transport_error_logs_status_zero_and_the_display_text_of_the_error() {
    // R-784 acceptance (D-253): status 0, NULL sha256, error = the Display text of the error
    let (dir, _result) = run();
    let expected = SourcesError::Transport("connection refused".to_string()).to_string();
    assert_eq!(fetch_row(&dir, "c"), (0, None, Some(expected)));
}

#[test]
fn only_the_body_of_the_good_source_is_stored() {
    // R-784 acceptance: `payloads` holds the body of `b` and no other row
    let (dir, _result) = run();
    let conn = Connection::open(dir.path().join("pit.db")).unwrap();
    let (rows, source, body): (i64, String, Vec<u8>) = conn
        .query_row(
            "SELECT COUNT(*), MIN(source), MIN(body) FROM payloads",
            [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .unwrap();
    assert_eq!(
        (rows, source.as_str(), body),
        (1, "b", GOOD_BODY.as_bytes().to_vec())
    );
}
