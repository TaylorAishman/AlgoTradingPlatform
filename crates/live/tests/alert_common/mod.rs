//! What the alert delivery tests of `rebalance` and `settle` share.
#![allow(dead_code)]

use crate::common::{sessions_2024, sym, LiveFixture};
use chrono::NaiveDate;
use pt_core::money::Price;
use pt_core::types::{Adjustment, Bar};
use pt_ops::alert::Alerter;
use pt_store::market::BarRow;
use pt_store::trading::{Book, EquitySnapshot};
use rust_decimal::Decimal;

fn price(x: f64) -> Price {
    Price::from_f64_shortest(x).expect("price")
}

/// The raw and `all` bars of SPY, TLT and BIL for the first `count` sessions of 2024.
pub fn bar_rows(count: usize) -> Vec<BarRow> {
    let mut rows = Vec::new();
    let mut prev: [Option<f64>; 3] = [None; 3];
    for (i, date) in sessions_2024().iter().take(count).enumerate() {
        let i = i as i64;
        let closes = [
            (100 + i + (i % 2)) as f64,
            (1000 - 5 * i + 2 * (i % 3)) as f64 / 10.0,
            (10000 + i) as f64 / 100.0,
        ];
        for (k, name) in ["SPY", "TLT", "BIL"].iter().enumerate() {
            let close = closes[k];
            let open = prev[k].unwrap_or(close);
            prev[k] = Some(close);
            for adjustment in [Adjustment::Raw, Adjustment::All] {
                rows.push(BarRow {
                    bar: Bar {
                        symbol: sym(name),
                        date: *date,
                        open: price(open),
                        high: price(open.max(close)),
                        low: price(open.min(close)),
                        close: price(close),
                        volume: 1_000_000,
                    },
                    adjustment,
                    feed: "sip".to_string(),
                });
            }
        }
    }
    rows
}

/// A paper equity snapshot of 100000 on `date`.
pub fn snapshot(fx: &LiveFixture, date: NaiveDate) -> EquitySnapshot {
    EquitySnapshot {
        book: Book::Paper,
        date,
        cash: Decimal::from(100000),
        positions_value: Decimal::ZERO,
        equity: Decimal::from(100000),
        recorded_at: fx.now(),
    }
}

/// Set the fixture's alerter to the hook: the webhook is `<mock url>/hook`.
pub fn use_hook(fx: &mut LiveFixture) {
    fx.alerter = Alerter::new(Some(format!("{}/hook", fx.mock.url())), Vec::new());
}

/// The JSON bodies of the `POST /hook` the mock recorded.
pub fn hook_posts(fx: &LiveFixture) -> Vec<serde_json::Value> {
    fx.mock
        .requests()
        .iter()
        .filter(|r| r.method == "POST" && r.path == "/hook")
        .map(|r| serde_json::from_str(&r.body).expect("hook body is json"))
        .collect()
}

/// The stored alerts with this code: (level, code, message, delivered).
pub fn stored(fx: &LiveFixture, code: &str) -> Vec<(String, String, String, bool)> {
    fx.store
        .alerts()
        .expect("alerts")
        .into_iter()
        .filter(|a| a.1 == code)
        .collect()
}
