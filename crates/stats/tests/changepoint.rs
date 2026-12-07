use pt_stats::changepoint::{bocpd, BocpdParams};

/// Tolerance of R-830 and R-831 for `expected_run_length` (stated in the acceptance checks).
const TOL_EXPECTED: f64 = 1e-4;
/// Tolerance of R-830 for `p_run_under_5` (stated in the acceptance check).
const TOL_P5: f64 = 1e-6;
/// Tolerance of R-830 for the single-return `expected_run_length` 0.996 (set by the caller).
const TOL_SINGLE: f64 = 1e-9;
/// Tolerance for results that must be identical up to rounding (ST-28).
const TOL_TIGHT: f64 = 1e-12;

fn params(tail_mass: f64) -> BocpdParams {
    BocpdParams {
        lambda: 250.0,
        a: 1.0,
        b: 0.0001,
        tail_mass,
    }
}

fn alternating(count: usize, amp: f64) -> Vec<f64> {
    (0..count)
        .map(|i| if i % 2 == 0 { amp } else { -amp })
        .collect()
}

fn base200() -> Vec<f64> {
    alternating(200, 0.01)
}

fn shifted() -> Vec<f64> {
    let mut r = base200();
    r.extend(alternating(10, 0.05));
    r
}

fn close(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol
}

// R-830, S143-C05, S143-F04, S143-F06: 200 returns of 0.01 * (-1)^i.
#[test]
fn stable_series_has_full_run_and_known_summary() {
    let s = bocpd(&base200(), &params(0.0001)).unwrap();
    assert_eq!(s.n, 200);
    assert_eq!(s.map_run_length, 200);
    assert!(
        close(s.expected_run_length, 179.79008, TOL_EXPECTED),
        "{s:?}"
    );
    assert!(close(s.p_run_under_5, 0.0145471, TOL_P5), "{s:?}");
}

// R-830, S143-F15, S143-F16: one return gives run length 1 and expected 0.996 (= 1 - 1/250).
#[test]
fn single_return_has_run_length_one() {
    let s = bocpd(&[0.01], &params(0.0001)).unwrap();
    assert_eq!(s.n, 1);
    assert_eq!(s.map_run_length, 1);
    assert!(close(s.expected_run_length, 0.996, TOL_SINGLE), "{s:?}");
}

// R-831, S143-F20: a variance jump shortens the run.
#[test]
fn variance_change_shortens_the_run() {
    let s = bocpd(&shifted(), &params(0.0001)).unwrap();
    assert_eq!(s.map_run_length, 10);
    assert!(
        close(s.expected_run_length, 10.49256, TOL_EXPECTED),
        "{s:?}"
    );
}

// R-831: predictive_vol is finite and larger than that of the 200 returns alone.
#[test]
fn variance_change_raises_predictive_vol() {
    let before = bocpd(&base200(), &params(0.0001)).unwrap();
    let after = bocpd(&shifted(), &params(0.0001)).unwrap();
    assert!(before.predictive_vol.is_finite(), "{before:?}");
    assert!(after.predictive_vol.is_finite(), "{after:?}");
    assert!(
        after.predictive_vol > before.predictive_vol,
        "{before:?} {after:?}"
    );
}

// R-831, S143-X01: causal; later returns do not change the summary of a prefix.
#[test]
fn prefix_summary_ignores_later_returns() {
    let full = shifted();
    let alone = bocpd(&base200(), &params(0.0001)).unwrap();
    let prefix = bocpd(&full[..200], &params(0.0001)).unwrap();
    assert_eq!(alone.n, prefix.n);
    assert_eq!(alone.map_run_length, prefix.map_run_length);
    assert!(close(alone.p_run_under_5, prefix.p_run_under_5, TOL_TIGHT));
    assert!(close(
        alone.expected_run_length,
        prefix.expected_run_length,
        TOL_TIGHT
    ));
    assert!(close(
        alone.predictive_vol,
        prefix.predictive_vol,
        TOL_TIGHT
    ));
}
