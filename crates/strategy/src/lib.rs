//! The Strategy trait, volatility and covariance estimators, time-series momentum and the buy-and-hold benchmark.

pub mod alpha_ops;
pub mod alphas;
pub mod benchmark;
pub mod combo;
pub mod erc;
pub mod error;
pub mod estimate;
pub mod gpa;
pub mod lazy;
pub mod pairs;
pub mod rank;
pub mod registry;
pub mod sestm_signal;
pub mod sma;
pub mod strategy;
pub mod trend_ema;
pub mod tsmom;
pub mod vol;
pub mod xsmom;
