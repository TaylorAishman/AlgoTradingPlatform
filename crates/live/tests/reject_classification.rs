//! R-570: `pt-live` classifies a broker reject only through `AlpacaError::is_order_reject`.

mod common;

use common::{d, sym, LiveFixture};
use pt_core::order_state::OrderState;
use pt_core::types::Side;
use pt_gate::gate::AuthContext;
use pt_gate::owner::Stage;
use pt_live::error::LiveError;
use pt_live::killswitch::{cancel_open, flatten};
use pt_live::reconcile::reconcile;
use pt_live::submit::submit_planned;
use pt_store::trading::{Book, LedgerEntry, OrderRow};
use rust_decimal::Decimal;

const TLT_ID: &str = "pt-tsmom-v1-20240301-TLT-1";
const FLATTEN_ID: &str = "pt-flatten-20240301-SPY";

/// The source of one `pt-live` file with `//` comments removed.
fn code_of(file: &str) -> String {
    let path = format!("{}/src/{file}", env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(&path).expect("read source");
    text.lines()
        .map(|l| l.split("//").next().unwrap_or(""))
        .collect::<Vec<_>>()
        .join("\n")
}

fn live_sources() -> Vec<(String, String)> {
    let dir = format!("{}/src", env!("CARGO_MANIFEST_DIR"));
    let mut out = Vec::new();
    for entry in std::fs::read_dir(&dir).expect("src dir") {
        let name = entry
            .expect("entry")
            .file_name()
            .to_string_lossy()
            .into_owned();
        if name.ends_with(".rs") {
            let code = code_of(&name);
            out.push((name, code));
        }
    }
    out
}

// R-570: scan, no 403 and no 422 in code under crates/live/src.
#[test]
fn no_403_or_422_appears_in_live_source_code() {
    let hits: Vec<String> = live_sources()
        .into_iter()
        .filter(|(_, code)| code.contains("403") || code.contains("422"))
        .map(|(name, _)| name)
        .collect();
    assert!(hits.is_empty(), "403 or 422 in code of: {hits:?}");
}

// R-570: scan, is_order_reject used by submit.rs and killswitch.rs.
#[test]
fn submit_and_killswitch_classify_rejects_through_is_order_reject() {
    for file in ["submit.rs", "killswitch.rs"] {
        assert!(
            code_of(file).contains("is_order_reject"),
            "{file} does not call is_order_reject"
        );
    }
}

fn intent_row() -> OrderRow {
    OrderRow {
        client_order_id: TLT_ID.to_string(),
        decision_id: None,
        symbol: sym("TLT"),
        side: Side::Sell,
        qty: 10,
        leg: 1,
        state: OrderState::Intent,
        broker_order_id: None,
        filled_qty: 0,
        reference_price: Decimal::from(100),
        trade_date: d(2024, 3, 1),
    }
}

fn auth() -> AuthContext {
    AuthContext {
        strategy_id: "tsmom-v1".to_string(),
        today: d(2024, 3, 1),
        halted: false,
        risk_reducing: false,
        is_first_order: false,
        first_order_already_sent: false,
    }
}

fn flatten_fixture() -> LiveFixture {
    let fx = LiveFixture::new(Stage::Paper);
    assert!(reconcile(&fx.ctx()).expect("opening").clean);
    fx.store
        .append_ledger(&LedgerEntry {
            book: Book::Paper,
            date: d(2024, 3, 1),
            kind: "fill".to_string(),
            symbol: Some(sym("SPY")),
            qty: 10,
            price: None,
            cash_delta: Decimal::ZERO,
            ref_id: None,
        })
        .expect("ledger SPY");
    fx.mock.seed_position("SPY", 10);
    assert!(reconcile(&fx.ctx()).expect("reconcile").clean);
    fx
}

fn order_rejected_alerts(fx: &LiveFixture) -> usize {
    fx.store
        .alerts()
        .expect("alerts")
        .iter()
        .filter(|(_, code, _, _)| code == "order_rejected")
        .count()
}

/// Not order rejects (R-570 edge row I). The fixture's client never sleeps, and
/// the mock answers more order POSTs with the status than the 429 retries use.
const NOT_REJECTS: [u16; 3] = [401, 429, 500];
const MORE_THAN_RETRIES: u32 = 10;

// R-570 edge: 401, 429 and 500 on submit are not a reject.
#[test]
fn submit_treats_401_429_and_500_as_failures_not_rejects() {
    for status in NOT_REJECTS {
        let fx = LiveFixture::new(Stage::Paper);
        fx.store.insert_order(&intent_row()).expect("insert");
        fx.mock
            .reject_next("POST", "/v2/orders", MORE_THAN_RETRIES, status);

        let err = submit_planned(&fx.ctx(), &auth()).expect_err("must fail");

        assert!(matches!(err, LiveError::Alpaca(_)), "{status}: {err:?}");
        let row = fx.store.order(TLT_ID).expect("read").expect("row");
        assert_eq!(row.state, OrderState::Intent, "status {status}");
        assert_eq!(order_rejected_alerts(&fx), 0, "status {status}");
    }
}

// R-570 edge: 401, 429 and 500 on flatten are not a reject.
#[test]
fn flatten_treats_401_429_and_500_as_failures_not_rejects() {
    for status in NOT_REJECTS {
        let fx = flatten_fixture();
        fx.mock
            .reject_next("POST", "/v2/orders", MORE_THAN_RETRIES, status);

        let result = flatten(&fx.ctx());

        assert!(
            matches!(result, Err(LiveError::Alpaca(_))),
            "{status}: {result:?}"
        );
        let row = fx.store.order(FLATTEN_ID).expect("read").expect("row");
        assert_eq!(row.state, OrderState::Intent, "status {status}");
        assert_eq!(order_rejected_alerts(&fx), 0, "status {status}");
    }
}

// R-570 (old 286, old 489): a 422 marks the order Rejected on flatten.
#[test]
fn flatten_marks_a_422_order_rejected() {
    let fx = flatten_fixture();
    fx.mock.reject_next("POST", "/v2/orders", 1, 422);

    let report = flatten(&fx.ctx()).expect("flatten goes on");

    assert_eq!(report.rejected, 1);
    let row = fx.store.order(FLATTEN_ID).expect("read").expect("row");
    assert_eq!(row.state, OrderState::Rejected);
}

/// One stored `Submitted` TLT order, sent through `submit_planned`, and the
/// path of its cancel at the mock.
fn submitted_fixture() -> (LiveFixture, String) {
    let fx = LiveFixture::new(Stage::Paper);
    fx.store.insert_order(&intent_row()).expect("insert");
    let report = submit_planned(&fx.ctx(), &auth()).expect("submit");
    assert_eq!(report.submitted, 1);
    let row = fx.store.order(TLT_ID).expect("read").expect("row");
    let broker_id = row.broker_order_id.expect("broker id");
    (fx, format!("/v2/orders/{broker_id}"))
}

// R-570 edge row I on cancel: a DELETE answered with 403, 429 or 500 is not an
// order the broker no longer holds open; the call fails.
#[test]
fn cancel_open_fails_on_a_403_429_or_500_cancel() {
    for status in [403, 429, 500] {
        let (fx, cancel_path) = submitted_fixture();
        fx.mock
            .reject_next("DELETE", &cancel_path, MORE_THAN_RETRIES, status);

        let result = cancel_open(&fx.ctx());

        assert!(
            matches!(result, Err(LiveError::Alpaca(_))),
            "{status}: {result:?}"
        );
    }
}

// R-570 on cancel: a DELETE answered with 404 or 422 is a stale row; it is
// skipped, not counted, and the call goes on.
#[test]
fn cancel_open_skips_a_404_or_422_cancel() {
    for status in [404, 422] {
        let (fx, cancel_path) = submitted_fixture();
        fx.mock.reject_next("DELETE", &cancel_path, 1, status);

        let cancelled = cancel_open(&fx.ctx()).unwrap_or_else(|e| panic!("{status}: {e:?}"));

        assert_eq!(cancelled, 0, "status {status}");
    }
}
