# codebase-audit: guardrails

Tiers: T0 = `CHECK_T0`, each step, budget 300 s. T1 = `CHECK_T1`, chain tip, merge and landing, budget 900 s. T2 = CI on the pushed branch, gates landing (`CI_GATE=1`). T3 = scheduled and on `main`, reports.

Architecture tests run at T0 and T1: `affected.sh` always adds `pt-archtest`.

## 1. Rules of `standards.md`

| ID | Invariant | Tier | Mechanism | Exists |
| --- | --- | --- | --- | --- |
| GR-01 | ST-19: code is formatted by `rustfmt` defaults | T0 | `cargo fmt --all --check` | yes |
| GR-02 | ST-20: clippy default groups clean on every target | T0 | `cargo clippy --workspace --all-targets --locked -- -D warnings` | yes |
| GR-03 | ST-22: `unsafe` forbidden | T0 | `[workspace.lints.rust] unsafe_code = "forbid"`; `crates/archtest/tests/lints.rs` | yes |
| GR-04 | ST-12, ST-21, ST-15 (function parameters), ST-17 (single-variant wildcard): named lints denied on every target | T0 | `[workspace.lints.clippy]` and `[workspace.lints.rust]` in `Cargo.toml` (R-552) | no |
| GR-05 | ST-03: no `chrono::Local` | T0 | `clippy.toml` `disallowed-types`, `disallowed-methods` (R-553) | no |
| GR-06 | ST-01, ST-11, ST-13, ST-15 (struct fields), ST-17 (wildcard arm), ST-23, ST-24, ST-25, ST-27, ST-38: library-only lints do not grow | T0 | `.github/scripts/lint-ratchet.sh` with `crates/archtest/baselines/lint-baseline.tsv` and `lint-exempt.tsv` (R-556) | no |
| GR-07 | ST-09, ST-10: pure modules import no effect and hold no shared state | T0 | `crates/archtest/tests/pure_modules.rs` (R-560) | no |
| GR-08 | ST-04: the system clock is read in three places only | T0 | `crates/archtest/tests/clock_sources.rs` (R-561) | no |
| GR-09 | ST-02, ST-14: named rounding, bounded count of decimal divisions per file | T0 | `crates/archtest/tests/money_arith.rs` (R-562) | no |
| GR-10 | ST-05, ST-06, ST-16: one order POST path, one id module, one text definition | T0 | `crates/archtest/tests/order_path.rs` (R-563) | no |
| GR-11 | ST-07: audit tables are append-only | T0 | `crates/archtest/tests/audit_tables.rs` (R-564) | no |
| GR-12 | ST-08: released migrations never change | T0 | `crates/archtest/tests/migrations.rs` (R-565) | no |
| GR-13 | ST-26: one `thiserror` enum per crate, `anyhow` in `pt-cli` only | T0 | `crates/archtest/tests/error_enums.rs` (R-566) | no |
| GR-14 | ST-28: crate boundaries and the member list | T0 | `crates/archtest/tests/boundaries.rs`, `members.rs` | yes |
| GR-15 | ST-29: permissive licences only | T0 | `crates/archtest/tests/licences.rs` | yes |
| GR-16 | ST-31: no unused dependency | T0 | `crates/archtest/tests/unused_deps.rs` | yes |
| GR-17 | ST-34: the live trading host is absent | T0 | `crates/archtest/tests/forbidden_strings.rs` | yes |
| GR-18 | ST-32, ST-35, ST-42: `--locked` everywhere, read-only workflows without secrets, no secrets file in tests | T0 | `crates/archtest/tests/ci_policy.rs` (R-567) | no |
| GR-19 | ST-36, ST-37: wall-clock tests ignored with a reason, property tests with fixed seed and case count | T0 | `crates/archtest/tests/test_determinism.rs` (R-568); workspace lint `clippy::ignore_without_reason` | no |
| GR-20 | ST-39: every requirement ID is cited | T0 | `crates/archtest/tests/traceability.rs` (R-569) | no |
| GR-21 | ST-30: no advisory, yanked crate, foreign source or unlisted licence | T2 | CI job `deny`: `cargo deny --locked check advisories bans licenses sources`, `deny.toml` (R-570) | no |
| GR-22 | ST-33: no committed credential | T2 | CI job `secrets`: `gitleaks detect --redact`, `.gitleaks.toml` (R-571) | no |
| GR-23 | ST-41: check scripts pass `shellcheck` | T2 | CI job `scripts` (R-574) | no |

ST-18 and ST-40 have `review` enforcement and no row.

## 2. Non-functional requirements

