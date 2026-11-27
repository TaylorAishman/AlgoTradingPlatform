# codebase-audit: architecture

Baseline: `main` at `e206255`. Measurements were taken on that commit on macOS (x86-64, 8 cores) with Rust 1.100.0, `cargo-llvm-cov` 0.9.2 and `cargo-mutants` 27.1.0.

## 1. Scope

An audit of the 20-crate workspace, recorded as the ranked findings table in section 8, and the changes that close the findings: defect fixes with tests, behaviour-preserving refactors, added tests (property tests, error-path tests, tests for missed mutants) and a tiered check and CI suite. No feature is added and no frozen contract changes.

## 2. Sources

| Item | Determines |
| --- | --- |
| `decisions.md` Q1 to Q6 and assumptions | Scope, the frozen contracts, the tiers, the tools, the lint split between library and test code |
| S1-X9, S1-R41 | Decimal money and prices, newtypes with validated ranges (ST-01, ST-13, ST-15) |
| S1-R40 | Exhaustive matches, one text definition per domain value (ST-16, ST-17) |
| S1-R42, S1-R43 | Injected clock, deterministic tests, fixed property-test seeds (ST-04, ST-36, ST-37) |
| S1-X10, S1-R33 | Crate boundaries and the pure-module list (ST-09, ST-28) |
| S1-X4, S1-R35 | One path for an order POST, through the gate permit (ST-05) |
| S1-R36, S2-I05 | Client order ids built in one module, at most 128 characters (ST-06) |
| S1-R37, S1-X11, S1-R50 | Append-only audit tables (ST-07), immutable migrations (ST-08) |
| S1-R21 | The readiness check of a late rebalance (finding 3) |
| S1-X13, S2-X13, S2-X06, S2-I08 | No committed credential, no live host, the key headers that must not follow a redirect (ST-33, ST-34, finding 1) |
| S1-I18 | `proptest` for accounting invariants |
| S1-R59, S1-R60, S1-R61 | Alerts reach the webhook (finding 4); the kill switch runs while a run is stuck (finding 10) |
| S2-C22 | Upper bound of `data.max_requests_per_minute` |
| S2-X02, S2-X03, S2-X05 | Owner decisions, Rust and SQLite stay |

Unresolved `conflicts.md` entries: K01 to K20 stay as recorded. None changes this design. K12 and K13 (limits and pass criteria without numbers) and K15 (kill switch action) are settled by the earlier designs and are not reopened.

## 3. Constraints

| Constraint | Value |
| --- | --- |
| Frozen contracts | The database `var/paper-trader.sqlite` opens and upgrades; migrations `0001` to `0005` unchanged, the next is `0006`; config and owner-file keys; CLI flags and exit codes; decision JSON layout; client order id formats; `config_hash` and trial hashes; `status.json` schema; the formulas of the papers |
| May change | Rust interfaces between crates; a config value outside a new validated range is refused |
| Workspace | 20 members, the `pt-archtest` boundaries, `unsafe_code = "forbid"`, toolchain 1.100.0 |
| New dependencies | `proptest` 1 (dev-dependency, `default-features = false`, feature `std`; MIT OR Apache-2.0). No `criterion`, no fuzzing tool |
| New CI tools | `cargo-deny`, `gitleaks`, `cargo-llvm-cov`, `cargo-mutants`, `shellcheck` (preinstalled on `ubuntu-latest`) |
| CI | `ubuntu-latest` only; triggers `push`, `schedule`, `workflow_dispatch`; `permissions: contents: read`; no secret |
| Check budgets | `T0_BUDGET=300`, `T1_BUDGET=900` (seconds) |
| Wall-clock limits | Unchanged: backtest 30 s, PBO 10 s, loopback client 5 s, webhook timeout 15 s |
| Secrets | No test, script or job reads `config/.secrets.toml`, a `*.secrets.toml` file or `.env` |
| Step size | Target 150 changed lines, never above 400 |

Measured check cost on the baseline:

| Phase | Cold (s) | Warm (s) |
| --- | --- | --- |
| `cargo fmt --all --check` | 1 | 1 |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | 35 | 2 |
| `cargo test --workspace --locked` (448 test binaries) | 372 | 55 |
| `cargo build --workspace --locked` | 16 | 0 |
| `cargo build --release --locked` | 115 | - |
| `cargo test -p <crate> --locked`, warm: `pt-core` 10, `pt-store` 24, `pt-cli` 23, `pt-engine` 25, `pt-alpaca` 25, `pt-live` 82 | - | - |

## 4. Components

