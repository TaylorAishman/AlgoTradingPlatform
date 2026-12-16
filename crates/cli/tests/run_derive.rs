//! R-761 (D-160, D-139): `trader run` snapshots the universe, derives and fits
//! after the slippage step when `ingest.enabled`.

mod common;

use common::live::{env, Env};
use common::sources::SourceServer;
use common::{stderr, stdout};
use pt_store::db::Store;
use pt_store::pit::{NewRecord, RecordKind, UniverseMember};
use std::collections::BTreeMap;
use std::process::{Command, Output};

const BODY: &str = r#"{"items":[{"id":"h1","at":"2024-02-29T15:00:00Z","title":"Acme beats estimates","sym":"SPY"}]}"#;

const SOURCE: &str = "\n[[sources]]\nname = \"wire\"\ntransport = \"http\"\nhost = \"https://data.example.invalid\"\nrequest = \"/items\"\nformat = \"json_rows\"\nrecord_kind = \"headline\"\nrows = \"/items\"\nfields = { external_id = \"/id\", published_at = \"/at\", entity = \"/sym\", text = \"/title\" }\n";

/// The live config with the headline source, `ingest.enabled` as given.
fn write_config(e: &Env, enabled: bool) {
    let live = std::fs::read_to_string(&e.cfg).unwrap();
    let base = live.split("\n[ingest]").next().unwrap();
    let text =
        format!("{base}\n[ingest]\nenabled = {enabled}\nuser_agent = \"pt-test/1.0\"\n{SOURCE}");
    std::fs::write(&e.cfg, text).unwrap();
}

fn trader(e: &Env, url: &str, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_trader"))
        .arg("--config")
        .arg(&e.cfg)
        .args(args)
        .current_dir(e.dir.path())
        .env("HOME", e.home.path())
        .env("PT_OWNER_FILE", &e.owner)
        .env("APCA_API_KEY_ID", "fake-key-id")
        .env("APCA_API_SECRET_KEY", "fake-secret")
        .env("PT_ALPACA_TRADING_URL", e.mock.url())
        .env("PT_ALPACA_DATA_URL", e.mock.url())
        .env("PT_SOURCE_URL_WIRE", url)
        .env_remove("PT_CONFIG")
        .env_remove("PT_SECRETS_FILE")
        .output()
        .unwrap()
}

fn store(e: &Env) -> Store {
    Store::open(&e.dir.path().join("test.sqlite")).unwrap()
}

/// The number of rows of `table`.
fn rows(e: &Env, table: &str) -> usize {
    let store = store(e);
    store
        .execute_raw("CREATE TEMP TABLE IF NOT EXISTS row_probe (x INTEGER)")
        .unwrap();
    store.execute_raw("DELETE FROM temp.row_probe").unwrap();
    store
        .execute_raw(&format!("INSERT INTO temp.row_probe SELECT 1 FROM {table}"))
        .unwrap()
}

/// The line of a run without its run id: the third word on.
fn after_run_id(out: &Output) -> String {
    let text = stdout(out);
    let line = text.trim_end();
    assert_eq!(line.lines().count(), 1, "stdout: {text}");
    let (head, tail) = line.split_once(' ').expect("`run <id> ...`");
    assert_eq!(head, "run");
    tail.split_once(' ')
        .expect("an id then a status")
        .1
        .to_string()
}

/// Sets the stage of the owner file, keeping its other keys.
fn set_stage(e: &Env, stage: &str) {
    let text = std::fs::read_to_string(&e.owner).unwrap();
    let rest = text.split_once('\n').unwrap().1;
    std::fs::write(&e.owner, format!("stage = \"{stage}\"\n{rest}")).unwrap();
}

fn member(symbol: &str) -> UniverseMember {
    UniverseMember {
        symbol: symbol.to_string(),
        kind: "etf".to_string(),
        tradable: true,
    }
}

/// A due run with ingest on and one with it off, at `stage`; asserts R-761.
fn check_due_run(stage: &str) {
    // R-761: snapshot of the last completed session, a document, same line and exit code
    let server = SourceServer::start(200, BODY);
    let on = env();
    set_stage(&on, stage);
    write_config(&on, true);
    let with = trader(&on, &server.url, &["run"]);
    let off = env();
    set_stage(&off, stage);
    write_config(&off, false);
    let without = trader(&off, &server.url, &["run"]);

    assert_eq!(with.status.code(), Some(0), "stderr: {}", stderr(&with));
    assert_eq!(
        without.status.code(),
        Some(0),
        "stderr: {}",
        stderr(&without)
    );
    assert_eq!(after_run_id(&with), after_run_id(&without));
    assert!(after_run_id(&with).starts_with("ok: "), "{}", stdout(&with));

    let calendar = store(&on).calendar().unwrap();
    let all = calendar.sessions_between(common::live::d(1, 1), common::live::d(12, 31));
    let last = *all.last().unwrap();
    assert_eq!(last, common::live::d(3, 1));
    assert_eq!(
        store(&on).universe_on(last).unwrap(),
        vec![member("SPY"), member("TLT")]
    );
    assert_eq!(rows(&on, "universe_snapshots"), 2);
    assert_eq!(rows(&on, "records"), 1);
    assert_eq!(rows(&on, "documents"), 1);
}

