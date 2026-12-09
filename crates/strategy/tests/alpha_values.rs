//! R-816: the raw values of the five alpha101 formulas (S149-F023, S149-F026, S149-F029, S149-F040, S149-F118, S149-D10, S149-I03, D-148).

use chrono::NaiveDate;
use pt_core::view::AdjBar;
use pt_strategy::alphas::alpha_value;

/// ST-28: the expected values are small integers or one division of integers; 1e-12 is the tightest sensible bound.
const TOL: f64 = 1e-12;

fn bar(i: usize, open: f64, high: f64, low: f64, close: f64, volume: f64) -> AdjBar {
    AdjBar {
        date: NaiveDate::from_ymd_opt(2024, 1, 1).unwrap() + chrono::Days::new(i as u64),
        open,
        high,
        low,
        close,
        volume,
    }
}

fn from_opens_volumes(opens: &[f64], volumes: &[f64]) -> Vec<AdjBar> {
    opens
        .iter()
        .zip(volumes)
        .enumerate()
        .map(|(i, (&o, &v))| bar(i, o, o, o, o, v))
        .collect()
}

fn from_closes(closes: &[f64]) -> Vec<AdjBar> {
    closes
        .iter()
        .enumerate()
        .map(|(i, &c)| bar(i, c, c, c, c, 1.0))
        .collect()
}

fn from_highs(highs: &[f64]) -> Vec<AdjBar> {
    highs
        .iter()
        .enumerate()
        .map(|(i, &h)| bar(i, h, h, h, h, 1.0))
        .collect()
}

fn from_closes_volumes(closes: &[f64], volumes: &[f64]) -> Vec<AdjBar> {
    closes
        .iter()
        .zip(volumes)
        .enumerate()
        .map(|(i, (&c, &v))| bar(i, c, c, c, c, v))
        .collect()
}

fn close(actual: Option<f64>, expected: f64) {
    let a = actual.expect("a value");
    assert!((a - expected).abs() <= TOL, "{a} != {expected}");
}

#[test]
fn alpha_006_is_minus_the_ten_day_open_volume_correlation() {
    let opens: Vec<f64> = (1..=10).map(f64::from).collect();
    let volumes: Vec<f64> = (1..=10).rev().map(f64::from).collect();
    let bars = from_opens_volumes(&opens, &volumes);
    close(alpha_value("006", &bars), 1.0);
}

#[test]
fn alpha_006_with_nine_bars_is_none() {
    let opens: Vec<f64> = (1..=9).map(f64::from).collect();
    let volumes: Vec<f64> = (1..=9).rev().map(f64::from).collect();
    assert_eq!(
        alpha_value("006", &from_opens_volumes(&opens, &volumes)),
        None
    );
}

#[test]
fn alpha_006_with_ten_bars_of_constant_volume_is_some_and_not_finite() {
    let opens: Vec<f64> = (1..=10).map(f64::from).collect();
    let volumes = [100.0; 10];
    let value = alpha_value("006", &from_opens_volumes(&opens, &volumes));
    let v = value.expect("ten bars give a value");
    assert!(!v.is_finite(), "{v}");
}

#[test]
fn alpha_009_keeps_the_change_when_the_last_five_changes_are_all_up() {
    close(
        alpha_value("009", &from_closes(&[1.0, 2.0, 3.0, 4.0, 5.0, 6.0])),
        1.0,
    );
}

#[test]
fn alpha_009_keeps_the_change_when_the_last_five_changes_are_all_down() {
    close(
        alpha_value("009", &from_closes(&[6.0, 5.0, 4.0, 3.0, 2.0, 1.0])),
        -1.0,
    );
}

#[test]
fn alpha_009_reverses_the_change_when_the_last_five_changes_mix() {
    close(
        alpha_value("009", &from_closes(&[1.0, 2.0, 3.0, 4.0, 3.0, 4.0])),
        -1.0,
    );
}

#[test]
fn alpha_009_with_five_bars_is_none() {
    assert_eq!(
        alpha_value("009", &from_closes(&[1.0, 2.0, 3.0, 4.0, 5.0])),
        None
    );
}

#[test]
fn alpha_012_is_the_volume_change_sign_times_minus_the_close_change() {
    let bars = from_closes_volumes(&[10.0, 10.5], &[100.0, 150.0]);
    close(alpha_value("012", &bars), -0.5);
}

#[test]
fn alpha_012_with_equal_volumes_is_zero() {
    let bars = from_closes_volumes(&[10.0, 10.5], &[100.0, 100.0]);
    close(alpha_value("012", &bars), 0.0);
}

#[test]
fn alpha_012_with_one_bar_is_none() {
    assert_eq!(
        alpha_value("012", &from_closes_volumes(&[10.0], &[100.0])),
        None
    );
}

#[test]
fn alpha_023_is_minus_the_two_day_high_change_when_high_is_above_its_mean() {
    let mut highs = vec![10.0; 19];
    highs.push(11.0);
    close(alpha_value("023", &from_highs(&highs)), -1.0);
}

#[test]
fn alpha_023_with_twenty_equal_highs_is_zero() {
    close(alpha_value("023", &from_highs(&[10.0; 20])), 0.0);
}

#[test]
fn alpha_023_with_falling_highs_below_their_mean_is_zero() {
    // Highs 30, 29, ..., 11: the last high is below its 20-day mean and the 2-day change is -2.
    let highs: Vec<f64> = (0..20).map(|i| 30.0 - f64::from(i)).collect();
    close(alpha_value("023", &from_highs(&highs)), 0.0);
}

#[test]
fn alpha_023_with_nineteen_bars_is_none() {
    assert_eq!(alpha_value("023", &from_highs(&[10.0; 19])), None);
}

#[test]
fn alpha_101_is_close_minus_open_over_range_plus_a_thousandth() {
    let bars = [bar(0, 10.0, 12.0, 9.0, 11.0, 1.0)];
    close(alpha_value("101", &bars), 0.3332222592469177);
}

#[test]
fn alpha_101_with_no_bars_is_none() {
    assert_eq!(alpha_value("101", &[]), None);
}

#[test]
fn an_unknown_id_is_none() {
    let bars = from_closes(&[1.0, 2.0, 3.0, 4.0, 5.0, 6.0]);
    assert_eq!(alpha_value("999", &bars), None);
}
