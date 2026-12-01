//! The Strategy trait, volatility and covariance estimators, time-series momentum and the buy-and-hold benchmark.
#![allow(clippy::cast_possible_truncation, clippy::cast_possible_wrap)]

pub mod benchmark;
pub mod error;
pub mod estimate;
pub mod strategy;
pub mod tsmom;
pub mod vol;
