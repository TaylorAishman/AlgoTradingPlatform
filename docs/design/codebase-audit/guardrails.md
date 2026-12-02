# codebase-audit: guardrails

Stage 5 of the design. Built from `standards.md`, `requirements.md` and `CLAUDE.md`. Toolchain: cargo 1.100.0, `rustfmt`, Clippy, `pt-archtest`, GitHub Actions, the devteam scripts.

Revision 2026-12-01 (second gap closure): GR-17 reworded to clause (b) of R-552 (architecture D-97). ST-31 and ST-32 have `review` enforcement and get no row. The revision adds no non-functional requirement and no `CLAUDE.md` invariant. The `Exists` column is as written at `0708e82`; chain `guardrails` has landed, and section 3 names the step that built each row.

## 1. Tiers

| Tier | Trigger | Command | Budget |
| --- | --- | --- | --- |
| T0 | each step | `CHECK_T0` in `.devteam/config` | `T0_BUDGET=120` s |
| T1 | chain tip, merge, landing | `CHECK_T1`, equal to `CHECK` | `T1_BUDGET=600` s |
| T2 | integration commit, in CI | T1 at every step commit; `cargo deny`; `gitleaks`; `cargo llvm-cov`; `cargo mutants --in-diff` | gates landing |
| T3 | scheduled, default branch | `cargo test --workspace --locked -- --ignored`; `cargo mutants --workspace` | reports |

## 2. Invariants

| ID | Invariant | Tier | Mechanism | Exists |
| --- | --- | --- | --- | --- |
| GR-01 | ST-19: `rustfmt` defaults | T0 | `cargo fmt --all --check` in `CHECK` | yes |
| GR-02 | ST-20: Clippy default set clean on every target | T0 | `cargo clippy --workspace --all-targets --locked -- -D warnings` in `CHECK` | yes |
| GR-03 | ST-10, ST-12, R-624: no panicking call and no lossy cast in library and binary code | T0 | Second Clippy call in `CHECK` on `--lib --bins` with the nine lints of R-624 denied | no |
| GR-04 | ST-21: no `unsafe` | T0 | `[workspace.lints.rust] unsafe_code = "forbid"`; `crates/archtest/tests/lints.rs` | yes |
| GR-05 | ST-01: money files hold no float | T1 | `crates/archtest/tests/money_and_orders.rs` | no |
| GR-06 | ST-04: `submit_order` has two call sites | T1 | `crates/archtest/tests/money_and_orders.rs` | no |
| GR-07 | ST-05: order state changes in one place | T1 | `crates/archtest/tests/money_and_orders.rs` | no |
| GR-08 | ST-08: pure modules import no I/O, clock or environment | T1 | `crates/archtest/tests/purity.rs` | no |
| GR-09 | ST-09: pure modules hold no shared mutable state | T1 | `crates/archtest/tests/purity.rs` | no |
| GR-10 | ST-18: one error enum per crate, in `error.rs` | T1 | `crates/archtest/tests/purity.rs` | no |
| GR-11 | ST-02: decimal rounding names its mode | T1 | `crates/archtest/tests/rounding.rs` | no |
| GR-12 | ST-06: history tables are append-only | T1 | `crates/store/tests/append_only.rs` (four tables); extended to `order_events` by step D46 | yes |
| GR-13 | ST-23: no live trading host in source | T1 | `crates/archtest/tests/forbidden_strings.rs` | yes |
| GR-14 | ST-26: no sleep or elapsed-time assertion outside T3 | T1 | `crates/archtest/tests/determinism.rs` | no |
| GR-15 | ST-27: property tests use the one fixed-seed runner | T1 | `crates/archtest/tests/determinism.rs` | no |
| GR-16 | ST-29: every HTTP agent has a total timeout | T1 | `crates/archtest/tests/http_timeouts.rs` | no |
| GR-17 | R-552 clause (b): no file under `crates/*/src` holds an inner `#![allow(clippy::` attribute except `crates/mock-alpaca/src/lib.rs`, which names `expect_used` only | T1 | `crates/archtest/tests/lint_exemptions.rs`: every `.rs` file below each `src` directory, matched with whitespace removed | no |
| GR-18 | ST-24: licences, advisories, bans, sources | T2 | `cargo deny check -W unmaintained licenses advisories bans sources` with `deny.toml`, job `audit` in `.github/workflows/ci.yml` | no |
| GR-19 | Licence expressions hold no GPL or SSPL part | T1 | `crates/archtest/tests/licences.rs` | yes |
| GR-20 | ST-25: no secret committed | T2 | `gitleaks detect` with `.gitleaks.toml`, job `secrets` in `.github/workflows/ci.yml` | no |
| GR-21 | Line coverage at least 80% | T2 | `cargo llvm-cov --workspace --locked --fail-under-lines 80`, job `coverage` | no |
| GR-22 | No surviving mutant in changed lines of the order-path and money files | T2 | `cargo mutants --in-diff`, job `mutants`, file list in `.cargo/mutants.toml` | no |
| GR-23 | CHECK passes at every step commit | T2 | Job `steps` in `.github/workflows/ci.yml` | yes |
| GR-24 | Ten-year backtest under 30 s; 16-partition PBO under 10 s; unresponsive webhook under 15 s; three loopback-client bounds | T3 | Six `#[ignore]` tests run by `.github/workflows/t3.yml` | no |
| GR-25 | Full mutation run | T3 | `cargo mutants --workspace` in `.github/workflows/t3.yml`, report uploaded | no |
| GR-26 | Per-step check runs only the changed crates within 120 s | T0 | `CHECK_T0` in `.devteam/config` | no |
| GR-27 | `CLAUDE.md`: toolchain pinned to 1.100.0 | T1 | `crates/archtest/tests/repo_files.rs` | yes |
| GR-28 | `CLAUDE.md`: `README.md` exists and no PDF is tracked | T0 | First clause of `CHECK` | yes |
| GR-29 | `CLAUDE.md`: twenty workspace packages | T1 | `crates/archtest/tests/members.rs` | yes |
| GR-30 | `CLAUDE.md`: one step, one commit, inside the step's Files, at most `STEP_MAX` lines | T0 | devteam `step.sh` | yes |
| GR-31 | `CLAUDE.md`: no agent reads a secrets or `.env` file | T0 | devteam hooks `guard-files.sh` and `guard-bash.sh` | yes |
| GR-32 | `CLAUDE.md`: no declared dependency is unused | T1 | `crates/archtest/tests/unused_deps.rs` | yes |
| GR-33 | `CLAUDE.md`: `docs/reference/`, `REVIEW.md`, `.devteam/` and `.github/workflows/` change only by their owners | T1 | `REVIEW.md` rule "changed in a chain" | yes |

## 3. Rows that are not built first

The `guardrails` chain builds every `Exists: no` row except GR-16 and GR-17. Their invariants do not hold at `0708e82`: the Alpaca agent has no timeout (AF-02), and six crates need a lint exemption until their fix lands (D-55). Chain `policy-close` builds both after the fixes.

| Row | Built by |
| --- | --- |
| GR-26 | Z01 |
| GR-03 | Z02 |
| GR-05, GR-06, GR-07 | Z03 |
| GR-08, GR-09, GR-10 | Z04 |
| GR-11 | Z05 |
| GR-14, GR-15, GR-24 (the `#[ignore]` attributes) | Z06 |
| GR-18 | Z07 |
| GR-20 | Z08 |
| GR-21 | Z09 |
| GR-22 | Z10 |
| GR-24 (the workflow), GR-25 | Z11 |
| GR-17 | W11 |
| GR-16 | W12 |