| ID | Invariant | Tier | Mechanism | Exists |
| --- | --- | --- | --- | --- |
| GR-24 | R-555: architecture tests share scan helpers | T0 | `crates/archtest/src/lib.rs`, `crates/archtest/tests/helpers.rs` | no |
| GR-25 | R-554: debug information limited to line tables | T0 | `[profile.dev] debug = "line-tables-only"` in `Cargo.toml` | no |
| GR-26 | R-557, R-558: a step check tests the changed crates within 300 s | T0 | `.github/scripts/affected.sh`; `CHECK_T0`, `T0_BUDGET=300` in `.devteam/config` | no |
| GR-27 | R-559: the full check runs within 900 s and holds no wall-clock test | T1 | `CHECK_T1`, `CHECK`, `T1_BUDGET=900` in `.devteam/config` | no |
| GR-28 | R-572: line coverage per package at or above baseline minus 1 point | T2 | CI job `coverage`: `cargo llvm-cov`, `.github/scripts/coverage-floor.sh`, `crates/archtest/baselines/coverage-floors.tsv` | no |
| GR-29 | R-573: no missed mutant on a changed line of the seven crates | T2 | CI job `mutants`: `cargo mutants --in-diff`, `.cargo/mutants.toml` | no |
| GR-30 | R-575: the release profile builds | T2 | CI job `release`: `cargo build --release --locked -p pt-cli` | no |
| GR-31 | R-576: every step commit passes the step check; the branch tip passes the full check | T2 | CI jobs `steps` (`CHECK_T0`) and `check` (`CHECK_T1`) in `.github/workflows/ci.yml` | no |
| GR-32 | R-577, R-606, R-624, R-632, R-656: wall-clock limits (backtest 30 s, PBO 10 s, loopback client 5 s, webhook timeout 15 s) | T3 | `.github/workflows/scheduled.yml` job `wallclock`: `cargo test --workspace --locked -- --ignored` | no |
| GR-33 | R-577: full mutation report for the seven crates | T3 | `.github/workflows/scheduled.yml` job `mutants-full` | no |
| GR-34 | R-578: a chain lands only after CI passes | T2 | `CI_GATE=1` in `.devteam/config` | no |

## 3. Invariants of `CLAUDE.md`

| ID | Invariant | Tier | Mechanism | Exists |
| --- | --- | --- | --- | --- |
| GR-35 | One step, one commit, inside the step's Files, at most 400 changed lines | T0 | `step.sh` of devteam | yes |
| GR-36 | Every commit leaves the check passing | T2 | GR-31; `STEP_CHECK=1` | no (GR-31) |
| GR-37 | A test is never skipped or weakened to get green | T0 | GR-19 (an `#[ignore]` needs a reason; a wall-clock token needs `#[ignore]`); GR-06 and GR-28 (maxima and floors only tighten); `REVIEW.md` | no (GR-06, GR-19, GR-28) |
| GR-38 | No agent, test or job reads a secrets file or `.env` | T0 | GR-18; devteam file guard | no (GR-18) |
| GR-39 | `docs/reference/`, `REVIEW.md`, `.devteam/config` and `.github/workflows/` are edited only by their owners | T0 | devteam file guard; `REVIEW.md` | yes |
| GR-40 | Rust 2021, toolchain 1.100.0 | T0 | `rust-toolchain.toml`; `crates/archtest/tests/repo_files.rs` | yes |
| GR-41 | Money and prices are decimals | T0 | GR-06 (`clippy::float_arithmetic`) | no (GR-06) |
| GR-42 | One error enum per crate in `error.rs` | T0 | GR-13 | no (GR-13) |
| GR-43 | `README.md` exists; no PDF is tracked | T1 | `CHECK_T1` (the two tests of the present `CHECK`) | yes |
| GR-44 | Knowledge that matters is in the repository | T1 | `crates/archtest/tests/stale_text.rs`; `REVIEW.md` | yes |

## 4. Steps of the `guardrails` chain

One step per mechanism with `Exists: no`, in this order. Rows marked `no (G-n)` are closed by the step of that row.

| Step | Rows | Requirement |
| --- | --- | --- |
| Z01 | GR-04 | R-552 |
| Z02 | GR-05 | R-553 |
| Z03 | GR-25 | R-554 |
| Z04 | GR-24 | R-555 |
| Z05 | GR-06, GR-41 | R-556 |
| Z06 | GR-26 | R-557 |
| Z07 | GR-26 | R-558 |
| Z08 | GR-27 | R-559 |
| Z09 | GR-07 | R-560 |
| Z10 | GR-08 | R-561 |
| Z11 | GR-09 | R-562 |
| Z12 | GR-10 | R-563 |
| Z13 | GR-11 | R-564 |
| Z14 | GR-12 | R-565 |
| Z15 | GR-13, GR-42 | R-566 |
| Z16 | GR-19, GR-37 | R-568 |
| Z17 | GR-20 | R-569 |
| Z18 | GR-21 | R-570 |
| Z19 | GR-22 | R-571 |
| Z20 | GR-28 | R-572 |
| Z21 | GR-29 | R-573 |
| Z22 | GR-23 | R-574 |
| Z23 | GR-30 | R-575 |
| Z24 | GR-31, GR-36 | R-576 |
| Z25 | GR-32, GR-33 | R-577 |
| Z26 | GR-18, GR-38 | R-567 |
| Z27 | GR-34 | R-578 |

Existing violations at the time of a step are allow-listed by path in that step and named in its commit body; `architecture.md` section 8.3 lists the entries the product chains remove.
