//! R-934: the alpha operators at the edges, pinned as built (D-225; S149-D17, S149-D19, S149-D20,
//! S149-D23, S149-D28, S149-D29, S149-D35, S149-I02).

use pt_strategy::alpha_ops::{correlation, delay, delta, returns, sign, sum, ts_max, ts_min};

/// R-934: finite results compare within 1e-9.
const TOL: f64 = 1e-9;

const X: [f64; 5] = [1.0, 2.0, 4.0, 7.0, 11.0];

fn close(actual: Option<f64>, expected: f64) {
    let a = actual.expect("a value");
    assert!((a - expected).abs() <= TOL, "{a} != {expected}");
}

fn is_nan(actual: Option<f64>) {
    let a = actual.expect("a value");
    assert!(a.is_nan(), "{a} is not NaN");
}

#[test]
fn delay_of_zero_is_the_last_value() {
    close(delay(&X, 0), 11.0);
}

#[test]
fn delay_past_the_series_or_of_an_empty_series_is_none() {
    assert_eq!(delay(&X, 6), None);
    assert_eq!(delay(&[], 0), None);
    assert_eq!(delay(&[], 1), None);
}

#[test]
fn delta_of_zero_is_zero() {
    close(delta(&X, 0), 0.0);
    close(delta(&[5.0], 0), 0.0);
}

#[test]
fn delta_past_the_series_or_of_an_empty_series_is_none() {
    assert_eq!(delta(&X, 6), None);
    assert_eq!(delta(&[], 0), None);
}

#[test]
fn a_window_of_zero_is_none() {
    assert_eq!(sum(&X, 0), None);
    assert_eq!(ts_min(&X, 0), None);
    assert_eq!(ts_max(&X, 0), None);
    assert_eq!(correlation(&X, &X, 0), None);
}

#[test]
fn an_empty_series_gives_none() {
    assert_eq!(sum(&[], 1), None);
    assert_eq!(ts_min(&[], 1), None);
    assert_eq!(ts_max(&[], 1), None);
}

#[test]
fn sum_of_one_is_the_last_value() {
    close(sum(&X, 1), 11.0);
}

#[test]
fn correlation_of_a_window_of_one_is_none_and_of_two_is_one() {
    assert_eq!(correlation(&[1.0, 2.0, 3.0], &[2.0, 4.0, 6.0], 1), None);
    close(correlation(&[1.0, 2.0, 3.0], &[2.0, 4.0, 6.0], 2), 1.0);
}

#[test]
fn correlation_reads_the_last_d_of_a_longer_series() {
    close(
        correlation(&[1.0, 2.0, 3.0], &[9.0, 9.0, 2.0, 4.0, 6.0], 3),
        1.0,
    );
}

#[test]
fn correlation_with_a_series_shorter_than_the_window_is_none() {
    assert_eq!(correlation(&[1.0, 2.0, 3.0], &[4.0, 6.0], 3), None);
}

#[test]
fn a_constant_window_has_a_sum_min_and_max() {
    let c = [3.0, 3.0, 3.0];
    close(sum(&c, 3), 9.0);
    close(ts_min(&c, 3), 3.0);
    close(ts_max(&c, 3), 3.0);
}

#[test]
fn returns_needs_two_closes() {
    assert_eq!(returns(&[]), None);
    assert_eq!(returns(&[100.0]), None);
}

#[test]
fn returns_uses_the_last_two_closes() {
    close(returns(&[50.0, 100.0, 110.0]), 0.1);
}

#[test]
fn returns_over_a_zero_close_is_infinite_or_nan() {
    let up = returns(&[0.0, 1.0]).expect("a value");
    assert!(up.is_infinite() && up > 0.0, "{up}");
    let down = returns(&[0.0, -1.0]).expect("a value");
    assert!(down.is_infinite() && down < 0.0, "{down}");
    is_nan(returns(&[0.0, 0.0]));
}

#[test]
fn ts_min_and_ts_max_skip_a_nan_among_numbers() {
    close(ts_min(&[1.0, f64::NAN, 3.0], 3), 1.0);
    close(ts_max(&[1.0, f64::NAN, 3.0], 3), 3.0);
}

#[test]
fn ts_min_and_ts_max_of_all_nan_are_nan() {
    is_nan(ts_min(&[f64::NAN, f64::NAN], 2));
    is_nan(ts_max(&[f64::NAN, f64::NAN], 2));
}

#[test]
fn sum_delta_and_delay_carry_a_nan() {
    is_nan(sum(&[1.0, f64::NAN], 2));
    is_nan(delta(&[f64::NAN, 1.0], 1));
    is_nan(delay(&[f64::NAN, 1.0], 1));
}

#[test]
fn correlation_with_a_nan_is_none() {
    assert_eq!(
        correlation(&[1.0, f64::NAN, 3.0], &[2.0, 4.0, 6.0], 3),
        None
    );
}

#[test]
fn sign_of_nan_is_nan_and_of_zeros_and_infinities_is_exact() {
    assert!(sign(f64::NAN).is_nan());
    assert!(sign(-0.0).abs() <= TOL);
    assert!((sign(f64::INFINITY) - 1.0).abs() <= TOL);
    assert!((sign(f64::NEG_INFINITY) + 1.0).abs() <= TOL);
}
