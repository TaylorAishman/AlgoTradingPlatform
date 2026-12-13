//! R-823: the signals of each of the fourteen registry strategies at `asof` do not depend
//! on anything after `asof` (card items S157-F02, S157-X10, S155-X08, S65-X01), through
//! `common::prop::runner()`. For random bars and features on a `MemoryView`, the
//! `SignalSet` at `asof` is the same before and after every bar dated after `asof` and
//! every feature available at or after `session_cut(asof)` is replaced by a random one.

mod common;

use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use chrono::{DateTime, Datelike, Duration, NaiveDate, Weekday};
use proptest::prelude::*;
use pt_calendar::calendar::TradingCalendar;
use pt_calendar::cut::session_cut;
use pt_core::types::Symbol;
use pt_core::view::{AdjBar, FeatureName, FeaturePoint, HistoryView, MemoryView};
use pt_strategy::estimate::VolParams;
use pt_strategy::registry::{build, kind, ToolContext, ToolParams, UniverseKind, IDS};

const SESSIONS: usize = 300;
const RISK_FREE: &str = "RFR";
const ETFS: usize = 4;
const STOCKS: usize = 12;
/// The first `asof` index, late enough for every look-back; the last session is never `asof`
/// (a trade session must follow it).
const ASOF_FROM: usize = 270;
/// The feature points before the cut are the sessions this far back and further.
const FEATURE_LAG: usize = 25;
const FEATURE_POINTS: usize = 36;

fn sym(s: &str) -> Symbol {
    Symbol::new(s).expect("valid symbol")
}

fn etf_names() -> Vec<String> {
    (1..=ETFS).map(|i| format!("E{i:02}")).collect()
}

fn stock_names() -> Vec<String> {
    (1..=STOCKS).map(|i| format!("S{i:02}")).collect()
}

fn sessions() -> Vec<NaiveDate> {
    let start = NaiveDate::from_ymd_opt(2023, 1, 2).expect("valid date");
    (0i64..)
        .map(|k| start + Duration::days(k))
        .filter(|d| !matches!(d.weekday(), Weekday::Sat | Weekday::Sun))
        .take(SESSIONS)
        .collect()
}

fn context(calendar: &Arc<TradingCalendar>) -> ToolContext {
    ToolContext {
        calendar: calendar.clone(),
        risk_free: sym(RISK_FREE),
        tsmom_lookbacks: vec![1, 3],
        etfs: etf_names().iter().map(|n| sym(n)).collect(),
        stocks: stock_names().iter().map(|n| sym(n)).collect(),
        financial: BTreeSet::new(),
        vol: VolParams {
            com_days: 60.0,
            annualization: 261.0,
            min_obs: 20,
            max_obs: 250,
        },
        // The 300 sessions hold about 14 months: a 6-month trend window has signals.
        params: ToolParams {
            trend_ema_months: 6,
            ..ToolParams::default()
        },
    }
}

/// Random series: one row of `SESSIONS` values per symbol.
fn matrix(rows: usize, low: f64, high: f64) -> impl Strategy<Value = Vec<Vec<f64>>> {
    prop::collection::vec(prop::collection::vec(low..high, SESSIONS), rows)
}

/// Every random input of one case. Closes, volumes and feature tails each come twice:
/// the second copy replaces what lies after `asof`.
#[derive(Debug, Clone)]
struct Case {
    asof_idx: usize,
    closes: Vec<Vec<f64>>,
    closes_alt: Vec<Vec<f64>>,
    volumes: Vec<Vec<f64>>,
    volumes_alt: Vec<Vec<f64>>,
    features: Vec<Vec<f64>>,
    tail: Vec<Vec<f64>>,
    tail_alt: Vec<Vec<f64>>,
}