| Prefix | Component | Responsibility in this design | Owned files | Kind |
| --- | --- | --- | --- | --- |
| Z | Checks and CI | Lint sets, lint ratchet, check tiers, architecture tests, CI jobs | `Cargo.toml` (`[workspace.lints]`, `[profile.*]`), `clippy.toml`, `deny.toml`, `.gitleaks.toml`, `.cargo/mutants.toml`, `.devteam/config`, `.github/workflows/*.yml`, `.github/scripts/*.sh`, `crates/archtest/src/lib.rs`, new files in `crates/archtest/tests/`, `crates/archtest/baselines/*.tsv`, `crates/archtest/Cargo.toml` | effectful |
| W | Workspace | `proptest` workspace dependency, existing architecture tests, final tightening of the baselines, `CLAUDE.md`, `README.md` | `Cargo.toml` (`[workspace.dependencies]`), `Cargo.lock`, existing files in `crates/archtest/tests/`, `crates/archtest/baselines/*.tsv` after the `guardrails` chain | effectful |
| A | `pt-core` | `Side` text, price and quantity bounds | `crates/core/` | pure except `clock.rs` |
| B | `pt-calendar` | Indexing removed, property test | `crates/calendar/` | pure |
| C | `pt-config` | Range validation, `validate` split, public canonical writers | `crates/config/` | pure `hash.rs`; the rest effectful |
| D | `pt-store` | Migration `0006`, status constants, decode-error tests | `crates/store/` | effectful |
| E | `pt-alpaca` | No redirects, request timeout, one `percent_encode` | `crates/alpaca/` | effectful |
| F | `pt-mock-alpaca` | Fixture-shape test | `crates/mock-alpaca/` | effectful |
| G | `pt-data` | View differential test, panics removed | `crates/data/` | effectful |
| H | `pt-strategy` | Indexing and casts removed | `crates/strategy/` | pure |
| I | `pt-portfolio` | Property tests, overflow tests, missed mutants | `crates/portfolio/` | pure |
| J | `pt-risk` | Property test, casts removed, missed mutants | `crates/risk/` | pure |
| K | `pt-engine` | `apply_fill` as a fallible function, indexing removed, explicit rounding | `crates/engine/` | pure |
| L | `pt-vector` | No change | `crates/vector/` | pure |
| M | `pt-stats` | Casts outside `pbo.rs` removed, float comparison with tolerance | `crates/stats/` | pure |
| N | `pt-gate` | Property test, owner-file error tests, missed mutants | `crates/gate/` | pure `gate.rs`, `status.rs`, `error.rs`; the rest effectful |
| O | `pt-live` | Signal-date readiness, alerts through the `Alerter`, refactors of `rebalance` and `flatten`, missed mutants | `crates/live/` | pure `ids.rs`, `slots.rs`, `status.rs`; the rest effectful |
| P | `pt-shadow` | Indexing and casts removed, status constants | `crates/shadow/` | effectful |
| Q | `pt-ops` | Indexing, cast and ignored result removed | `crates/ops/` | effectful |
| R | `pt-cli` | Configured request rate, one builder per wired value, kill-switch pin | `crates/cli/` | effectful |
| V | `pt-validate` | Shared canonical writers, indexing and casts removed | `crates/validate/` | effectful |

## 5. Interfaces

Rust items that cross a crate boundary (new or changed):

| Item | Signature | Visibility | Used by |
| --- | --- | --- | --- |
| `pt_core::types::Side::as_str` | `fn as_str(self) -> &'static str`; `Buy` is `"buy"`, `Sell` is `"sell"` | `pub` | engine, store, live |
| `impl FromStr for pt_core::types::Side` | `type Err = CoreError`; any text but `"buy"` and `"sell"` is `CoreError::InvalidOrder` | `pub` | store, live |
| `pt_core::money::MAX_PRICE` | `const MAX_PRICE: Decimal` = 10 000 000 | `pub` | config, tests |
| `pt_core::types::MAX_SHARES` | `const MAX_SHARES: u64` = 1 000 000 000 | `pub` | portfolio, risk, tests |
| `pt_core::error::CoreError::OutOfRange` | `OutOfRange(String)` | `pub` | all |
| `pt_engine::book::Book::apply_fill` | `fn apply_fill(&mut self, fill: &Fill) -> Result<(), EngineError>` | `pub` | engine, shadow |
| `pt_store::trading::STATUS_PLANNED`, `STATUS_SKIPPED_LATE` | `const &str` = `"planned"`, `"skipped_late"` | `pub` | live, shadow |
| `pt_alpaca::http::REQUEST_TIMEOUT` | `const REQUEST_TIMEOUT: Duration` = 30 s | `pub` | cli |
| `pt_alpaca::http::HttpClient::with_timeout` | `fn with_timeout(self, timeout: Duration) -> HttpClient` | `pub` | tests |
| `pt_config::hash` canonical writers and hex encoder | the existing private functions, made `pub`, unchanged output | `pub` | validate |
| `pt_live::cycle::RunStatus::as_str` | `fn as_str(self) -> &'static str` | `pub` | cli |
| `pt_live::ids::flatten_order_id` | `fn flatten_order_id(date: NaiveDate, symbol: &str) -> String`, text `pt-flatten-YYYYMMDD-SYMBOL` | `pub` | live |
| `pt_live::alerts::warn` | `fn warn(ctx: &LiveContext<'_>, code: &str, message: &str, at: DateTime<Utc>) -> bool` | `pub(crate)` | live |
| `pt_archtest` scan helpers | `repo_root() -> PathBuf`, `rust_files(rel_dir: &str) -> Vec<PathBuf>`, `read(rel: &str) -> String`, `code_lines(text: &str) -> Vec<(usize, &str)>` (comment lines dropped) | `pub` | architecture tests |

Schema:

