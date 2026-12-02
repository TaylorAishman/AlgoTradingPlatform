use pt_stats::error::StatsError;
use pt_stats::pbo::pbo_cscv;

fn matrix(rows: usize) -> Vec<Vec<f64>> {
    (0..rows)
        .map(|i| {
            let x = (i % 7) as f64 / 100.0 - 0.03;
            vec![x, -x + 0.001 * (i % 3) as f64]
        })
        .collect()
}

// R-602: 24 partitions is C(24,12) = 2704156 combinations, above the 1,000,000 limit.
#[test]
fn twenty_four_partitions_are_refused_naming_the_count() {
    match pbo_cscv(&matrix(48), 24) {
        Err(StatsError::OutOfDomain(msg)) => {
            assert!(msg.contains("2704156"), "message was {msg:?}")
        }
        other => panic!("expected OutOfDomain, got {other:?}"),
    }
}

// R-602: 64 partitions is refused as OutOfDomain before any allocation.
#[test]
fn sixty_four_partitions_are_refused() {
    assert!(matches!(
        pbo_cscv(&matrix(128), 64),
        Err(StatsError::OutOfDomain(_))
    ));
}

// R-602 edge row: 22 partitions (705,432 combinations) is allowed.
#[test]
fn twenty_two_partitions_are_allowed() {
    let r = pbo_cscv(&matrix(44), 22).expect("705432 combinations is within the limit");
    assert_eq!(r.n_combinations, 705_432);
    assert_eq!(r.logits.len(), 705_432);
}