fn cases() -> impl Strategy<Value = Case> {
    let symbols = 1 + ETFS + STOCKS;
    (
        ASOF_FROM..SESSIONS - 1,
        matrix(symbols, 50.0, 150.0),
        matrix(symbols, 50.0, 150.0),
        matrix(symbols, 1.0e5, 1.0e6),
        matrix(symbols, 1.0e5, 1.0e6),
        matrix(STOCKS, -1.0, 1.0),
        matrix(STOCKS, -1.0, 1.0),
        matrix(STOCKS, -1.0, 1.0),
    )
        .prop_map(
            |(asof_idx, closes, closes_alt, volumes, volumes_alt, features, tail, tail_alt)| Case {
                asof_idx,
                closes,
                closes_alt,
                volumes,
                volumes_alt,
                features,
                tail,
                tail_alt,
            },
        )
}

/// The feature names the strategies read: `gpa-v1`, `lazy-prices-v1` and `sestm-v1`.
const FEATURES: [&str; 3] = ["gpa", "sim_cosine", "sestm_score"];

/// A view of every symbol: the bars through `asof_idx` from `closes`, the later bars from
/// the `later` set, and for each stock and each of `FEATURES` the feature points before the
/// cut from `features` with the points at or after the cut from `tail`.
fn view(
    case: &Case,
    dates: &[NaiveDate],
    later: (&[Vec<f64>], &[Vec<f64>]),
    tail: &[Vec<f64>],
) -> MemoryView {
    let mut v = MemoryView::new();
    let names: Vec<String> = std::iter::once(RISK_FREE.to_string())
        .chain(etf_names())
        .chain(stock_names())
        .collect();
    for (s, name) in names.iter().enumerate() {
        let symbol = sym(name);
        for (i, date) in dates.iter().enumerate() {
            let (closes, volumes) = if i <= case.asof_idx {
                (&case.closes[s], &case.volumes[s])
            } else {
                (&later.0[s], &later.1[s])
            };
            let close = closes[i];
            let open = if i == 0 { close } else { closes[i - 1] };
            v.push_adj_close(&symbol, *date, close);
            v.push_adj_bar(
                &symbol,
                AdjBar {
                    date: *date,
                    open,
                    high: open.max(close) * 1.01,
                    low: open.min(close) * 0.99,
                    close,
                    volume: volumes[i],
                },
            );
        }
    }
    // Every point is of the period `asof`, so `sestm-v1` reads them all.
    let period = dates[case.asof_idx].to_string();
    for feature in FEATURES {
        let fname = FeatureName::new(feature).expect("valid feature name");
        for (k, name) in stock_names().iter().enumerate() {
            let symbol = sym(name);
            for j in 0..FEATURE_POINTS {
                let at = case.asof_idx - FEATURE_LAG - j;
                v.push_feature(
                    &symbol,
                    &fname,
                    point(
                        case.features[k][j],
                        &period,
                        session_cut(dates[at]).expect("cut") - Duration::minutes(1),
                    ),
                );
            }
            for at in case.asof_idx..SESSIONS {
                v.push_feature(
                    &symbol,
                    &fname,
                    point(tail[k][at], &period, session_cut(dates[at]).expect("cut")),
                );
            }
        }
    }
    v
}

/// Whether the two views differ in the first bar after `asof` and in the feature point
/// exactly at the cut of `asof`, so the replacement is real.
fn replaced(one: &MemoryView, two: &MemoryView, dates: &[NaiveDate], asof_idx: usize) -> bool {
    let stock = sym("S01");
    let next = dates[asof_idx + 1];
    let bars_differ = one.adj_closes(&stock, next, 1) != two.adj_closes(&stock, next, 1);
    // A point available at the cut is the latest one strictly before one minute after it.
    let after_cut = session_cut(dates[asof_idx]).expect("cut") + Duration::minutes(1);
    let mut features_differ = true;
    for feature in FEATURES {
        let fname = FeatureName::new(feature).expect("valid feature name");
        let a = one.feature(&stock, &fname, after_cut).map(|p| p.value);
        let b = two.feature(&stock, &fname, after_cut).map(|p| p.value);
        features_differ = features_differ && a.is_some() && a != b;
    }
    bars_differ && features_differ
}

fn point(value: f64, period: &str, available_at: DateTime<chrono::Utc>) -> FeaturePoint {
    FeaturePoint {
        value,
        period: period.to_string(),
        available_at,
    }
}

