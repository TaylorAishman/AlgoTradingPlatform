//! The store-backed market view.

use crate::error::DataError;
use chrono::{DateTime, NaiveDate, Utc};
use pt_core::money::Price;
use pt_core::types::{Adjustment, Bar, PriceBasis, Symbol};
use pt_core::view::{AdjBar, FeatureName, FeaturePoint, HistoryView, MarketView};
use pt_store::db::Store;
use rust_decimal::prelude::ToPrimitive;
use std::collections::BTreeMap;

/// The names of the features `derive` stores (architecture 6.4).
const FEATURE_NAMES: [&str; 3] = ["gpa", "sim_cosine", "sestm_score"];

/// Market data and features read from the store once, as of an optional instant.
#[derive(Debug, Clone)]
pub struct StoreView {
    adj: BTreeMap<Symbol, BTreeMap<NaiveDate, AdjBar>>,
    exec: BTreeMap<Symbol, BTreeMap<NaiveDate, Bar>>,
    /// The points of each symbol and name, ordered by `available_at`, then store `id`.
    features: BTreeMap<Symbol, BTreeMap<FeatureName, Vec<FeaturePoint>>>,
}

impl StoreView {
    /// Load the fully adjusted bars of `symbols` from `feed`, using each date's latest
    /// version fetched at or before `asof` (the latest overall when `None`), and every
    /// feature row of each symbol computed at or before `asof` (every row when `None`).
    pub fn load(
        store: &Store,
        symbols: &[Symbol],
        feed: &str,
        basis: PriceBasis,
        asof: Option<DateTime<Utc>>,
    ) -> Result<StoreView, DataError> {
        let exec_adjustment = match basis {
            PriceBasis::Raw => Adjustment::Raw,
            PriceBasis::Adjusted => Adjustment::All,
        };
        let mut adj = BTreeMap::new();
        let mut exec = BTreeMap::new();
        let mut features = BTreeMap::new();
        for symbol in symbols {
            let bars = store.bars_asof(
                symbol,
                Adjustment::All,
                feed,
                NaiveDate::from_ymd_opt(1, 1, 1).unwrap_or(NaiveDate::MIN),
                NaiveDate::from_ymd_opt(9999, 12, 31).unwrap_or(NaiveDate::MAX),
                asof,
            )?;
            let mut series = BTreeMap::new();
            for bar in bars {
                let adj_bar = AdjBar {
                    date: bar.date,
                    open: price_f64(symbol, bar.date, "open", bar.open)?,
                    high: price_f64(symbol, bar.date, "high", bar.high)?,
                    low: price_f64(symbol, bar.date, "low", bar.low)?,
                    close: price_f64(symbol, bar.date, "close", bar.close)?,
                    volume: bar.volume as f64,
                };
                series.insert(bar.date, adj_bar);
            }
            adj.insert(symbol.clone(), series);
            let exec_bars = store.bars_asof(
                symbol,
                exec_adjustment,
                feed,
                NaiveDate::from_ymd_opt(1, 1, 1).unwrap_or(NaiveDate::MIN),
                NaiveDate::from_ymd_opt(9999, 12, 31).unwrap_or(NaiveDate::MAX),
                asof,
            )?;
            exec.insert(
                symbol.clone(),
                exec_bars.into_iter().map(|b| (b.date, b)).collect(),
            );
            let mut by_name = BTreeMap::new();
            for name in FEATURE_NAMES {
                let feature_name = FeatureName::new(name).map_err(|e| {
                    DataError::Invalid(format!("feature name {name} is refused: {e}"))
                })?;
                let rows = store.features_known(symbol.as_str(), name, asof)?;
                let points: Vec<FeaturePoint> = rows
                    .into_iter()
                    .map(|r| FeaturePoint {
                        value: r.value,
                        period: r.period,
                        available_at: r.available_at,
                    })
                    .collect();
                by_name.insert(feature_name, points);
            }
            features.insert(symbol.clone(), by_name);
        }
        Ok(StoreView {
            adj,
            exec,
            features,
        })
    }
}

/// The price `field` of the bar of `symbol` on `date` as an `f64`.
fn price_f64(
    symbol: &Symbol,
    date: NaiveDate,
    field: &str,
    price: Price,
) -> Result<f64, DataError> {
    price
        .value()
        .to_f64()
        .ok_or_else(|| DataError::Invalid(format!("{field} of {symbol} on {date} is not a number")))
}

impl HistoryView for StoreView {
    fn adj_closes(&self, symbol: &Symbol, asof: NaiveDate, max: usize) -> Vec<(NaiveDate, f64)> {
        let Some(series) = self.adj.get(symbol) else {
            return Vec::new();
        };
        let mut out: Vec<(NaiveDate, f64)> = series
            .range(..=asof)
            .rev()
            .take(max)
            .map(|(d, b)| (*d, b.close))
            .collect();
        out.reverse();
        out
    }

    fn adj_bars(&self, symbol: &Symbol, asof: NaiveDate, max: usize) -> Vec<AdjBar> {
        let Some(series) = self.adj.get(symbol) else {
            return Vec::new();
        };
        let mut out: Vec<AdjBar> = series
            .range(..=asof)
            .rev()
            .take(max)
            .map(|(_, b)| b.clone())
            .collect();
        out.reverse();
        out
    }

    fn feature(
        &self,
        symbol: &Symbol,
        name: &FeatureName,
        before: DateTime<Utc>,
    ) -> Option<FeaturePoint> {
        let points = self.features.get(symbol)?.get(name)?;
        // Points are ordered by `available_at`, then `id`: the last one before the cut
        // has the greatest `available_at`, and among equal instants the latest stored.
        points
            .iter()
            .rev()
            .find(|p| p.available_at < before)
            .cloned()
    }
}

impl MarketView for StoreView {
    fn exec_bar(&self, symbol: &Symbol, date: NaiveDate) -> Option<Bar> {
        self.exec.get(symbol)?.get(&date).cloned()
    }

    fn adv_shares(&self, symbol: &Symbol, asof: NaiveDate, sessions: usize) -> Option<f64> {
        if sessions == 0 {
            return None;
        }
        let series = self.exec.get(symbol)?;
        let volumes: Vec<f64> = series
            .range(..=asof)
            .rev()
            .take(sessions)
            .map(|(_, b)| b.volume as f64)
            .collect();
        if volumes.len() < sessions {
            return None;
        }
        Some(volumes.iter().sum::<f64>() / sessions as f64)
    }
}
