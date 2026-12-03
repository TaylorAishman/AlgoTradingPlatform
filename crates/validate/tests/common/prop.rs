//! The shared property-test runner (R-618): 256 cases from a fixed seed, and no
//! failure file, so every run draws the same values and writes nothing.

use proptest::test_runner::{Config, RngAlgorithm, TestRng, TestRunner};

/// The fixed seed of every property test: 32 bytes for the ChaCha generator.
const SEED: [u8; 32] = [
    0x70, 0x74, 0x2d, 0x76, 0x61, 0x6c, 0x69, 0x64, 0x61, 0x74, 0x65, 0x2d, 0x70, 0x72, 0x6f, 0x70,
    0x2d, 0x73, 0x65, 0x65, 0x64, 0x2d, 0x30, 0x30, 0x30, 0x30, 0x30, 0x30, 0x30, 0x30, 0x30, 0x31,
];

/// A runner of 256 cases from `SEED` with failure persistence off.
pub fn runner() -> TestRunner {
    let config = Config {
        cases: 256,
        failure_persistence: None,
        ..Config::default()
    };
    TestRunner::new_with_rng(config, TestRng::from_seed(RngAlgorithm::ChaCha, &SEED))
}