| Item | Content |
| --- | --- |
| `crates/store/migrations/0006_audit_append_only.sql` | `BEFORE UPDATE` and `BEFORE DELETE` triggers on `decisions`, `order_events` and `alerts`, each `SELECT RAISE(ABORT, '<table> is append-only')`; schema version 6 |

Check and CI interfaces:

| Item | Contract |
| --- | --- |
| `.devteam/config` | `CHECK_T0`, `CHECK_T1`, `CHECK` (equal to `CHECK_T1`), `T0_BUDGET=300`, `T1_BUDGET=900`, `CI_GATE=1`; other keys unchanged |
| `.github/scripts/affected.sh` | Reads `$DEVTEAM_CHANGED`. Prints `-p pt-<dir>` for each changed `crates/<dir>/` plus `-p pt-archtest`; prints `--workspace` when any changed path is outside `crates/*/` and `docs/`, or when the variable is empty |
| `.github/scripts/lint-ratchet.sh` | No argument: fail when a (lint, file) count exceeds its maximum. `--tight`: also fail when a maximum exceeds the count. `--count <lint> <path-prefix>`: print the count. `--write`: rewrite the baseline. Uses `target/ratchet` as target directory |
| `crates/archtest/baselines/lint-baseline.tsv` | `lint<TAB>file<TAB>max`, sorted; no row means 0 |
| `crates/archtest/baselines/lint-exempt.tsv` | `lint<TAB>path-prefix`: `clippy::float_arithmetic` for `crates/stats/`, `crates/strategy/`, `crates/validate/`, `crates/shadow/`, `crates/portfolio/src/weights.rs`; `clippy::print_stdout` and `clippy::print_stderr` for `crates/cli/` and `crates/ops/src/alert.rs` |
| `crates/archtest/baselines/coverage-floors.tsv` | `package<TAB>floor percent`, section 8.2 |
| `.github/scripts/coverage-floor.sh` | Reads the JSON of `cargo llvm-cov --json --summary-only`, sums lines per `crates/<dir>/src/`, fails when a package is below its floor |
| `.github/workflows/ci.yml` | Jobs `check` (T1), `steps` (T0 at each step commit, integration branches), `deny`, `secrets`, `coverage`, `mutants`, `scripts`, `release` |
| `.github/workflows/scheduled.yml` | Triggers: `schedule` weekly, `push` to `main`, `workflow_dispatch`. Jobs `wallclock` (`cargo test --workspace --locked -- --ignored`) and `mutants-full` (seven crates, report as artifact, never fails the run) |
| `.cargo/mutants.toml` | `additional_cargo_args = ["--locked"]`, `timeout_multiplier = 3`, `minimum_test_timeout = 60`; no per-mutant exclusion (D-49) |

## 6. Decisions

