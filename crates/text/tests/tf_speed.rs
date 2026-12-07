//! R-870 (D-156, Arch 8.3): `term_counts` on 1,000,000 tokens runs under 2 s.

use std::time::{Duration, Instant};

use pt_text::tf::term_counts;

#[test]
#[ignore = "timing test, run by the scheduled workflow (R-870)"]
fn term_counts_of_one_million_tokens_takes_under_two_seconds() {
    // 1,000 distinct words repeated to 1,000,000 tokens.
    let vocabulary: Vec<String> = (0..1_000).map(|i| format!("word{i}")).collect();
    let words: Vec<String> = (0..1_000_000)
        .map(|i| vocabulary[i % vocabulary.len()].clone())
        .collect();

    let start = Instant::now();
    let counts = term_counts(&words);
    let elapsed = start.elapsed();

    assert_eq!(counts.len(), 1_000);
    assert_eq!(counts.get("word0"), Some(&1_000));
    assert!(elapsed < Duration::from_secs(2), "took {elapsed:?}");
}
