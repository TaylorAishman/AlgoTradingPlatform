//! R-935: `alpha_value` accepts only the bare formula number, reads only the last bars it needs,
//! and compares strictly in `009` (D-226, S149-F023, S149-F026, S149-F029, S149-F040, S149-F118).

use chrono::{Days, NaiveDate};
use pt_core::view::AdjBar;
use pt_strategy::alphas::alpha_value;

/// R-935: results compare within 1e-9.
const TOL: f64 = 1e-9;

fn bar(i: u64, open: f64, high: f64, low: f64, close: f64, volume: f64) -> AdjBar {
    AdjBar {
        date: NaiveDate::from_ymd_opt(2024, 1, 1).unwrap() + Days::new(i),
        open,
        high,
        low,
        close,
        volume,
    }
}

/// Bars whose prices all equal the stated price, with the stated volumes.
fn flat(prices: &[f64], volumes: &[f64]) -> Vec<AdjBar> {
    (0u64..)
        .zip(prices.iter().zip(volumes))
        .map(|(i, (&p, &v))| bar(i, p, p, p, p, v))
        .collect()
}

fn ramp(from: i32, to: i32) -> Vec<f64> {
    (from..=to).map(f64::from).collect()
}

fn near(actual: Option<f64>, expected: f64) {
    let a = actual.expect("a value");
    assert!((a - expected).abs() <= TOL, "{a} != {expected}");
}

fn case_006_bars() -> Vec<AdjBar> {
    let volumes: Vec<f64> = (1..=10).rev().map(f64::from).collect();
    flat(&ramp(1, 10), &volumes)
}

#[test]
fn alpha_value_accepts_only_the_bare_formula_number() {
    let bars = case_006_bars();
    near(alpha_value("006", &bars), 1.0);
    for id in ["alpha101-006-v1", "6", "0006", "006 ", ""] {
        assert_eq!(alpha_value(id, &bars), None, "id {id:?}");
    }
}

#[test]
fn alpha_006_with_constant_opens_is_some_and_not_finite() {
    let bars = flat(&[5.0; 10], &ramp(1, 10));
    let v = alpha_value("006", &bars).expect("Some for enough bars");
    assert!(!v.is_finite(), "{v}");
}

#[test]
fn alpha_006_ignores_bars_before_its_ten() {
    let mut prices = vec![100.0];
    prices.extend(ramp(1, 10));
    let mut volumes = vec![100.0];
    volumes.extend((1..=10).rev().map(f64::from));
    near(alpha_value("006", &flat(&prices, &volumes)), 1.0);
}

#[test]
fn alpha_009_ignores_bars_before_its_six() {
    let closes = [9.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
    near(alpha_value("009", &flat(&closes, &[1.0; 7])), 1.0);
}

#[test]
fn alpha_012_ignores_bars_before_its_two() {
    let bars = flat(&[7.0, 10.0, 10.5], &[900.0, 100.0, 150.0]);
    near(alpha_value("012", &bars), -0.5);
}

#[test]
fn alpha_023_ignores_bars_before_its_twenty() {
    let mut highs = vec![1000.0];
    highs.extend([10.0; 19]);
    highs.push(11.0);
    near(alpha_value("023", &flat(&highs, &[1.0; 21])), -1.0);
}

#[test]
fn alpha_101_reads_only_the_last_bar() {
    let bars = vec![
        bar(0, 1.0, 50.0, 1.0, 40.0, 1.0),
        bar(1, 10.0, 12.0, 9.0, 11.0, 1.0),
    ];
    near(alpha_value("101", &bars), 0.3332222592469177);
}

#[test]
fn alpha_009_with_least_change_zero_is_not_positive_so_negates() {
    let closes = [1.0, 2.0, 3.0, 4.0, 4.0, 5.0];
    near(alpha_value("009", &flat(&closes, &[1.0; 6])), -1.0);
}

#[test]
fn alpha_009_with_greatest_change_zero_is_not_negative_so_negates() {
    let closes = [5.0, 4.0, 3.0, 2.0, 2.0, 1.0];
    near(alpha_value("009", &flat(&closes, &[1.0; 6])), 1.0);
}

#[test]
fn alpha_012_with_falling_volume_and_rising_close_is_positive() {
    let bars = flat(&[10.0, 10.5], &[150.0, 100.0]);
    near(alpha_value("012", &bars), 0.5);
}

#[test]
fn alpha_101_with_high_equal_to_low_divides_by_the_offset() {
    let bars = vec![bar(0, 10.0, 10.0, 10.0, 11.0, 1.0)];
    near(alpha_value("101", &bars), 1000.0);
}