| D-n | Decision | Alternative rejected | Reason |
| --- | --- | --- | --- |
| D-32 | Lints that are clean on every target are denied in `[workspace.lints]`; lints that apply to library code only run in a lint ratchet with a per-file baseline. | Per-crate `#![deny]` attributes | Workspace lints cannot differ by target, and the `guardrails` chain may not edit product code. |
| D-33 | A baseline or allow-list entry is a maximum; a check passes when the violation is gone, and the last chain (`ratchet`) tightens every entry. | Each chain edits the baseline | Parallel chains share no file. |
| D-34 | Baselines live in `crates/archtest/baselines/`. | `.github/` | A product chain may edit them; `.github/workflows/` and `.devteam/` stay with the integrator. |
| D-35 | T0 tests the changed crates and `pt-archtest`; dependents are tested at T1. | T0 tests reverse dependents | `pt-core` has 17 dependents; a `pt-live` run alone takes 82 s warm. |
| D-36 | `clippy::arithmetic_side_effects`, `missing_docs`, `must_use_candidate` are not enforced. | Enforce with a baseline | 151, 567 and 81 findings; decimal overflow is bounded at the boundaries instead (D-38). |
| D-37 | `clippy::missing_errors_doc` findings (143) stay allow-listed; new public fallible functions must document errors. | Document all 143 in this design | No behaviour gain; the ratchet stops growth. |
| D-38 | Decimal overflow is bounded by `MAX_PRICE` = 10 000 000 in `Price::new`, `MAX_SHARES` = 1 000 000 000 in `OrderIntent::new`, and an upper bound of 1 000 000 000 000 on `backtest.initial_capital` and `risk.max_order_notional`. | Checked arithmetic at every site | `Decimal` holds 7.9e28; the product of the three bounds stays below it. |
| D-39 | `data.max_requests_per_minute` must be 1 to 200. | No upper bound | S2-C22: the Basic plan allows 200 per minute. |
| D-40 | The Alpaca client follows no redirect; a 3xx reply is `AlpacaError::Rejected` with that status. | Follow same-host redirects | The key headers `APCA-API-KEY-ID` and `APCA-API-SECRET-KEY` are forwarded by the HTTP library on a redirect. |
| D-41 | Every Alpaca request has a global timeout of 30 s; a timeout is `AlpacaError::Transport` and follows the existing transport-error rules (an order POST is not sent again). | No timeout; per-phase timeouts | A silent peer holds the run lock without end; one number is enough for daily bars. |
| D-42 | The six alert codes written with `Store::record_alert` in `pt-live` go through `Alerter::alert`; a failed store write of an alert is reported on stderr and does not fail the run, as for every other code. | Keep the direct store write and add a webhook call | One path for log, webhook, scrubbing and the `delivered` flag. |
| D-43 | Readiness of a rebalance requires, besides the reference-date bar, an adjusted close on the signal date for every universe symbol and the risk-free symbol. | Check inside the strategy | `decisions.md` Q2; the strategy stays free of storage code. |
| D-44 | `cancel-open` and `flatten` do not take the run lock; this is pinned by a test. | Take the lock | The kill switch must work while a run is stuck (S1-R61). |
| D-45 | Order side text has two definitions: `pt_core::types::Side` and `crates/gate/src/gate.rs`. | `pt-gate` depends on `pt-core` | `pt-gate` has no workspace dependency (boundary test). |
| D-46 | `AuthContext`, `Facts` (four `bool` fields each) and `DecisionRow.status: String` keep their shape. | Enums | 61 and 22 struct literals in tests; allow-listed in the lint baseline, status text shared as constants. |
| D-47 | `MarketView::adv_shares` keeps `f64`; the float and cast findings in `crates/core/src/view.rs`, `crates/data/src/view.rs` and `crates/engine/src/broker.rs` stay allow-listed. | Decimal ADV | The trait is implemented and called in six crates and feeds the float cost model. |
| D-48 | `StoreView` and `MemoryView` stay two implementations, compared by a property test. | One shared implementation | The store view selects point-in-time versions in SQL. |
| D-49 | A missed mutant is closed by a test; a mutant that no test can catch is removed by rewriting the expression. `.cargo/mutants.toml` holds no per-mutant exclusion. | An exclusion list | Parallel chains share no file; the diff-scoped gate needs no list. |
| D-50 | The gated mutation job covers changed lines of the seven crates named in `decisions.md` Q5 (`pt-core`, `pt-engine`, `pt-portfolio`, `pt-risk`, `pt-gate`, `pt-live`, `pt-store`) and fails on a missed mutant only; a timed-out mutant is listed. The weekly run covers the same crates in full as a report. | All 19 crates gated; timeouts fail the job | A crate outside the list would block a chain on old mutants; a mutant that stops a loop from ending is caught by the timeout. |
| D-51 | The coverage job runs without the ignored wall-clock tests; floors are the measured baseline minus 1 point. | Run ignored tests under instrumentation | The time limits do not hold under instrumentation. |
| D-52 | Every product chain is ordered after `flatten-proxy`. | Parallel with the first product wave | `CI_GATE=1` blocks landing on the Linux-only failure of `crates/live/tests/flatten.rs`. |
| D-53 | Property tests are added in two serial chains that own `Cargo.lock`; each step adds the dev-dependency to one crate together with its first property test. | One step for all manifests | `unused_deps.rs` rejects a dev-dependency without a use. |
| D-54 | Actions stay pinned by tag (`@v4`). | Commit SHA pins | No secret and a read-only token. |
| D-55 | The traceability test ignores requirement IDs above R-551 until the `ratchet` chain removes that allowance. | Cite before building | The design lands before its chains. |
| D-56 | `ingest::raw_start` keeps its fallback (fetch from `data.start`) when the calendar or a symbol cannot be read; `to_f64(..).unwrap_or(0.0)` in `pt-shadow` stays. | Typed errors | The fallback only widens the fetch; no failing input for the conversion is known. |
| D-57 | Two local tiers: `CHECK_T0` (format, clippy, lint ratchet, tests of the changed crates) with `T0_BUDGET=300`, and `CHECK_T1` (full check) with `T1_BUDGET=900`. | The defaults 120 and 600 | Measured: 424 s cold for the present full check before the ratchet pass; 82 s warm for the tests of `pt-live` alone. |
| D-58 | Dependency audit, secret scan, coverage floors, changed-line mutation testing, `shellcheck` and the release build run at T2 only. | In `CHECK_T1` | They need the network or minutes, and the tools are not part of the toolchain. |
| D-59 | `CI_GATE=1`: a chain lands only after its CI run passes. | Local checks only | `decisions.md` Q4. |
| D-60 | T3 runs weekly and on every push to `main`. | Nightly | `decisions.md` "CI"; the default branch changes only at landings. |
| D-61 | `[profile.dev]` sets `debug = "line-tables-only"`; the test profile inherits it. | Full debug information | 448 test binaries are linked per run; backtraces keep file and line. |
| D-62 | Each `archtest` rule of `standards.md` is one test function in `crates/archtest/tests/`, grouped by subject in new files, built on shared scan helpers in the `pt-archtest` library. | One file per rule | Nine existing files repeat the same helpers. |
| D-63 | The four wall-clock tests carry `#[ignore = "wall clock: T3"]`; their limits are unchanged. | Remove or loosen them | `decisions.md` "Tests". |
| D-64 | Mock fidelity is checked against the eight recorded fixtures of `crates/alpaca/tests/fixtures/`: every key of a mock reply exists in the fixture with the same JSON type. The owner runs `trader doctor` after each Alpaca-facing chain. | A CI job with paper keys | `decisions.md` Q6: CI holds no secret. |
| D-65 | A refactor is accepted by a count (lint ratchet `--count`, or a text count) together with the existing tests of the touched crate passing unchanged. | New behavioural tests per refactor | The behaviour is already specified by R-001 to R-551. |
| D-66 | The mutation baseline of `pt-store` and `pt-live` is taken per file by the first run of each mutant step and by the T3 job; their requirements are one per source file. | Finish both runs during design | Estimated 4 to 6 hours on the design machine; the five other packages are measured in full. |

