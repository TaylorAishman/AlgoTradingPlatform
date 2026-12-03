//! Properties of the statistics (R-616), through `common::prop::runner()`. The PBO
//! partition count of 4 gives C(4, 2) = 6 combinations, hence 6 logits (card item S1-R29).

mod common;

use std::cell::Cell;

use proptest::prelude::*;
use pt_stats::normal::{norm_cdf, norm_inv_cdf};
use pt_stats::pbo::pbo_cscv;
use pt_stats::perf::max_drawdown;

/// R-616: the inverse returns x within this tolerance (the requirement's 1e-6).
const INV_CDF_TOL: f64 = 1e-6;

// R-616: norm_cdf stays in [0, 1] for finite x in [-8, 8].
#[test]
fn norm_cdf_stays_between_zero_and_one() {
    common::prop::runner()
        .run(&(-8.0f64..=8.0), |x| {
            let p = norm_cdf(x);
            prop_assert!((0.0..=1.0).contains(&p), "norm_cdf({}) = {}", x, p);
            Ok(())
        })
        .unwrap();
}

// R-616: norm_cdf is non-decreasing.
#[test]
fn norm_cdf_is_non_decreasing() {
    common::prop::runner()
        .run(&(-8.0f64..=8.0, -8.0f64..=8.0), |(a, b)| {
            let (lo, hi) = if a <= b { (a, b) } else { (b, a) };
            prop_assert!(
                norm_cdf(lo) <= norm_cdf(hi),
                "norm_cdf({}) > norm_cdf({})",
                lo,
                hi
            );
            Ok(())
        })
        .unwrap();
}

// R-616: for |x| <= 5 the inverse returns x within 1e-6 (the requirement's tolerance).
#[test]
fn norm_inv_cdf_inverts_norm_cdf_within_one_millionth() {
    common::prop::runner()
        .run(&(-5.0f64..=5.0), |x| {
            let back = norm_inv_cdf(norm_cdf(x));
            prop_assert!(back.is_ok(), "norm_inv_cdf(norm_cdf({})) = {:?}", x, back);
            let back = back.unwrap_or(f64::NAN);
            prop_assert!(
                (back - x).abs() <= INV_CDF_TOL,
                "x {} came back as {}",
                x,
                back
            );
            Ok(())
        })
        .unwrap();
}

fn matrix() -> impl Strategy<Value = Vec<Vec<f64>>> {
    (2usize..=5).prop_flat_map(|cols| {
        prop::collection::vec(prop::collection::vec(-0.1f64..=0.1, cols), 16..=64)
    })
}

// R-616: pbo_cscv is Ok with 0 <= pbo <= 1 and 6 logits, or Err; at least one case is Ok.
#[test]
fn pbo_is_a_probability_with_six_logits_or_an_error() {
    let oks = Cell::new(0u32);
    common::prop::runner()
        .run(&matrix(), |m| {
            if let Ok(r) = pbo_cscv(&m, 4) {
                oks.set(oks.get() + 1);
                prop_assert!((0.0..=1.0).contains(&r.pbo), "pbo {}", r.pbo);
                prop_assert_eq!(r.logits.len(), 6);
            }
            Ok(())
        })
        .unwrap();
    assert!(oks.get() > 0, "every case returned Err");
}

// R-616: max_drawdown of a positive equity series is in [0, 1].
#[test]
fn max_drawdown_of_positive_equity_is_a_fraction() {
    common::prop::runner()
        .run(&prop::collection::vec(0.01f64..=1.0e6, 1..=100), |e| {
            let d = max_drawdown(&e);
            prop_assert!((0.0..=1.0).contains(&d), "drawdown {}", d);
            Ok(())
        })
        .unwrap();
}
