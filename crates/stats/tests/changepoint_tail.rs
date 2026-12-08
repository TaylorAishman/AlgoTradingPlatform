use pt_stats::changepoint::{bocpd, BocpdParams};

/// R-832: tolerance for `expected_run_length` at `tail_mass = 0` (stated).
const TOL_EXPECTED_EXACT: f64 = 1e-4;
/// R-832: tolerance for `p_run_under_5` and `predictive_vol` between the two tail masses (stated).
const TOL_PRUNED_P5_VOL: f64 = 1e-3;
/// R-832: tolerance for `expected_run_length` between the two tail masses (stated).
const TOL_PRUNED_EXPECTED: f64 = 1e-2;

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

/// The 210 returns of R-831.
fn shifted() -> Vec<f64> {
    let mut r = alternating(200, 0.01);
    r.extend(alternating(10, 0.05));
    r
}

// R-832, S143-C01, D-180: without pruning the summary is the exact posterior.
#[test]
fn zero_tail_mass_gives_exact_posterior_summary() {
    let s = bocpd(&shifted(), &params(0.0)).unwrap();
    assert_eq!(s.n, 210);
    assert_eq!(s.map_run_length, 10);
    assert!(
        (s.expected_run_length - 10.49371).abs() <= TOL_EXPECTED_EXACT,
        "{s:?}"
    );
}

// R-832, S143-R25, S143-C01, D-179, D-180: pruning 1e-4 of tail mass barely moves the summary.
#[test]
fn small_tail_mass_stays_close_to_unpruned_summary() {
    let exact = bocpd(&shifted(), &params(0.0)).unwrap();
    let pruned = bocpd(&shifted(), &params(0.0001)).unwrap();
    assert_eq!(pruned.n, exact.n);
    assert_eq!(pruned.map_run_length, exact.map_run_length);
    assert!(
        (pruned.p_run_under_5 - exact.p_run_under_5).abs() <= TOL_PRUNED_P5_VOL,
        "{pruned:?} {exact:?}"
    );
    assert!(
        (pruned.predictive_vol - exact.predictive_vol).abs() <= TOL_PRUNED_P5_VOL,
        "{pruned:?} {exact:?}"
    );
    assert!(
        (pruned.expected_run_length - exact.expected_run_length).abs() <= TOL_PRUNED_EXPECTED,
        "{pruned:?} {exact:?}"
    );
}

// R-832: a large tail mass still returns a valid summary.
#[test]
fn large_tail_mass_returns_valid_summary() {
    let s = bocpd(&shifted(), &params(0.5)).unwrap();
    assert_eq!(s.n, 210);
    assert!((0.0..=1.0).contains(&s.p_run_under_5), "{s:?}");
}