## 7. Testing

| Component | Level | Contents |
| --- | --- | --- |
| Z | Architecture tests in `crates/archtest/tests/`; each new mechanism is shown to fail on a temporary violation (commit body) | Sections 3 of `standards.md` |
| A, B, I, J, K, M, N | Integration tests per topic in `crates/<crate>/tests/`; property tests in `prop_*.rs` | Invariants, bounds, error values, missed mutants |
| D | Integration tests on an in-memory store and on a file database created at schema version 5 | Triggers, upgrade, decode errors, idempotent upsert |
| E | Loopback listener tests (`crates/alpaca/tests/common`) | Redirect, timeout, parser property test |
| F | Mock server over loopback against `crates/alpaca/tests/fixtures/*.json` | Reply shape |
| G | In-memory store against `MemoryView` | Differential property test |
| O | `pt-mock-alpaca` and an in-memory store, fake keys | Readiness, alerts with a loopback webhook, missed mutants |
| R | The `trader` binary against `pt-mock-alpaca`, temporary directories | Kill switch with the run lock held, wiring |
| H, P, Q, V | Existing tests unchanged; lint counts | Behaviour preserved |

Property tests: `ProptestConfig { cases: 256, rng_seed: RngSeed::Fixed(<u64>), failure_persistence: Some(Box::new(FileFailurePersistence::WithSource("proptest-regressions"))), ..ProptestConfig::default() }`; regression files are committed.

The full check (T1) runs: `cargo fmt --all --check`; `cargo clippy --workspace --all-targets --locked -- -D warnings`; `bash .github/scripts/lint-ratchet.sh`; `cargo test --workspace --locked` (wall-clock tests ignored); `cargo build --workspace --locked`; the README and tracked-PDF tests of the present `CHECK`.

T2 (CI, gates landing): T1; `cargo deny`; `gitleaks`; coverage floors; mutation testing of changed lines; `shellcheck`; one `--release` build; T0 at every step commit. T3 (scheduled and on `main`): the ignored wall-clock tests; the full mutation run.

## 8. Findings

### 8.1 Ranked findings

Severity: 1 = can lose money, leak a credential or hide a failure; 2 = can stop or mislead a run; 3 = maintainability; 4 = recorded, no change.

