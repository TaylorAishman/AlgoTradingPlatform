//! Read-only market data views.

use crate::error::CoreError;
use crate::types::{Bar, Symbol};
use chrono::{DateTime, NaiveDate, Utc};
use std::collections::BTreeMap;

/// Longest accepted feature name, in characters.
const MAX_FEATURE_NAME_LEN: usize = 40;

/// A feature name: 1 to 40 characters of `a-z`, `0-9` and `_`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FeatureName(String);

impl FeatureName {
    /// Validate and wrap a feature name.
    pub fn new(s: &str) -> Result<Self, CoreError> {
        let valid = !s.is_empty()
            && s.len() <= MAX_FEATURE_NAME_LEN
            && s.chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_');
        if valid {
            Ok(Self(s.to_string()))
        } else {
            Err(CoreError::InvalidFeatureName(s.to_string()))
        }
    }

    /// The feature name text.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// A fully adjusted daily bar.
#[derive(Debug, Clone, PartialEq)]
pub struct AdjBar {
    pub date: NaiveDate,
    pub open: f64,
    pub high: f64,
    pub low: f64,
    pub close: f64,
    pub volume: f64,
}

/// One value of a feature, with the period it describes and the instant it became known.
#[derive(Debug, Clone, PartialEq)]
pub struct FeaturePoint {
    pub value: f64,
    pub period: String,
    pub available_at: DateTime<Utc>,
}

pub trait HistoryView {
    /// Adjusted closes for sessions on or before `asof`, oldest first, at most `max` of them.
    fn adj_closes(&self, symbol: &Symbol, asof: NaiveDate, max: usize) -> Vec<(NaiveDate, f64)>;

    /// Fully adjusted bars on or before `asof`, oldest first, at most `max`. Default: empty.
    fn adj_bars(&self, _symbol: &Symbol, _asof: NaiveDate, _max: usize) -> Vec<AdjBar> {
        vec![]
    }

    /// The feature point with the greatest `available_at` strictly before `before`. Default: None.
    fn feature(
        &self,
        _symbol: &Symbol,
        _name: &FeatureName,
        _before: DateTime<Utc>,
    ) -> Option<FeaturePoint> {
        None
    }
}

pub trait MarketView: HistoryView {
    /// The bar on the execution basis for `date`, if any.
    fn exec_bar(&self, symbol: &Symbol, date: NaiveDate) -> Option<Bar>;
    /// Mean volume in shares over the last `sessions` sessions on or before `asof`;
    /// `None` when fewer than `sessions` sessions are available.
    fn adv_shares(&self, symbol: &Symbol, asof: NaiveDate, sessions: usize) -> Option<f64>;
}

/// In-memory view for tests and the vector cross-check.
#[derive(Debug, Clone, Default)]
pub struct MemoryView {
    adj: BTreeMap<Symbol, BTreeMap<NaiveDate, f64>>,
    exec: BTreeMap<Symbol, BTreeMap<NaiveDate, Bar>>,
}

impl MemoryView {
    pub fn new() -> MemoryView {
        MemoryView::default()
    }

    /// Record an execution bar; a later push for the same symbol and date replaces the earlier one.
    pub fn push_exec(&mut self, bar: Bar) {
        self.exec
            .entry(bar.symbol.clone())
            .or_default()
            .insert(bar.date, bar);
    }

    /// Record an adjusted close; a later push for the same date replaces the earlier one.
    pub fn push_adj_close(&mut self, symbol: &Symbol, date: NaiveDate, close: f64) {
        self.adj
            .entry(symbol.clone())
            .or_default()
            .insert(date, close);
    }
}

impl HistoryView for MemoryView {
    fn adj_closes(&self, symbol: &Symbol, asof: NaiveDate, max: usize) -> Vec<(NaiveDate, f64)> {
        let Some(series) = self.adj.get(symbol) else {
            return Vec::new();
        };
        let mut out: Vec<(NaiveDate, f64)> = series
            .range(..=asof)
            .rev()
            .take(max)
            .map(|(d, c)| (*d, *c))
            .collect();
        out.reverse();
        out
    }
}

impl MarketView for MemoryView {
    fn exec_bar(&self, symbol: &Symbol, date: NaiveDate) -> Option<Bar> {
        self.exec.get(symbol)?.get(&date).cloned()
    }

    /// Mean volume of the latest `sessions` bars on or before `asof`.
    fn adv_shares(&self, symbol: &Symbol, asof: NaiveDate, sessions: usize) -> Option<f64> {
        if sessions == 0 {
            return None;
        }
        let series = self.exec.get(symbol)?;
        let vols: Vec<f64> = series
            .range(..=asof)
            .rev()
            .take(sessions)
            .map(|(_, b)| b.volume as f64)
            .collect();
        if vols.len() < sessions {
            return None;
        }
        Some(vols.iter().sum::<f64>() / sessions as f64)
    }
}
