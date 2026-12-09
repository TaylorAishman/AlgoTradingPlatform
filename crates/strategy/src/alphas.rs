//! The `alpha101-*` formulas and strategy (Arch 6.5, D-148). Bars are oldest first; every window
//! ends at the last bar, the signal date.

use pt_core::view::AdjBar;

use crate::alpha_ops::{correlation, delta, sign, sum, ts_max, ts_min};

/// Alpha#006: the window of the open-volume correlation, in sessions (S149-F023).
const ALPHA_006_DAYS: usize = 10;
/// Alpha#009: the window of the least and greatest close change, in sessions (S149-F026).
const ALPHA_009_DAYS: usize = 5;
/// Alpha#023: the window of the mean high, in sessions (S149-F040).
const ALPHA_023_MEAN_DAYS: usize = 20;
/// Alpha#023: the lag of the high change, in sessions (S149-F040).
const ALPHA_023_DELTA_DAYS: usize = 2;
/// Alpha#101: the constant added to the range, as S149-F118 prints it.
const ALPHA_101_RANGE_OFFSET: f64 = 0.001;

/// The raw value of the alpha101 formula `id` ("006", "009", "012", "023" or "101") on `bars`,
/// before normalisation (R-816). `None` for an unknown `id` or fewer bars than the formula needs.
pub fn alpha_value(id: &str, bars: &[AdjBar]) -> Option<f64> {
    match id {
        "006" => alpha_006(bars),
        "009" => alpha_009(bars),
        "012" => alpha_012(bars),
        "023" => alpha_023(bars),
        "101" => alpha_101(bars),
        _ => None,
    }
}

/// `-1 * correlation(open, volume, 10)` (S149-F023). With enough bars but constant opens or
/// volumes the correlation is undefined, so the value is NaN, not `None` (Arch 6.5).
fn alpha_006(bars: &[AdjBar]) -> Option<f64> {
    if bars.len() < ALPHA_006_DAYS {
        return None;
    }
    let open: Vec<f64> = bars.iter().map(|b| b.open).collect();
    let volume: Vec<f64> = bars.iter().map(|b| b.volume).collect();
    let corr = correlation(&open, &volume, ALPHA_006_DAYS).unwrap_or(f64::NAN);
    Some(-corr)
}

/// `d = delta(close, 1)`; `d` when `0 < ts_min(d, 5)`, else `d` when `ts_max(d, 5) < 0`, else
/// `-d` (S149-F026).
fn alpha_009(bars: &[AdjBar]) -> Option<f64> {
    let changes: Vec<f64> = bars
        .iter()
        .zip(bars.iter().skip(1))
        .map(|(before, after)| after.close - before.close)
        .collect();
    let last = changes.last().copied()?;
    let least = ts_min(&changes, ALPHA_009_DAYS)?;
    let greatest = ts_max(&changes, ALPHA_009_DAYS)?;
    if 0.0 < least || greatest < 0.0 {
        Some(last)
    } else {
        Some(-last)
    }
}

/// `sign(delta(volume, 1)) * (-1 * delta(close, 1))` (S149-F029).
fn alpha_012(bars: &[AdjBar]) -> Option<f64> {
    let volume: Vec<f64> = bars.iter().map(|b| b.volume).collect();
    let close: Vec<f64> = bars.iter().map(|b| b.close).collect();
    let volume_change = delta(&volume, 1)?;
    let close_change = delta(&close, 1)?;
    Some(sign(volume_change) * -close_change)
}

/// `-1 * delta(high, 2)` when `sum(high, 20) / 20 < high`, else 0 (S149-F040).
fn alpha_023(bars: &[AdjBar]) -> Option<f64> {
    let high: Vec<f64> = bars.iter().map(|b| b.high).collect();
    let days = f64::from(u32::try_from(ALPHA_023_MEAN_DAYS).ok()?);
    let mean = sum(&high, ALPHA_023_MEAN_DAYS)? / days;
    let change = delta(&high, ALPHA_023_DELTA_DAYS)?;
    let last = high.last().copied()?;
    if mean < last {
        Some(-change)
    } else {
        Some(0.0)
    }
}

/// `(close - open) / ((high - low) + 0.001)` (S149-F118).
fn alpha_101(bars: &[AdjBar]) -> Option<f64> {
    let bar = bars.last()?;
    Some((bar.close - bar.open) / ((bar.high - bar.low) + ALPHA_101_RANGE_OFFSET))
}