| # | Sev | Finding | Evidence | Disposition | Requirements |
| --- | --- | --- | --- | --- | --- |
| 1 | 1 | The Alpaca client follows up to 10 redirects and forwards the key headers to the target. | `crates/alpaca/src/http.rs`: agent built without `max_redirects`; the webhook agent in `crates/ops/src/alert.rs` sets 0 | Fix (D-40) | R-608, R-609 |
| 2 | 1 | The Alpaca client has no timeout; a silent peer blocks the run while it holds the run lock. | Same agent: no `timeout_global` | Fix (D-41) | R-610, R-611 |
| 3 | 1 | A late rebalance whose signal-date bar is missing drops the symbol and plans orders without it. | `crates/live/src/rebalance.rs`: readiness checks `exec_bar(symbol, ref_date)` only | Fix (D-43) | R-639 to R-642 |
| 4 | 1 | Six alert codes never reach the log or the webhook and are not scrubbed: `data_not_ready`, `late_rebalance_skipped`, `asset_missing`, `not_tradable`, `incomplete_fill`, `order_abandoned`. | `Store::record_alert` called directly in `rebalance.rs` (4) and `settle.rs` (2) | Fix (D-42) | R-643 to R-645 |
| 5 | 2 | Two flatten tests fail on Linux with `Connection reset by peer`. | `crates/live/tests/flatten.rs`: the hand-written proxy closes the client socket without `Connection: close`; the pooled connection is reused | Fix in test code | R-637 |
| 6 | 2 | `data.max_requests_per_minute` is ignored and not range-checked. | `crates/cli/src/wiring.rs`: `const REQUESTS_PER_MINUTE: u32 = 180` | Fix (D-39) | R-593, R-658 |
| 7 | 2 | Library code can panic: 4 `expect`, 45 indexing sites. | Section 8.3 | Fix outside the hot-path exceptions | R-592, R-596, R-613, R-616, R-617, R-627, R-628, R-654, R-657, R-664 |
| 8 | 2 | No upper bound on price, quantity, capital or order notional; decimal multiplication can overflow and panic. | `Price::new`, `OrderIntent::new`, `crates/config/src/config.rs` | Fix (D-38) | R-587, R-588, R-594, R-620 |
| 9 | 2 | `decisions`, `order_events` and `alerts` can be updated or deleted. | Triggers exist for four tables only (`0004`, `0005`) | Fix, migration `0006` | R-600, R-601 |
| 10 | 2 | Whether the kill switch takes the run lock is unspecified. | `crates/cli/src/cmd_kill.rs` | Pin (D-44) | R-661 |
| 11 | 2 | Missed mutants in the seven money and order-path crates; `pt-store` and `pt-live` not yet measured. | Section 8.4 | One test requirement per file (D-49, D-66) | R-589, R-665 onward |
| 12 | 2 | Error paths without a test in the seven crates. | 110 uncovered lines, section 8.2 | Tests for decode, overflow and owner-file errors | R-590, R-604, R-620, R-621, R-631, R-636 |
| 13 | 3 | Order side text is written in 7 files, decision status text in 2, run status names in 2, the flatten id outside `ids.rs`. | `"buy"`, `"sell"`: engine `decision.rs`, gate `gate.rs`, live `first_order.rs`, `killswitch.rs`, `rebalance.rs`, `submit.rs`, store `trading.rs` | One definition each (D-45) | R-586, R-602, R-603, R-629, R-646, R-648, R-651, R-653, R-655, R-662 |
| 14 | 3 | Broker rejection is classified by `matches!(status, 403 \| 422)` in two files instead of `AlpacaError::is_order_reject`. | `crates/live/src/submit.rs`, `killswitch.rs`; the method has no caller | Refactor | R-647 |
| 15 | 3 | Five functions are longer than 100 lines. | `rebalance` 181, `flatten` 151, config `validate` 139, `upsert_bars` 112, mock `routes.rs` 191 | Split the four library functions; the mock is exempt | R-595, R-605, R-649 |
| 16 | 3 | Duplicated code: `percent_encode` (2), canonical hash writers (2), `TsmomParams` from config (4), `Alerter::new` (2), `LiveContext` (2), architecture-test helpers (9), first-order side parsing (3). | Named files | One definition each | R-580, R-597, R-612, R-646, R-659, R-660, R-663 |
| 17 | 3 | 43 `as` casts in library code. | Section 8.3 | Removed except in `crates/stats/src/pbo.rs` and the three ADV files (D-47) | R-613, R-617, R-623, R-628, R-634, R-650, R-654, R-657, R-664 |
| 18 | 3 | One bare decimal rounding. | `crates/engine/src/cost.rs:87` `round_dp` | Named strategy, same result | R-630 |
| 19 | 3 | Two float `==` comparisons. | `crates/stats/src/normal.rs:52`, `pbo.rs:175` | Tolerance or `total_cmp` | R-634 |
| 20 | 3 | Wall-clock assertions run in the deterministic check. | Four test files, section 3 | `#[ignore]`, T3 | R-606, R-624, R-632, R-656 |
| 21 | 3 | No property test, coverage measurement, mutation testing, dependency audit or secret scan. | `.github/workflows/ci.yml`: jobs `check` and `steps` only | Added | R-552 to R-579, R-584, R-585, R-591, R-598, R-599, R-607, R-615, R-618, R-619, R-622, R-625, R-626, R-633, R-635, R-638 |
| 22 | 3 | The mock broker's reply shapes are not compared with the recorded fixtures. | `crates/mock-alpaca/tests/` | Fixture-shape test | R-614 |
| 23 | 3 | `LiveError::FirstOrderExhausted` has no use. | `crates/live/src/error.rs:30` | Removed | R-652 |
| 24 | 4 | `AuthContext` and `Facts` hold four `bool` fields; `AuthContext { halted: false, risk_reducing: false, .. }` is fixed in `cycle.rs`. | `crates/gate/src/gate.rs:30`, `status.rs:7` | Kept (D-46) | - |
| 25 | 4 | `reconcile` reads every order since the epoch on each run; adjusted bars are refetched from `data.start`. | `crates/live/src/reconcile.rs`, `crates/data/src/ingest.rs` | Kept: bounded by the request timeout; a change alters the request sequence | - |
| 26 | 4 | `raw_start` swallows two errors; `to_f64(..).unwrap_or(0.0)` in `pt-shadow`. | `crates/data/src/ingest.rs:70,82`, `crates/shadow/src/daily.rs:174`, `slippage.rs:27` | Kept (D-56) | - |
| 27 | 4 | `put_equity_snapshot`, `put_shadow_day`, `put_slippage` replace rows. | `crates/store/src/` | Kept: derived tables (`standards.md` precedence 7) | - |
| 28 | 4 | `StoreView` repeats `MemoryView` logic. | `crates/data/src/view.rs`, `crates/core/src/view.rs` | Kept, compared by a property test (D-48) | R-615 |
| 29 | 4 | `submitted_at` page-boundary tie, sub-second instants, the stale remote `integration/paper-trader`. | `decisions.md` | Out of scope | - |

### 8.2 Line coverage baseline and floors

448 test binaries, none failed. Total 8569 lines, 8100 covered, 94.53 %.