#[test]
fn due_run_at_stage_ingest_snapshots_derives_and_prints_the_same_line() {
    // R-761: the acceptance check names stage `ingest`
    check_due_run("ingest");
}

#[test]
fn due_run_at_stage_paper_snapshots_derives_and_prints_the_same_line() {
    // R-761: a later stage behaves the same
    check_due_run("paper");
}

#[test]
fn due_run_without_ingest_stores_no_snapshot_and_no_document() {
    // R-761: negative case, the switch is off
    let server = SourceServer::start(200, BODY);
    let e = env();
    write_config(&e, false);
    let out = trader(&e, &server.url, &["run"]);
    assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr(&out));
    assert_eq!(rows(&e, "universe_snapshots"), 0);
    assert_eq!(rows(&e, "documents"), 0);
    assert_eq!(server.requests(), 0);
}

#[test]
fn not_due_run_with_ingest_ticks_but_neither_snapshots_nor_derives() {
    // R-761: the steps come after the slippage step, which a not-due run never reaches
    let server = SourceServer::start(200, BODY);
    let e = env();
    write_config(&e, false);
    let first = trader(&e, &server.url, &["run"]);
    assert_eq!(first.status.code(), Some(0), "stderr: {}", stderr(&first));
    write_config(&e, true);
    let out = trader(&e, &server.url, &["run", "--if-due"]);
    assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr(&out));
    assert_eq!(stdout(&out), "");
    assert_eq!(server.requests(), 1);
    assert_eq!(rows(&e, "records"), 1);
    assert_eq!(rows(&e, "universe_snapshots"), 0);
    assert_eq!(rows(&e, "documents"), 0);
}

/// The SESTM settings of R-797 with ten articles, and SPY and TLT as `[[stocks]]`.
const FIT_TOOLS: &str = "\n[tools]\nsestm_lambda = 5\nsestm_words_per_side = 1\nsestm_kappa_quantile = 0\nsestm_min_articles = 10\n\n[[stocks]]\nsymbol = \"SPY\"\ncik = \"1\"\nsic = 6726\n\n[[stocks]]\nsymbol = \"TLT\"\ncik = \"2\"\nsic = 6726\n";

/// A headline tagged with `symbol` at 15:00Z on `day`.
fn tagged_headline(symbol: &str, text: &str, day: chrono::NaiveDate) -> NewRecord {
    NewRecord {
        source: "wire".to_string(),
        kind: RecordKind::Headline,
        external_id: format!("{symbol}-{day}"),
        entity: symbol.to_string(),
        published_at: None,
        received_at: format!("{day}T15:00:00Z").parse().unwrap(),
        payload_sha256: "p".repeat(64),
        fields: BTreeMap::from([
            ("text".to_string(), text.to_string()),
            ("symbols".to_string(), symbol.to_string()),
        ]),
    }
}

#[test]
fn due_run_with_ingest_fits_the_sestm_model_through_the_last_session() {
    // R-761: the fit step. Five `good` SPY headlines (SPY closes rise) and five `bad` TLT
    // headlines (TLT closes fall) on January sessions, all before the training cut.
    let server = SourceServer::start(200, BODY);
    let e = env();
    write_config(&e, true);
    let mut text = std::fs::read_to_string(&e.cfg).unwrap();
    text.push_str(FIT_TOOLS);
    std::fs::write(&e.cfg, text).unwrap();
    let days = common::live::sessions();
    let good = days[5..10]
        .iter()
        .map(|day| tagged_headline("SPY", "good good neutral", *day));
    let bad = days[10..15]
        .iter()
        .map(|day| tagged_headline("TLT", "bad bad neutral", *day));
    let articles: Vec<NewRecord> = good.chain(bad).collect();
    store(&e).put_records(&articles).unwrap();

    let out = trader(&e, &server.url, &["run"]);
    assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr(&out));
    assert!(after_run_id(&out).starts_with("ok: "), "{}", stdout(&out));
    let model = store(&e)
        .text_model_before("sestm", common::live::d(12, 31), None)
        .unwrap()
        .expect("a sestm model is stored");
    assert_eq!(model.fitted_through, common::live::d(3, 1));
    assert_eq!(model.n_articles, 10);
    let body: serde_json::Value = serde_json::from_str(&model.body_json).unwrap();
    assert_eq!(body["words"], serde_json::json!(["bad", "good"]));
}
