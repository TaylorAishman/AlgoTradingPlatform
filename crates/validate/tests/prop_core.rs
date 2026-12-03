//! Properties of `pt-core` money arithmetic (R-611) and of the shared property runner
//! (R-618), through `common::prop::runner()`.

mod common;

use proptest::prelude::*;
use pt_core::error::CoreError;
use pt_core::money::{round6, Price};
use rust_decimal::Decimal;

/// A decimal of magnitude at most 10^18 with 0 to 12 places. At 11 and 12 places
/// the mantissa is also capped at the 96 bits a `Decimal` can hold (R-611 gap).
fn decimals() -> impl Strategy<Value = Decimal> {
    (any::<i128>(), 0u32..=12).prop_map(|(m, scale)| {
        let cap = 10i128.pow(18 + scale).min((1i128 << 96) - 1);
        Decimal::from_i128_with_scale(m % cap, scale)
    })
}

fn half_micro() -> Decimal {
    Decimal::new(5, 7)
}

// R-611: round6 is idempotent.
#[test]
fn round6_is_idempotent() {
    common::prop::runner()
        .run(&decimals(), |d| {
            prop_assert_eq!(round6(round6(d)), round6(d));
            Ok(())
        })
        .unwrap();
}

// R-611: round6 moves a value by at most 0.0000005.
#[test]
fn round6_moves_a_value_by_at_most_half_a_micro() {
    common::prop::runner()
        .run(&decimals(), |d| {
            prop_assert!((round6(d) - d).abs() <= half_micro());
            Ok(())
        })
        .unwrap();
}

// R-611: round6 is odd.
#[test]
fn round6_of_the_negation_is_the_negation_of_round6() {
    common::prop::runner()
        .run(&decimals(), |d| {
            prop_assert_eq!(round6(-d), -round6(d));
            Ok(())
        })
        .unwrap();
}

// R-611: a float in [0.000001, 1e9] gives a price that prints back to the same float.
#[test]
fn price_from_f64_shortest_round_trips_through_text() {
    common::prop::runner()
        .run(&(0.000001f64..=1e9f64), |x| {
            let p = Price::from_f64_shortest(x);
            prop_assert!(p.is_ok());
            let back: f64 = p.unwrap().value().to_string().parse().unwrap();
            prop_assert_eq!(back, x);
            Ok(())
        })
        .unwrap();
}

// R-611: zero and negative floats are refused.
#[test]
fn price_from_f64_shortest_refuses_non_positive_floats() {
    common::prop::runner()
        .run(&(-1e18f64..=0.0f64), |x| {
            prop_assert_eq!(
                Price::from_f64_shortest(x),
                Err(CoreError::NonPositivePrice)
            );
            Ok(())
        })
        .unwrap();
    assert_eq!(
        Price::from_f64_shortest(-0.0),
        Err(CoreError::NonPositivePrice)
    );
}

// R-611: NaN and infinities are refused.
#[test]
fn price_from_f64_shortest_refuses_nan_and_infinities() {
    for x in [f64::NAN, -f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(Price::from_f64_shortest(x), Err(CoreError::NotFinite));
    }
}

// R-618: two runners draw the same value.
#[test]
fn two_runners_draw_the_same_u64() {
    use proptest::strategy::ValueTree;
    let draw = || {
        let mut r = common::prop::runner();
        any::<u64>().new_tree(&mut r).unwrap().current()
    };
    assert_eq!(draw(), draw());
}

// R-618: 256 cases and no failure persistence.
#[test]
fn runner_runs_256_cases_and_keeps_no_failure_file() {
    let r = common::prop::runner();
    assert_eq!(r.config().cases, 256);
    assert!(r.config().failure_persistence.is_none());
    let seen = std::cell::Cell::new(0u32);
    let mut r = common::prop::runner();
    r.run(&any::<u8>(), |_| {
        seen.set(seen.get() + 1);
        Ok(())
    })
    .unwrap();
    assert_eq!(seen.get(), 256);
}

// R-618: no proptest-regressions directory under crates/.
#[test]
fn no_proptest_regressions_directory_exists_under_crates() {
    let crates = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut pending = vec![crates];
    while let Some(dir) = pending.pop() {
        for entry in std::fs::read_dir(&dir).unwrap() {
            let path = entry.unwrap().path();
            if !path.is_dir() || path.is_symlink() {
                continue;
            }
            let name = path.file_name().unwrap_or_default();
            assert!(
                name != "proptest-regressions",
                "{} is a proptest-regressions directory",
                path.display()
            );
            if name != "target" {
                pending.push(path);
            }
        }
    }
}