| Package | Lines | Covered | Baseline % | Floor % |
| --- | --- | --- | --- | --- |
| `pt-alpaca` | 634 | 565 | 89.12 | 88.12 |
| `pt-calendar` | 71 | 70 | 98.59 | 97.59 |
| `pt-cli` | 789 | 743 | 94.17 | 93.17 |
| `pt-config` | 427 | 423 | 99.06 | 98.06 |
| `pt-core` | 144 | 143 | 99.31 | 98.31 |
| `pt-data` | 534 | 493 | 92.32 | 91.32 |
| `pt-engine` | 539 | 514 | 95.36 | 94.36 |
| `pt-gate` | 249 | 243 | 97.59 | 96.59 |
| `pt-live` | 1281 | 1204 | 93.99 | 92.99 |
| `pt-mock-alpaca` | 669 | 633 | 94.62 | 93.62 |
| `pt-ops` | 275 | 266 | 96.73 | 95.73 |
| `pt-portfolio` | 124 | 111 | 89.52 | 88.52 |
| `pt-risk` | 74 | 74 | 100.00 | 99.00 |
| `pt-shadow` | 423 | 385 | 91.02 | 90.02 |
| `pt-stats` | 363 | 352 | 96.97 | 95.97 |
| `pt-store` | 1213 | 1155 | 95.22 | 94.22 |
| `pt-strategy` | 195 | 193 | 98.97 | 97.97 |
| `pt-validate` | 461 | 432 | 93.71 | 92.71 |
| `pt-vector` | 104 | 101 | 97.12 | 96.12 |

### 8.3 Lint baseline (library code, `pt-mock-alpaca` and `pt-archtest` excluded)

| Lint | Findings | Files | After this design |
| --- | --- | --- | --- |
| `clippy::unwrap_used`, `clippy::panic`, `clippy::unreachable`, `clippy::string_slice` | 0 | 0 | 0 |
| `clippy::expect_used` | 4 | 3 | 0 |
| `clippy::indexing_slicing` | 45 | 13 | `crates/stats/src/pbo.rs` 14, `crates/vector/src/vector.rs` 9 (hot-path exceptions) |
| `clippy::let_underscore_must_use` | 6 | 4 | `crates/cli/src/wiring.rs` 1, `crates/config/src/hash.rs` 2 |
| `clippy::float_arithmetic` outside the exempt paths | 6 | 4 | `crates/core/src/view.rs`, `crates/data/src/view.rs`, `crates/engine/src/broker.rs`, `crates/ops/src/report.rs` (D-47) |
| `clippy::float_cmp` | 2 | 2 | 0 |
| `clippy::as_conversions` | 43 | 23 | `crates/stats/src/pbo.rs` 8, `crates/core/src/view.rs` 2, `crates/data/src/view.rs` 2, `crates/engine/src/broker.rs` 1, `crates/cli/src/cmd_ops.rs` 1 |
| `clippy::missing_errors_doc` | 143 | 63 | unchanged (D-37) |
| `clippy::missing_panics_doc` | 2 | 2 | at most 2 |
| `missing_debug_implementations` | 3 | 3 | unchanged |
| `clippy::too_many_lines` | 4 | 4 | 0 |
| `clippy::struct_excessive_bools` | 2 | 2 | 2 (D-46) |
| `clippy::wildcard_enum_match_arm` | 7 | 6 | unchanged |
| `clippy::print_stdout`, `clippy::print_stderr` outside the exempt paths | 0 | 0 | 0 |

Architecture-test allow-list entries that stay after the `ratchet` chain: ST-16 `crates/gate/src/gate.rs` (D-45); ST-02 none; ST-06 none; ST-07 none; ST-36 none; ST-39 none.

### 8.4 Mutation baseline

`cargo mutants -p <package>` on the baseline, minimum test timeout 60 s, three jobs.

| Package | Mutants | Caught | Missed | Timeout | Unviable |
| --- | --- | --- | --- | --- | --- |
| `pt-core` | 47 | 34 | 1 | 0 | 12 |
| `pt-portfolio` | 66 | 54 | 11 | 0 | 1 |
| `pt-risk` | 65 | 57 | 6 | 0 | 2 |
| `pt-gate` | 69 | 57 | 4 | 0 | 8 |
| `pt-engine` | 152 | 121 | 15 | 0 | 16 |
| Total (five packages) | 399 | 323 | 37 | 0 | 39 |
| `pt-store` | 234 | not measured | not measured | not measured | not measured |
| `pt-live` | 254 | not measured | not measured | not measured | not measured |

`pt-store` and `pt-live` were not measured at design time: every mutant relinks 40 and 79 test binaries, and the two runs were stopped after 14 of 234 and 0 of 254 mutants. Their generated mutants per file (`cargo mutants --list`), one requirement per file (D-66):

| Requirement | File | Mutants generated |
| --- | --- | --- |
| R-675 | `crates/store/src/codec.rs` | 3 |
| R-676 | `crates/store/src/db.rs` | 16 |
| R-677 | `crates/store/src/market.rs` | 44 |
| R-678 | `crates/store/src/ops.rs` | 66 |
| R-679 | `crates/store/src/shadow.rs` | 6 |
| R-680 | `crates/store/src/trading.rs` | 99 |
| R-681 | `crates/live/src/adopt.rs` | 4 |
| R-682 | `crates/live/src/cycle.rs` | 28 |
| R-683 | `crates/live/src/first_order.rs` | 30 |
| R-684 | `crates/live/src/halts.rs` | 3 |
| R-685 | `crates/live/src/ids.rs` | 6 |
| R-686 | `crates/live/src/killswitch.rs` | 29 |
| R-687 | `crates/live/src/lock.rs` | 1 |
| R-688 | `crates/live/src/rebalance.rs` | 26 |
| R-689 | `crates/live/src/reconcile.rs` | 13 |
| R-690 | `crates/live/src/settle.rs` | 61 |
| R-691 | `crates/live/src/slots.rs` | 10 |
| R-692 | `crates/live/src/snapshot.rs` | 18 |
| R-693 | `crates/live/src/status.rs` | 4 |
| R-694 | `crates/live/src/submit.rs` | 21 |

