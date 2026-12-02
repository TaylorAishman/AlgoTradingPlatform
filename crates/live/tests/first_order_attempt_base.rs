//! R-499: retries of an edited approval are numbered after the attempts
//! already stored for today, so ids never repeat and never restart at zero.

mod common;

use std::sync::{Arc, Mutex};
use std::time::Duration;

use common::{d, LiveFixture};
use pt_alpaca::auth::Credentials;
use pt_alpaca::endpoints::Endpoints;
use pt_alpaca::http::HttpClient;
use pt_alpaca::limiter::{RateLimiter, Sleeper, SystemClock};
use pt_core::order_state::OrderState;
use pt_gate::gate::Gate;
use pt_gate::owner::{FirstOrderApproval, OwnerFile, Stage};
use pt_live::cycle::{run_cycle, RunStatus};

/// Swallows every wait so the back-off costs no time.
#[derive(Default)]
struct Recording(Mutex<Vec<Duration>>);

impl Sleeper for Recording {
    fn sleep(&self, d: Duration) {
        self.0.lock().unwrap().push(d);
    }
}

fn gate(qty: u64, max_qty: u64) -> Gate {
    Gate::new(OwnerFile {
        stage: Stage::FirstOrder,
        account_flat_confirmed_on: Some(d(2024, 2, 29)),
        first_order: Some(FirstOrderApproval {
            symbol: "SPY".to_string(),
            side: "buy".to_string(),
            qty,
            max_qty,
            valid_on: d(2024, 3, 1),
        }),
        ..OwnerFile::default()
    })
}

fn setup() -> LiveFixture {
    let mut fx = LiveFixture::new(Stage::FirstOrder);
    fx.gate = gate(1, 1);
    let sleeper: Arc<dyn Sleeper> = Arc::new(Recording::default());
    let url = fx.mock.url();
    let limiter =
        RateLimiter::new(u32::MAX, Arc::new(SystemClock::new()), sleeper.clone()).expect("limiter");
    fx.http = HttpClient::new(
        Endpoints::with_overrides(Some(&url), Some(&url)).expect("loopback"),
        Credentials::new("FAKEKEYID".to_string(), "FAKESECRET".to_string()),
        limiter,
        sleeper,
    );
    fx
}

/// Client order ids of the POSTs the mock recorded, in order.
fn post_ids(fx: &LiveFixture) -> Vec<String> {
    fx.mock
        .requests()
        .into_iter()
        .filter(|r| r.method == "POST" && r.path.starts_with("/v2/orders"))
        .map(|r| {
            let v: serde_json::Value = serde_json::from_str(&r.body).expect("json body");
            v["client_order_id"].as_str().expect("id").to_string()
        })
        .collect()
}

fn ids_in(fx: &LiveFixture, state: OrderState) -> Vec<String> {
    let mut ids: Vec<String> = fx
        .store
        .orders_in_states(&[state])
        .expect("orders")
        .into_iter()
        .map(|o| o.client_order_id)
        .collect();
    ids.sort();
    ids
}

// R-499: the attempt base is the latest stored attempt number, so an edited
// approval whose first retry is rejected continues at r6, then r7.
#[test]
fn retries_of_an_edited_approval_continue_the_stored_attempt_numbers() {
    let mut fx = setup();
    fx.mock.reject_next("POST", "/v2/orders", 6, 422);
    let first = run_cycle(&fx.ctx()).expect("first run");
    assert_eq!(first.status, RunStatus::Failed);
    assert_eq!(
        post_ids(&fx),
        [
            "pt-first-20240301-SPY",
            "pt-first-20240301-SPY-r1",
            "pt-first-20240301-SPY-r2",
            "pt-first-20240301-SPY-r3",
            "pt-first-20240301-SPY-r4",
            "pt-first-20240301-SPY-r5",
        ]
    );

    fx.gate = gate(2, 5);
    fx.mock.reject_next("POST", "/v2/orders", 1, 422);
    let second = run_cycle(&fx.ctx()).expect("second run");

    assert_eq!(second.status, RunStatus::Ok);
    let ids = post_ids(&fx);
    assert_eq!(
        ids[6..],
        ["pt-first-20240301-SPY-r6", "pt-first-20240301-SPY-r7"]
    );
    assert_eq!(
        ids_in(&fx, OrderState::Submitted),
        ["pt-first-20240301-SPY-r7"]
    );
}
