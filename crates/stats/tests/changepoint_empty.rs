use pt_stats::changepoint::{bocpd, BocpdParams};
use pt_stats::error::StatsError;

fn in_domain() -> BocpdParams {
    BocpdParams {
        lambda: 0.0,
        a: 1.0,
        b: 0.0001,
        tail_mass: 0.0001,
    }
}

fn all_broken() -> BocpdParams {
    BocpdParams {
        lambda: 0.0,
        a: -1.0,
        b: f64::NAN,
        tail_mass: 2.0,
    }
}

// R-903, D-193: an empty slice returns TooFewObservations with a broken lambda.
#[test]
fn empty_slice_with_lambda_zero_is_too_few_observations() {
    assert_eq!(
        bocpd(&[], &in_domain()),
        Err(StatsError::TooFewObservations)
    );
}

// R-903, D-193: an empty slice wins over every broken parameter.
#[test]
fn empty_slice_with_every_parameter_broken_is_too_few_observations() {
    assert_eq!(
        bocpd(&[], &all_broken()),
        Err(StatsError::TooFewObservations)
    );
}

// R-903: with broken parameters a finite one-element slice is out of domain.
#[test]
fn one_finite_return_with_every_parameter_broken_is_out_of_domain() {
    assert!(matches!(
        bocpd(&[0.01], &all_broken()),
        Err(StatsError::OutOfDomain(_))
    ));
}

// R-903: with broken parameters a NaN return is out of domain.
#[test]
fn nan_return_with_every_parameter_broken_is_out_of_domain() {
    assert!(matches!(
        bocpd(&[f64::NAN], &all_broken()),
        Err(StatsError::OutOfDomain(_))
    ));
}
