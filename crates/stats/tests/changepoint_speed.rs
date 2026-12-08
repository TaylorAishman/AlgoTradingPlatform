use std::time::{Duration, Instant};

use pt_stats::changepoint::{bocpd, BocpdParams};

/// Deterministic pseudo-random returns (linear congruential generator), about +-2%.
fn seeded(count: usize) -> Vec<f64> {
    let mut state: u64 = 0x2545_F491_4F6C_DD1D;
    (0..count)
        .map(|_| {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            ((state >> 11) as f64 / (1u64 << 53) as f64 - 0.5) * 0.04
        })
        .collect()
}

// R-870, Arch 8.3: `bocpd` on 2,520 returns returns in under 1 s.
#[test]
#[ignore = "T3: wall clock"]
fn bocpd_on_2520_returns_finishes_in_one_second() {
    let returns = seeded(2520);
    let p = BocpdParams {
        lambda: 250.0,
        a: 1.0,
        b: 0.0001,
        tail_mass: 1e-4,
    };
    let start = Instant::now();
    let s = bocpd(&returns, &p).expect("returns are valid");
    let elapsed = start.elapsed();
    assert_eq!(s.n, 2520);
    assert!(s.expected_run_length.is_finite());
    assert!(s.predictive_vol.is_finite());
    assert!(
        elapsed < Duration::from_secs(1),
        "took {elapsed:?}, limit 1s"
    );
}
