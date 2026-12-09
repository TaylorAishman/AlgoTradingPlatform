//! R-815: the alpha operators (S149-D17, S149-D19, S149-D20, S149-D23, S149-D28, S149-D29, S149-D35, S149-I02, D-148).

use pt_strategy::alpha_ops::{correlation, delay, delta, returns, sign, sum, ts_max, ts_min};

/// ST-28: the expected values are small integers or one division of integers; 1e-12 is the tightest sensible bound.
const TOL: f64 = 1e-12;

const X: [f64; 5] = [1.0, 2.0, 4.0, 7.0, 11.0];

fn close(actual: Option<f64>, expected: f64) {
    let a = actual.expect("a value");
    assert!((a - expected).abs() <= TOL, "{a} != {expected}");
}

#[test]
fn delay_returns_the_value_d_steps_before_the_last() {
    close(delay(&X, 1), 7.0);
    close(delay(&X, 4), 1.0);
}

#[test]
fn delay_longer_than_the_series_is_none() {
    assert_eq!(delay(&X, 5), None);
}

#[test]
fn delta_is_last_minus_delayed() {
    close(delta(&X, 1), 4.0);
    close(delta(&X, 2), 7.0);
    close(delta(&X, 4), 10.0);
    assert_eq!(delta(&X, 5), None);
}

#[test]
fn sum_adds_the_last_d_values() {
    close(sum(&X, 3), 22.0);
    close(sum(&X, 5), 25.0);
    assert_eq!(sum(&X, 6), None);
}

#[test]
fn ts_min_and_ts_max_cover_the_last_d_values() {
    close(ts_min(&X, 3), 4.0);
    close(ts_max(&X, 2), 11.0);
    close(ts_min(&X, 5), 1.0);
    assert_eq!(ts_min(&X, 6), None);
    assert_eq!(ts_max(&X, 6), None);
}

#[test]
fn correlation_of_proportional_series_is_one() {
    close(correlation(&[1.0, 2.0, 3.0], &[2.0, 4.0, 6.0], 3), 1.0);
}

#[test]
fn correlation_of_opposite_series_is_minus_one() {
    close(correlation(&[1.0, 2.0, 3.0], &[6.0, 4.0, 2.0], 3), -1.0);
}

#[test]
fn correlation_of_a_constant_series_is_none() {
    assert_eq!(correlation(&[3.0, 3.0, 3.0], &[2.0, 4.0, 6.0], 3), None);
    assert_eq!(correlation(&[1.0, 2.0, 3.0], &[5.0, 5.0, 5.0], 3), None);
}

#[test]
fn correlation_window_longer_than_the_series_is_none() {
    assert_eq!(correlation(&[1.0, 2.0, 3.0], &[2.0, 4.0, 6.0], 4), None);
}

#[test]
fn correlation_uses_only_the_window_ending_at_the_last_value() {
    // The last three of x are 1, 2, 3 and of y 2, 4, 6; the earlier values would break the fit.
    close(
        correlation(&[9.0, 1.0, 2.0, 3.0], &[-5.0, 2.0, 4.0, 6.0], 3),
        1.0,
    );
}

#[test]
fn sign_is_minus_one_zero_or_one() {
    close(Some(sign(0.0)), 0.0);
    close(Some(sign(2.5)), 1.0);
    close(Some(sign(-3.0)), -1.0);
}

#[test]
fn returns_of_two_closes_is_the_relative_change() {
    close(returns(&[100.0, 110.0]), 0.1);
}