/// Same keys in the same order and the same bits per value: exact, and a NaN equals itself.
fn same_bits(a: &BTreeMap<Symbol, f64>, b: &BTreeMap<Symbol, f64>) -> bool {
    a.len() == b.len()
        && a.iter()
            .zip(b)
            .all(|((ka, va), (kb, vb))| ka == kb && va.to_bits() == vb.to_bits())
}

// R-823 (S157-F02, S157-X10, S155-X08, S65-X01): for each of the fourteen IDs built by
// `registry::build`, replacing the bars after `asof` and the features at or after the cut
// leaves the `SignalSet` at `asof` equal. Each case builds its two views once and checks
// all fourteen strategies on them.
#[test]
fn registry_signals_at_asof_ignore_bars_and_features_after_the_cut() {
    let dates = sessions();
    let calendar = Arc::new(TradingCalendar::new(dates.clone()).expect("ascending sessions"));
    let ctx = context(&calendar);
    let universe: Vec<Symbol> = etf_names()
        .iter()
        .chain(stock_names().iter())
        .map(|n| sym(n))
        .collect();
    let ids: Vec<&str> = IDS
        .iter()
        .copied()
        .filter(|id| *id != "tsmom-v1" && *id != "bh-volscaled-v1")
        .collect();
    assert_eq!(ids.len(), 14, "fourteen new IDs: {ids:?}");
    let strategies: Vec<_> = ids
        .iter()
        .map(|id| build(id, &ctx).expect("registry ID builds"))
        .collect();
    let with_signals: Vec<Cell<usize>> = ids.iter().map(|_| Cell::new(0)).collect();
    let with_replacement = Cell::new(0usize);
    common::prop::runner()
        .run(&cases(), |case| {
            let asof = dates[case.asof_idx];
            let one = view(
                &case,
                &dates,
                (&case.closes_alt, &case.volumes_alt),
                &case.tail,
            );
            let two = view(&case, &dates, (&case.closes, &case.volumes), &case.tail_alt);
            if replaced(&one, &two, &dates, case.asof_idx) {
                with_replacement.set(with_replacement.get() + 1);
            }
            for (k, strategy) in strategies.iter().enumerate() {
                let id = ids[k];
                let s1 = strategy.signals(&universe, asof, &one);
                let s2 = strategy.signals(&universe, asof, &two);
                prop_assert!(s1.is_ok(), "{} signals failed: {:?}", id, s1);
                prop_assert!(s2.is_ok(), "{} signals failed: {:?}", id, s2);
                let (s1, s2) = (s1.unwrap(), s2.unwrap());
                prop_assert_eq!(s1.asof, s2.asof);
                prop_assert!(
                    same_bits(&s1.signals, &s2.signals),
                    "{} signals {:?} vs {:?}",
                    id,
                    s1.signals,
                    s2.signals
                );
                prop_assert_eq!(&s1.ineligible, &s2.ineligible);
                if !s1.signals.is_empty() {
                    with_signals[k].set(with_signals[k].get() + 1);
                }
            }
            Ok(())
        })
        .unwrap();
    for (k, id) in ids.iter().enumerate() {
        assert!(with_signals[k].get() > 0, "{id}: no case produced a signal");
    }
    assert!(
        with_replacement.get() > 0,
        "no case replaced the bars after asof and the features at the cut"
    );
}

// R-823: the fourteen IDs are the registry IDs other than the two landed ones, six of
// them on ETFs and the other eight on stocks, so the test above covers both universes.
#[test]
fn the_fourteen_ids_cover_both_universe_kinds() {
    let new: Vec<&str> = IDS
        .iter()
        .copied()
        .filter(|id| *id != "tsmom-v1" && *id != "bh-volscaled-v1")
        .collect();
    let etf = new
        .iter()
        .filter(|id| kind(id) == Some(UniverseKind::Etf))
        .count();
    let stock = new
        .iter()
        .filter(|id| kind(id) == Some(UniverseKind::Stock))
        .count();
    assert_eq!((etf, stock), (6, 8));
}
