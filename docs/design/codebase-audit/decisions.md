# codebase-audit: decisions

Goal: take an in-depth audit of the codebase as it stands, propose refactors and improvements, along with in-depth testing and a robust CI suite.

Answered by the owner on 2026-11-27.

## Questions and answers

### Q1. What does this slug build from the audit findings?

**Answer: everything in one plan.**

- `architecture.md` carries a ranked findings table.
- Chains cover four kinds of work:
  - behaviour-preserving refactors
  - test additions
  - CI guardrails
  - fixes for defects the audit finds
- A defect is fixed with a test, and unspecified behaviour is pinned. This is the same rule as `paper-trader-fixes`.
- The design and the chains land automatically (`AUTO_DESIGN=1`, `AUTO_LAND=1`).

Options not chosen:
- Behaviour-preserving work only, with defects deferred.
- Report first, with the owner marking which rows to build.

### Q2. A late rebalance has a missing bar on the signal date. Is it in scope, and how should it behave?

**Answer: in scope, defer.**

- A missing signal-date bar gives `DataNotReady` and a `data_not_ready` warn alert. This is the same as a missing reference-date bar today.
- No orders are placed until the bar exists.
- If a symbol has no bar that day, it blocks the rebalance until the late limit skips the slot.
- A first (bootstrap) rebalance is never skipped. The owner must ingest the bar or remove the symbol.

Options not chosen:
- Proceed and alert.
- Leave it out of scope.

### Q3. How are changes to `.github/workflows/` and `.devteam/config` built?

**Answer: a `guardrails` chain built by the integrator.**

- The chain uses step prefix `Z`.
- It owns:
  - `.github/workflows/*.yml`
  - `.devteam/config` (`CHECK_T0`, `CHECK_T1`, budgets)
  - `deny.toml`
  - the secret-scan config
  - `[workspace.lints]`
- Every other chain is `After` it.
- The chain needs devteam 0.7.0, so the build starts from a restarted session. 0.7.0 parses the 0.5.1 plan format.

Option not chosen: an owner-applied patch.

### Q4. Should landing wait for GitHub CI?

**Answer: yes, gate on it (`CI_GATE=1`).**

- A chain lands only after CI passes on `integration/<slug>`.
- Linux-only failures block landing. So the failures of the two tests in `crates/live/tests/flatten.rs` (the hand-written TCP proxy) must be diagnosed and fixed in the first wave.

Option not chosen: advisory CI.

### Q5. How are test-depth targets set and enforced?

**Answer: measure now, and gate in CI.**

- The owner permits `cargo install cargo-llvm-cov cargo-mutants` locally, and the design stage measures baselines with them.
- The requirements carry numbers:
  - a per-crate line-coverage floor at the baseline minus 1 point, gated in CI
  - mutation testing of changed files, gated in CI
  - a full mutation run each week, as a report
- Each surviving mutant in the money and order-path crates becomes a test requirement. Those crates are `core`, `engine`, `portfolio`, `risk`, `gate`, `live` and `store`.

Options not chosen:
- Two passes, with no local installs.
- Report only.

### Q6. May CI hold Alpaca paper keys for a scheduled contract test?

**Answer: no.**

- CI needs no secrets.
- Mock fidelity is covered by fixture-shape tests.
- The plan notes an owner step: run `trader doctor` after each Alpaca-facing chain.

Option not chosen: a weekly job with paper keys as repository secrets.

## Architect's assumptions

### Scope and contracts

- **Scope is the code as it stands.** There are no new features. The roadmap in section 9 of the old architecture stays out.
- **Persisted and operator-facing contracts are frozen.** A real database exists at `var/paper-trader.sqlite`, so migrations stay additive; the next is `0006`. These are also frozen:
  - config and owner-file keys
  - CLI flags and exit codes
  - the decision JSON layout
  - client order id formats
  - `config_hash` and trial hashes
  - the `status.json` schema
  - every formula from the papers
- **Crate-to-crate Rust interfaces may change.** The crates are `publish = false` and have no outside consumers. The 20 crates and the `pt-archtest` dependency boundaries stay. Refactors split modules and functions, not crates.

### Refactors and standards

- **Refactors are targeted, not a sweep.** A strict clippy pass over library code gives 706 findings in about 14.1k source lines. First candidates:
  - functions over 100 lines: `rebalance` (181), `flatten` in `killswitch.rs` (151), config validation (139), `store/market.rs` (112), mock `routes.rs` (191)
  - 11 `expect` calls in library code
  - 45 `as` casts
  - unguarded `Decimal` division in `engine`, `live`, `risk`, `shadow` and `vector`
- **Standards.**
  - The Rust API Guidelines.
  - A named clippy pedantic subset in `[workspace.lints]`.
  - The financial rules already in `CLAUDE.md`.
  - A functional style: a pure core with effects at the edge, and folds where a loop only maps, filters or folds.
  - Panic-family lints apply to library code, not to tests or `pt-mock-alpaca`.
  - Float arithmetic stays allowed in `stats`, `strategy`, `validate`, `shadow` and portfolio weights, and is denied elsewhere.
  - Existing violations are fixed or allow-listed by path. No rule is weakened.
- **Decimal overflow.**
  - Division sites get a zero-divisor guard that returns a typed error.
  - Add and multiply overflow is bounded by validating price and quantity ranges at the boundaries.

### Tests

- **The test layout stays:** one integration-test file per topic.
  - Cost is cut by a per-step tier that runs only the affected crates, and by test-profile debug-info settings.
- **`proptest` is added as a dev-dependency.**
  - Seeds and case counts are fixed, and regression files are committed, so CHECK stays deterministic.
  - There is no `criterion` and no fuzzing.
- **Wall-clock tests leave the per-step and full local checks.** Each moves to `#[ignore]` and runs in a scheduled CI job and on `main` after landing. Their limits and assertions are unchanged, and the plan names each moved test:
  - `engine/tests/backtest_speed.rs`
  - `stats/tests/pbo_speed.rs`
  - `alpaca/tests/loopback_no_wait.rs`
  - `ops/tests/alert_failure.rs`

### CI

- **CI tiers follow devteam 0.7.0.**
  - T0, per step: fmt, clippy, and the affected crates' tests.
  - T1: the full check.
  - T2, in CI: T1 plus `cargo-deny`, a secret scan, coverage, mutation of changed files, and CHECK at every step commit.
  - T3, scheduled: the wall-clock tests and the full mutation run.
- **Triggers stay push-based, with `schedule` added.**
  - There is no `pull_request` flow and no Dependabot.
  - There is no release or artefact job. One `--release` build proves the release compiles.
- **CI stays on ubuntu only.**
- **Traceability becomes a guardrail.** A `pt-archtest` test keeps every requirement ID cited by a test or a source comment.

### Numbering, carried-over notes, docs and secrets

- **Numbering continues.**
  - New requirements start at R-552.
  - Step IDs continue each component, and `Z` is used for guardrails.
  - The two old design directories are not edited. An amended requirement is restated in full here.
- **Carried-over notes in scope:**
  - `wiring.rs` ignores `data.max_requests_per_minute`.
  - Flaky tests whose cause is in test code, starting with the `flatten.rs` proxy.
- **Carried-over notes still out of scope:**
  - the `submitted_at` page-boundary tie (F-25)
  - sub-second instants (G-16)
  - the stale remote `integration/paper-trader`
- **Docs.**
  - A chain may update `README.md` and the `CLAUDE.md` commands and conventions.
  - `REVIEW.md` rule proposals go in the plan notes for the owner.
- **Secrets.** No test or CI job reads a secrets file. Tests use fake keys, the mock broker and loopback only.