`crates/engine/src/cost.rs` is reported from a second run of that file alone: the first run listed 7 timeouts while two other mutation runs shared the machine; alone it listed none (43 caught, 6 missed, 2 unviable).

Missed mutants. Each file is one requirement.

| Requirement | File | Line:column | Mutant |
| --- | --- | --- | --- |
| R-589 | `crates/core/src/types.rs` | 42:9 | replace <impl fmt::Display for Symbol>::fmt -> fmt::Result with Ok(Default::default()) |
| R-665 | `crates/portfolio/src/orders.rs` | 67:28 | replace > with >= in plan_orders |
| R-665 | `crates/portfolio/src/orders.rs` | 68:27 | replace > with >= in plan_orders |
| R-665 | `crates/portfolio/src/orders.rs` | 68:39 | replace < with <= in plan_orders |
| R-665 | `crates/portfolio/src/orders.rs` | 68:65 | replace > with >= in plan_orders |
| R-666 | `crates/portfolio/src/weights.rs` | 59:20 | replace < with <= in target_weights |
| R-666 | `crates/portfolio/src/weights.rs` | 63:30 | replace && with \|\| in target_weights |
| R-666 | `crates/portfolio/src/weights.rs` | 63:37 | replace > with >= in target_weights |
| R-666 | `crates/portfolio/src/weights.rs` | 63:43 | replace && with \|\| in target_weights |
| R-666 | `crates/portfolio/src/weights.rs` | 76:31 | replace && with \|\| in target_weights |
| R-666 | `crates/portfolio/src/weights.rs` | 76:43 | replace > with >= in target_weights |
| R-666 | `crates/portfolio/src/weights.rs` | 90:27 | replace > with >= in target_weights |
| R-667 | `crates/risk/src/halts.rs` | 31:13 | replace > with >= in check_equity |
| R-667 | `crates/risk/src/halts.rs` | 36:13 | replace > with >= in check_equity |
| R-668 | `crates/risk/src/pretrade.rs` | 75:36 | replace < with <= in check_orders |
| R-668 | `crates/risk/src/pretrade.rs` | 75:69 | replace * with / in check_orders |
| R-668 | `crates/risk/src/pretrade.rs` | 99:63 | replace > with >= in check_orders |
| R-668 | `crates/risk/src/pretrade.rs` | 99:82 | replace * with + in check_orders |
| R-669 | `crates/gate/src/gate.rs` | 102:13 | delete match arm (Stage::Backtest, _) in Gate::allows |
| R-669 | `crates/gate/src/gate.rs` | 167:43 | replace > with >= in Gate::authorize_kill_switch |
| R-669 | `crates/gate/src/gate.rs` | 168:42 | replace < with <= in Gate::authorize_kill_switch |
| R-670 | `crates/gate/src/owner.rs` | 95:29 | replace \|\| with && in to_date |
| R-671 | `crates/engine/src/broker.rs` | 68:54 | replace > with >= in SimBroker::impact_inputs |
| R-671 | `crates/engine/src/broker.rs` | 74:72 | replace - with + in SimBroker::impact_inputs |
| R-671 | `crates/engine/src/broker.rs` | 74:72 | replace - with / in SimBroker::impact_inputs |
| R-672 | `crates/engine/src/cost.rs` | 43:37 | replace > with >= in fill_cost |
| R-672 | `crates/engine/src/cost.rs` | 74:22 | replace > with < in decimal_sqrt |
| R-672 | `crates/engine/src/cost.rs` | 74:22 | replace > with == in decimal_sqrt |
| R-672 | `crates/engine/src/cost.rs` | 74:22 | replace > with >= in decimal_sqrt |
| R-672 | `crates/engine/src/cost.rs` | 75:11 | replace / with % in decimal_sqrt |
| R-672 | `crates/engine/src/cost.rs` | 75:11 | replace / with * in decimal_sqrt |
| R-673 | `crates/engine/src/decision.rs` | 152:5 | replace f64_json -> serde_json::Value with Default::default() |
| R-673 | `crates/engine/src/decision.rs` | 156:5 | replace float_map_json -> serde_json::Value with Default::default() |
| R-673 | `crates/engine/src/decision.rs` | 163:5 | replace reasons_json -> serde_json::Value with Default::default() |
| R-674 | `crates/engine/src/simulate.rs` | 91:17 | replace < with <= in simulate |
| R-674 | `crates/engine/src/simulate.rs` | 91:17 | replace < with == in simulate |
| R-674 | `crates/engine/src/simulate.rs` | 132:34 | replace < with <= in simulate |
