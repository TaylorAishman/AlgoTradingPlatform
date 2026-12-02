//! R-651: the raw-bar check of the reference date answers before the adjusted-close check of the
//! signal date (2024-02-29). Pinned as built at 70044ca.

mod common;

use chrono::{DateTime, NaiveDate, Utc};
use common::{d, sessions_2024, sym, LiveFixture};
use pt_alpaca::reference::{clock, WireClock};
use pt_core::money::Price;
use pt_core::order_state::OrderState;
use pt_core::types::{Adjustment, Bar};
use pt_data::reference::sync_assets;
use pt_gate::owner::Stage;
use pt_live::rebalance::{rebalance, RebalanceOutcome};
use pt_live::reconcile::reconcile;
use pt_store::market::BarRow;
use pt_store::trading::{Book, DecisionRow, EquitySnapshot, Mode};
use rust_decimal::Decimal;

fn price(x: f64) -> Price {
    Price::from_f64_shortest(x).expect("price")
}

/// The fixture's bars for the first `count` sessions. Each `(symbol, date, adjustment)` of
/// `skip` is left out; every other bar is stored.
fn seed_bars(fx: &LiveFixture, count: usize, skip: &[(&str, NaiveDate, Adjustment)]) {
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
                if skip.contains(&(*name, *date, adjustment)) {
                    continue;
                }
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
    fx.store.upsert_bars(&rows, Utc::now()).expect("bars");
}

fn snapshot(fx: &LiveFixture, date: NaiveDate) {
    fx.store
        .put_equity_snapshot(&EquitySnapshot {
            book: Book::Paper,
            date,
            cash: Decimal::from(100000),
            positions_value: Decimal::ZERO,
            equity: Decimal::from(100000),
            recorded_at: fx.now(),
        })
        .expect("snapshot");
}

/// Old 303's setup: reference date is the signal date.
fn setup(skip: &[(&str, NaiveDate, Adjustment)]) -> LiveFixture {
    let fx = LiveFixture::new(Stage::Paper);
    assert!(reconcile(&fx.ctx()).expect("reconcile").clean);
    seed_bars(&fx, 41, skip);
    sync_assets(&fx.store, &fx.http, &fx.cfg, fx.now()).expect("assets");
    snapshot(&fx, d(2024, 2, 29));
    fx
}

/// Old 305's setup: bars and snapshots through 2024-03-06, an earlier planned paper decision.
fn late_setup(skip: &[(&str, NaiveDate, Adjustment)]) -> LiveFixture {
    let mut fx = LiveFixture::new(Stage::Paper);
    assert!(reconcile(&fx.ctx()).expect("reconcile").clean);
    seed_bars(&fx, 45, skip);
    sync_assets(&fx.store, &fx.http, &fx.cfg, fx.now()).expect("assets");
    for (m, day) in [(2, 29), (3, 1), (3, 4), (3, 5), (3, 6)] {
        snapshot(&fx, d(2024, m, day));
    }
    fx.store
        .insert_decision(&DecisionRow {
            id: 0,
            strategy_id: "tsmom-v1".to_string(),
            signal_date: d(2024, 1, 31),
            trade_date: Some(d(2024, 2, 1)),
            mode: Mode::Paper,
            status: "planned".to_string(),
            inputs_json: "{}".to_string(),
            outputs_json: "{\"orders\":[]}".to_string(),
            created_at: fx.now(),
        })
        .expect("earlier decision");
    fx.cfg.risk.max_rebalance_delay_sessions = 2;
    fx
}

fn pre_open(date: &str) -> WireClock {
    let at = |t: &str| DateTime::parse_from_rfc3339(&format!("{date}T{t}-05:00")).expect("time");
    WireClock {
        timestamp: at("08:00:00"),
        is_open: false,
        next_open: at("09:30:00"),
        next_close: at("16:00:00"),
    }
}

fn data_not_ready(fx: &LiveFixture) -> Vec<(String, String, String, bool)> {
    fx.store
        .alerts()
        .expect("alerts")
        .into_iter()
        .filter(|a| a.1 == "data_not_ready")
        .collect()
}

fn assert_nothing_written(fx: &LiveFixture) {
    assert!(fx
        .store
        .decision_for("tsmom-v1", d(2024, 2, 29), Mode::Paper)
        .expect("lookup")
        .is_none());
    assert!(fx
        .store
        .decisions(Mode::DryRun)
        .expect("decisions")
        .is_empty());
    let orders = fx
        .store
        .orders_in_states(&[
            OrderState::Intent,
            OrderState::Submitted,
            OrderState::DryRun,
        ])
        .expect("orders");
    assert!(orders.is_empty());
}

fn both_absent(name: &'static str, date: NaiveDate) -> Vec<(&'static str, NaiveDate, Adjustment)> {
    vec![(name, date, Adjustment::Raw), (name, date, Adjustment::All)]
}

fn assert_one_alert(fx: &LiveFixture, message: &str) {
    let alerts = data_not_ready(fx);
    assert_eq!(alerts.len(), 1);
    assert_eq!(alerts[0].0, "warn");
    assert_eq!(alerts[0].2, message);
    assert!(!fx
        .store
        .alerts()
        .expect("alerts")
        .iter()
        .any(|a| a.2.contains("adjusted close")));
}

// R-651
#[test]
fn a_tlt_with_neither_raw_nor_adjusted_bar_is_reported_as_a_missing_bar() {
    let fx = setup(&both_absent("TLT", d(2024, 2, 29)));
    let wire = clock(&fx.http).expect("clock");
    let outcome = rebalance(&fx.ctx(), &wire).expect("rebalance");
    assert_eq!(outcome, RebalanceOutcome::DataNotReady);
    assert_one_alert(&fx, "no bar for TLT on 2024-02-29");
    assert_nothing_written(&fx);
}

// R-651
#[test]
fn three_symbols_with_neither_raw_nor_adjusted_bar_are_reported_as_missing_bars_sorted() {
    let mut skip = Vec::new();
    for name in ["SPY", "TLT", "BIL"] {
        skip.extend(both_absent(name, d(2024, 2, 29)));
    }
    let fx = setup(&skip);
    let wire = clock(&fx.http).expect("clock");
    let outcome = rebalance(&fx.ctx(), &wire).expect("rebalance");
    assert_eq!(outcome, RebalanceOutcome::DataNotReady);
    assert_one_alert(&fx, "no bar for BIL, SPY, TLT on 2024-02-29");
    assert_nothing_written(&fx);
}

// R-651
#[test]
fn a_late_rebalance_missing_the_raw_bar_of_the_reference_date_names_that_date_not_the_signal_date()
{
    let skip = [
        ("TLT", d(2024, 3, 6), Adjustment::Raw),
        ("TLT", d(2024, 2, 29), Adjustment::All),
    ];
    let fx = late_setup(&skip);
    let outcome = rebalance(&fx.ctx(), &pre_open("2024-03-07")).expect("rebalance");
    assert_eq!(outcome, RebalanceOutcome::DataNotReady);
    assert_one_alert(&fx, "no bar for TLT on 2024-03-06");
    assert_nothing_written(&fx);
    assert!(!fx
        .store
        .decisions(Mode::Paper)
        .expect("decisions")
        .iter()
        .any(|r| r.status == "skipped_late"));
}
