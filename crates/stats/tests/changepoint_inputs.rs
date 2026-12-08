use pt_stats::changepoint::{bocpd, BocpdParams};
use pt_stats::error::StatsError;

/// R-833: tolerance for `p_run_under_5` at `lambda = 1` (stated).
const TOL_P_UNDER_5: f64 = 1e-12;

fn params() -> BocpdParams {
    BocpdParams {
        lambda: 250.0,
        a: 1.0,
        b: 0.0001,
        tail_mass: 0.0001,
    }
}

fn alternating(count: usize, amp: f64) -> Vec<f64> {
    (0..count)
        .map(|i| if i % 2 == 0 { amp } else { -amp })
        .collect()
}

/// The 200 returns of R-830.
fn base() -> Vec<f64> {
    alternating(200, 0.01)
}

/// The 210 returns of R-831.
fn shifted() -> Vec<f64> {
    let mut r = base();
    r.extend(alternating(10, 0.05));
    r
}

fn assert_out_of_domain(
    r: Result<pt_stats::changepoint::RunLengthSummary, StatsError>,
    what: &str,
) {
    assert!(
        matches!(r, Err(StatsError::OutOfDomain(_))),
        "{what}: got {r:?}"
    );
}

// R-833, D-152: an empty slice is refused.
#[test]
fn empty_returns_are_too_few_observations() {
    let r = bocpd(&[], &params());
    assert!(matches!(r, Err(StatsError::TooFewObservations)), "{r:?}");
}

// R-833, D-179: a NaN or infinite return is refused.
#[test]
fn non_finite_return_is_out_of_domain() {
    for (bad, name) in [
        (f64::NAN, "NaN"),
        (f64::INFINITY, "+inf"),
        (f64::NEG_INFINITY, "-inf"),
    ] {
        let mut r = base();
        r[137] = bad;
        assert_out_of_domain(bocpd(&r, &params()), name);
    }
}

// R-833, D-179: each parameter outside its domain is refused, the others as in R-830.
#[test]
fn parameter_outside_domain_is_out_of_domain() {
    let r = base();
    for v in [0.0, 0.5, f64::NAN, f64::INFINITY] {
        let p = BocpdParams {
            lambda: v,
            ..params()
        };
        assert_out_of_domain(bocpd(&r, &p), &format!("lambda {v}"));
    }
    for v in [0.0, f64::NAN] {
        let p = BocpdParams { a: v, ..params() };
        assert_out_of_domain(bocpd(&r, &p), &format!("a {v}"));
        let p = BocpdParams { b: v, ..params() };
        assert_out_of_domain(bocpd(&r, &p), &format!("b {v}"));
    }
    for v in [1.0, -0.1, f64::NAN] {
        let p = BocpdParams {
            tail_mass: v,
            ..params()
        };
        assert_out_of_domain(bocpd(&r, &p), &format!("tail_mass {v}"));
    }
}

// R-833: lambda = 1 is accepted; the hazard is 1, so the run length is always 0.
#[test]
fn lambda_one_is_accepted_and_resets_every_step() {
    let p = BocpdParams {
        lambda: 1.0,
        ..params()
    };
    let s = bocpd(&shifted(), &p).unwrap();
    assert_eq!(s.n, 210);
    assert_eq!(s.map_run_length, 0);
    assert!((s.p_run_under_5 - 1.0).abs() <= TOL_P_UNDER_5, "{s:?}");
}

// R-833: tail_mass = 0.9999 is accepted.
#[test]
fn tail_mass_just_under_one_is_accepted() {
    let p = BocpdParams {
        tail_mass: 0.9999,
        ..params()
    };
    let s = bocpd(&shifted(), &p).unwrap();
    assert!(s.p_run_under_5 <= 1.0, "{s:?}");
}

// R-833: a slice of zeros is accepted.
#[test]
fn fifty_zeros_are_accepted() {
    let s = bocpd(&[0.0; 50], &params()).unwrap();
    assert_eq!(s.n, 50);
    assert_eq!(s.map_run_length, 50);
}

// R-833 (review of M23): a return whose square overflows makes every predictive density 0,
// so no finite summary exists; it is refused rather than returned as NaN.
#[test]
fn return_whose_square_overflows_is_out_of_domain() {
    assert_out_of_domain(bocpd(&[0.01, 1e155], &params()), "return 1e155");
}

// R-833 (review of M23): a subnormal b overflows x^2 / (2 chi) at the first return;
// it is refused rather than returned as NaN.
#[test]
fn subnormal_b_is_out_of_domain() {
    let p = BocpdParams {
        b: 1e-320,
        ..params()
    };
    assert_out_of_domain(bocpd(&base(), &p), "b 1e-320");
}
