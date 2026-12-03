//! Property of the engine against the vector calculator (R-615), through
//! `common::prop::runner()`. Cost model per card item S1-C17 and S1-F02: the engines
//! agree exactly at zero cost and diverge only by the cost terms with costs on.

mod common;

use std::cell::Cell;
use std::collections::BTreeMap;

use chrono::{Datelike, Duration, NaiveDate, Weekday};
use proptest::prelude::*;
use pt_calendar::calendar::TradingCalendar;
use pt_core::cost::CostSpec;
use pt_core::money::Price;
use pt_core::types::{Bar, Symbol, Weights};
use pt_core::view::MemoryView;
use pt_engine::simulate::{simulate, SimConfig};
use pt_risk::pretrade::RiskLimits;
use pt_vector::vector::{vector_equity, VectorInputs};
use rust_decimal::Decimal;

const SYMBOLS: [&str; 3] = ["AAA", "BBB", "CCC"];
/// One session before the 60 simulated ones, which the vector calculator sizes from.
const SESSIONS: usize = 61;

#[derive(Debug, Clone)]
struct Case {
    /// `[session][symbol]` opens and closes in cents.
    open: Vec<[i64; 3]>,
    close: Vec<[i64; 3]>,
    /// Two trade-date indices into the sessions (1 to 60) and a weight row each, in millionths.
    trades: Vec<(usize, [i64; 3])>,
}

fn row_cents() -> impl Strategy<Value = [i64; 3]> {
    prop::array::uniform3(100i64..=50_000)
}

fn case() -> impl Strategy<Value = Case> {
    (
        prop::collection::vec(row_cents(), SESSIONS),
        prop::collection::vec(row_cents(), SESSIONS),
        prop::collection::btree_set(1usize..SESSIONS, 2),
        prop::collection::vec(prop::array::uniform3(-300_000i64..=300_000), 2),
    )
        .prop_map(|(open, close, idx, rows)| Case {
            open,
            close,
            trades: idx.into_iter().zip(rows).collect(),
        })
}

fn sessions() -> Vec<NaiveDate> {
    let mut d = NaiveDate::from_ymd_opt(2024, 1, 1).unwrap();
    let mut out = Vec::new();
    while out.len() < SESSIONS {
        if !matches!(d.weekday(), Weekday::Sat | Weekday::Sun) {
            out.push(d);
        }
        d += Duration::days(1);
    }
    out
}

fn limits() -> RiskLimits {
    RiskLimits {
        max_order_notional: Decimal::from(10_i64.pow(15)),
        max_weight: Decimal::ONE,
        max_gross: Decimal::from(10),
        daily_loss_limit: Decimal::ONE,
        max_drawdown: Decimal::ONE,
    }
}

fn cents(c: i64) -> Decimal {
    Decimal::new(c, 2)
}

/// Run both calculators; `None` when the engine rejected an order.
fn compare(c: &Case, cost: CostSpec) -> Option<(Vec<Decimal>, Vec<Decimal>)> {
    let dates = sessions();
    let cal = TradingCalendar::new(dates.clone()).unwrap();
    let symbols: Vec<Symbol> = SYMBOLS.iter().map(|s| Symbol::new(s).unwrap()).collect();
    let mut view = MemoryView::new();
    for (i, &date) in dates.iter().enumerate() {
        for (j, s) in symbols.iter().enumerate() {
            let o = Price::new(cents(c.open[i][j])).unwrap();
            let cl = Price::new(cents(c.close[i][j])).unwrap();
            view.push_exec(Bar {
                symbol: s.clone(),
                date,
                open: o,
                high: o.max(cl),
                low: o.min(cl),
                close: cl,
                volume: 1_000_000,
            });
        }
    }
    let mut weights: BTreeMap<NaiveDate, Weights> = BTreeMap::new();
    let mut rows: BTreeMap<NaiveDate, Vec<Decimal>> = BTreeMap::new();
    for (i, w) in &c.trades {
        let row: Vec<Decimal> = w.iter().map(|m| Decimal::new(*m, 6)).collect();
        weights.insert(
            dates[*i],
            symbols.iter().cloned().zip(row.iter().copied()).collect(),
        );
        rows.insert(dates[*i], row);
    }
    let capital = Decimal::from(100_000);
    let cfg = SimConfig {
        start: dates[1],
        end: dates[SESSIONS - 1],
        initial_capital: capital,
        cost,
        limits: limits(),
        universe: symbols.clone(),
    };
    let sim = simulate(&cfg, &weights, &view, &cal).expect("simulate");
    if !sim.clean() {
        return None;
    }
    let inputs = VectorInputs {
        dates: dates.clone(),
        symbols,
        open: c
            .open
            .iter()
            .map(|r| r.iter().map(|&x| cents(x)).collect())
            .collect(),
        close: c
            .close
            .iter()
            .map(|r| r.iter().map(|&x| cents(x)).collect())
            .collect(),
        weights: rows,
        days_to_next: dates
            .iter()
            .map(|d| cal.next_session(*d).map_or(1, |n| (n - *d).num_days()))
            .collect(),
        initial_capital: capital,
        cost,
    };
    let vector = vector_equity(&inputs).expect("vector_equity");
    let engine: Vec<Decimal> = sim.equity.iter().map(|(_, e)| *e).collect();
    Some((engine, vector[1..].to_vec()))
}

fn run(cost: CostSpec, tolerance: Decimal) {
    let compared = Cell::new(0u32);
    common::prop::runner()
        .run(&case(), |c| {
            if let Some((engine, vector)) = compare(&c, cost) {
                compared.set(compared.get() + 1);
                prop_assert_eq!(engine.len(), 60);
                prop_assert_eq!(vector.len(), 60);
                for (i, (e, v)) in engine.iter().zip(&vector).enumerate() {
                    prop_assert!(
                        (*e - *v).abs() <= tolerance,
                        "session {}: engine {} vector {}",
                        i,
                        e,
                        v
                    );
                }
            }
            Ok(())
        })
        .unwrap();
    assert!(compared.get() > 0, "every case had a rejected order");
}

// R-615: exactly equal at zero cost.
#[test]
fn engine_and_vector_equity_are_equal_at_zero_cost() {
    run(CostSpec::zero(), Decimal::ZERO);
}

// R-615: within 0.01 with spread 5, fee 1, borrow 50 and no impact.
#[test]
fn engine_and_vector_equity_agree_within_one_cent_with_costs() {
    let cost = CostSpec {
        spread_bps: Decimal::from(5),
        fee_bps: Decimal::ONE,
        impact_coeff: Decimal::ZERO,
        borrow_bps_annual: Decimal::from(50),
    };
    run(cost, Decimal::new(1, 2));
}
