//! R-864 (D-122, S2-R07; card research-llm-agents-eval): the thinnest path, from `ingest tick`
//! on a loopback source to the proposals recorded by `agent propose` on the loopback model.

mod common;

use chrono::{NaiveDate, TimeZone, Utc};
use common::sources::SourceServer;
use common::{stderr, stdout};
use pt_mock_model::server::MockModel;
use pt_store::db::Store;
use pt_store::pit::{NewRecord, RecordKind, RecordQuery};
use std::process::{Command, Output};

const BODY: &str = r#"{"synthetic":true,"observations":[{"id":"a1","realtime":"2024-03-01","date":"2024-02-01","value":"3.1"},{"id":"a2","realtime":"2024-03-01","date":"2024-03-01","value":7}]}"#;

const FINAL: &str = r#"{"choices":[{"message":{"role":"assistant","content":"{\"allocation\":{\"tsmom-v1\":\"1\"},\"cash\":\"0\"}"}}],"usage":{"prompt_tokens":1,"completion_tokens":1}}"#;

fn trader(dir: &tempfile::TempDir, home: &tempfile::TempDir, url: &str, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_trader"))
        .arg("--config")
        .arg(dir.path().join("cfg.toml"))
        .args(args)
        .current_dir(dir.path())
        .env("HOME", home.path())
        .env("PT_OWNER_FILE", home.path().join("owner.toml"))
        .env("PT_SOURCE_URL_FRED", url)
        .env_remove("APCA_API_KEY_ID")
        .env_remove("APCA_API_SECRET_KEY")
        .env_remove("PT_ALPACA_TRADING_URL")
        .env_remove("PT_ALPACA_DATA_URL")
        .env_remove("PT_CONFIG")
        .env_remove("PT_SECRETS_FILE")
        .output()
        .unwrap()
}

#[test]
fn ingest_then_propose_records_one_valid_proposal_per_seed_and_no_order() {
    // R-864: dry_run, allowlist [tsmom-v1], calendar holding 2024-03-01, one http source.
    let server = SourceServer::start(200, BODY);
    let mock = MockModel::start();
    mock.script(&[FINAL, FINAL]);
    let dir = tempfile::tempdir().unwrap();
    let home = tempfile::tempdir().unwrap();
    let db = dir.path().join("t.sqlite");
    let weights = "a".repeat(64);
    let cfg = format!(
        "[ingest]\nuser_agent = \"pt-test/1.0\"\n\n[[universe]]\nsymbol = \"SPY\"\nasset_class = \"equity\"\nshortable = true\n\n[agent]\nenabled = true\ntools = [\"tsmom-v1\"]\n\n[model]\nendpoint = \"{}\"\nname = \"m\"\nweights_sha256 = \"{weights}\"\ntraining_cutoff = \"2024-01-31\"\ntemperature = 0.7\nseeds = [1, 2]\nmax_tokens = 512\n\n[[sources]]\nname = \"fred\"\ntransport = \"http\"\nhost = \"https://data.example.invalid\"\nrequest = \"/observations\"\nformat = \"json_rows\"\nrecord_kind = \"observation\"\nrows = \"/observations\"\nfields = {{ external_id = \"/id\", published_at = \"/realtime\", date = \"/date\", value = \"/value\" }}\n\n[run]\ndb_path = \"{}\"\noutput_dir = \"{}\"\n",
        mock.url(),
        db.display(),
        dir.path().join("reports").display()
    );
    std::fs::write(dir.path().join("cfg.toml"), cfg).unwrap();
    std::fs::write(
        home.path().join("owner.toml"),
        "stage = \"dry_run\"\nstrategy_allowlist = [\"tsmom-v1\"]\n",
    )
    .unwrap();
    let day: NaiveDate = "2024-03-01".parse().unwrap();
    Store::open(&db).unwrap().put_sessions(&[day]).unwrap();

    let out = trader(&dir, &home, &server.url, &["ingest", "tick"]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    let store = Store::open(&db).unwrap();
    let all = RecordQuery {
        kind: RecordKind::Observation,
        entity: None,
        cut: Utc.with_ymd_and_hms(2100, 1, 1, 0, 0, 0).unwrap(),
        available_from: None,
        limit: 10,
    };
    let ids = |store: &Store| -> Vec<String> {
        let rows = store.records_before(&all).unwrap();
        rows.into_iter().map(|r| r.external_id).collect()
    };
    assert_eq!(ids(&store), ["a1", "a2"]);

    let received = Utc.with_ymd_and_hms(2024, 3, 1, 15, 0, 0).unwrap();
    let fields = [("date", "2024-03-01"), ("value", "1")];
    store
        .put_records(&[NewRecord {
            source: "seed".to_string(),
            kind: RecordKind::Observation,
            external_id: "seed1".to_string(),
            entity: "seed1".to_string(),
            published_at: None,
            received_at: received,
            payload_sha256: "b".repeat(64),
            fields: fields.map(|(k, v)| (k.to_string(), v.to_string())).into(),
        }])
        .unwrap();
    drop(store);

    let out = trader(
        &dir,
        &home,
        &server.url,
        &["agent", "propose", "--session", "2024-03-01"],
    );
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    let store = Store::open(&db).unwrap();
    let bundles = store.bundles(None).unwrap();
    assert_eq!(bundles.len(), 1);
    let id = &bundles[0].agent_id;
    let body: serde_json::Value = serde_json::from_slice(&bundles[0].body).unwrap();
    let want = serde_json::json!([{
        "available_at": "2024-03-01T15:00:00Z", "date": "2024-03-01",
        "series": "seed1", "value": "1"
    }]);
    assert_eq!(body["macro"], want);
    let lines = |seed: i64| format!("proposal {id} 2024-03-01 seed={seed} valid\n");
    assert_eq!(stdout(&out), format!("{}{}", lines(1), lines(2)));
    let calls = store.model_calls(id).unwrap();
    let seeds: Vec<(i64, u32, &str)> = calls
        .iter()
        .map(|c| (c.seed, c.turn, c.status.as_str()))
        .collect();
    assert_eq!(seeds, [(1, 0, "ok"), (2, 0, "ok")]);
    let proposals = store.proposals(id).unwrap();
    let got: Vec<(i64, &str, Option<&str>, &str)> = proposals
        .iter()
        .map(|p| {
            (
                p.seed,
                p.status.as_str(),
                p.allocation_json.as_deref(),
                p.allocatable_json.as_str(),
            )
        })
        .collect();
    let alloc = Some(r#"{"allocation":{"tsmom-v1":"1"},"cash":"0"}"#);
    assert_eq!(
        got,
        [
            (1, "valid", alloc, r#"["tsmom-v1"]"#),
            (2, "valid", alloc, r#"["tsmom-v1"]"#)
        ]
    );
    assert_eq!(mock.requests().len(), 2);
    assert_eq!(server.requests(), 1);
    assert_eq!(
        store
            .execute_raw("UPDATE orders SET state = state")
            .unwrap(),
        0
    );
}
