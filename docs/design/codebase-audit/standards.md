# codebase-audit: standards

Stage 2 of the design. Built from the reference digest, the standards registry, the code on `main` at `0708e82` and `decisions.md`.

Revision 2026-11-30 (gap closure, `decisions.md` Q7 to Q9): ST-13, precedence row 8 and section 5.2 changed. Code read for the revision: `chain/codebase-audit/skeleton` at `39eeabb`. No standard was added or removed.

Revision 2026-12-01 (`decisions.md` Q10): section 5.2 gained `try_alert` and `reply_next`.

Revision 2026-12-01 (wave-3 gap closure, `decisions.md` Q11): precedence rows 5 and 9 changed or added. Code read for the revision: `integration/codebase-audit` at `81253b7`. No standard was added or removed. No new item needs an exception: the revision adds no `pub fn`.

Revision 2026-12-01 (second gap closure, `decisions.md` "Revision 2026-12-01 (second)"): ST-31 and ST-32 added, both with `review` enforcement; precedence row 3 changed; precedence row 10 added. Code read for the revision: `integration/codebase-audit` at `1b50b28`, `chain/codebase-audit/risk-overflow` at `bd95f59`, `chain/codebase-audit/live-rebalance` at `70044ca`, `chain/codebase-audit/capture` at `634ad2e`. No standard was removed. No new item needs an exception: the revision adds no `pub fn` and no source change.

## 1. Languages and domain

| Item | Value |
| --- | --- |
| Languages | Rust 2021 on toolchain 1.100.0; SQL (SQLite dialect) in `crates/store/migrations/`; TOML for config, owner file and manifests |
| Domains | Financial calculation and trading (paper venue only); data pipeline (bar ingest); numerical and scientific (statistics) |
| Not in scope | Python, shell scripts, any live endpoint |

## 2. Standards selected

| Standard | Source | Used for |
| --- | --- | --- |
| Digest items S1-X10, S1-R55, S1-R56, S1-R57, S1-X08, S1-X12, S1-R45, S1-R46, S1-R47, S1-X13, S1-R65, S1-X15, S2-X03, S2-X07, S2-I02 | `docs/reference/digest/cards/architecture.md`, `cards/data-storage.md`, `cards/paper-validation.md`, `cards/alpaca-paper.md`, `cards/owner-scope.md` | Decimal money, newtypes, injected clock, strategy isolation, risk gate placement, idempotent orders, append-only records, credentials, paper-only venue |
| Rust API Guidelines | registry, row Rust | Conversions, `Debug` on public types, error types |
| Rust Style Guide | registry, row Rust | `rustfmt` defaults |
| Clippy `pedantic` subset: `cast_possible_wrap`, `cast_possible_truncation`, `cast_sign_loss`; Clippy `restriction` subset: `unwrap_used`, `expect_used`, `panic`, `unreachable`, `todo`, `unimplemented` | registry, row Rust; `decisions.md` "Standards" | Overflow and unchecked failure paths |
| "Financial calculation and trading" | registry, domain table | Decimal arithmetic, explicit rounding mode, UTC instants, idempotent submission, audit trail |
| "Numerical and scientific" | registry, domain table | Stated tolerances, reproducible seeds |
| "Data pipelines" | registry, domain table | Restartable stages, no silent row loss |
| "SQL: migrations forward-only" | registry, row SQL | Additive migrations |
| "Security-sensitive services": dependency audit and secret scan at T2 | registry, domain table | `cargo-deny`, secret scan |
| CWE-400 (uncontrolled resource consumption) | research, cwe.mitre.org; `ureq` 3.5 `Timeouts::default()` has every limit `None` | A total timeout on every HTTP agent |
| `CLAUDE.md` conventions | repository | Toolchain pin, `rustfmt`, Clippy with warnings denied, no `unsafe`, decimals, one error enum per crate |
| Default style rules | registry, "Default style" | Rows ST-08 to ST-17, ST-31, ST-32 |

## 3. Rules

Pure modules (ST-08, ST-09): every file under `crates/core/src` except `clock.rs`; every file under `crates/calendar/src`, `crates/strategy/src`, `crates/portfolio/src`, `crates/risk/src`, `crates/engine/src`, `crates/vector/src` and `crates/stats/src`.

Money files (ST-01): `crates/core/src/money.rs`, `crates/core/src/cost.rs`, `crates/engine/src/book.rs`, `crates/store/src/trading.rs`, `crates/store/src/codec.rs`, `crates/risk/src/pretrade.rs`, `crates/risk/src/halts.rs`, `crates/vector/src/vector.rs`, `crates/portfolio/src/orders.rs`, `crates/live/src/settle.rs`, `crates/live/src/reconcile.rs`, `crates/live/src/snapshot.rs`, `crates/live/src/submit.rs`, `crates/live/src/killswitch.rs`, `crates/live/src/first_order.rs`, `crates/alpaca/src/account.rs`, `crates/alpaca/src/activities.rs`, `crates/alpaca/src/orders_read.rs`, `crates/alpaca/src/orders_write.rs`.

| ID | Rule | From | Enforcement |
| --- | --- | --- | --- |
| ST-01 | A money file holds no `f32` or `f64` token, except inside `Price::from_f64_shortest`. | S1-X10, S1-R55, `CLAUDE.md`, registry financial | archtest: no money file contains the token `f32` or `f64` outside the body of `from_f64_shortest` |
| ST-02 | A decimal is rounded only with a named rounding mode. | registry financial | archtest: no file under `crates/*/src` contains `.round_dp(` |
| ST-03 | A stored instant is RFC 3339 UTC with the `Z` suffix, written by the one helper of its store module. | registry financial | review: a diff adds `to_rfc3339` under `crates/store/src` |
| ST-04 | An order is posted only by code that first stored it as `Intent` and looked its client order id up at the broker. | S1-R46, registry financial | archtest: `submit_order(` is called in exactly `crates/live/src/submit.rs` and `crates/live/src/killswitch.rs` |
| ST-05 | An order's state changes only through `Store::set_order_state`, which writes the event row in the same transaction. | S1-R47, registry financial | archtest: the text `UPDATE orders SET state` occurs once under `crates/store/src`, in `trading.rs` |
| ST-06 | The tables `bars`, `fills`, `ledger_entries`, `asset_snapshots` and `order_events` are append-only. | S1-X13, S1-R65, S1-R47 | archtest: an `UPDATE` and a `DELETE` against each listed table through `Store::execute_raw` return an error |
| ST-07 | A numbered migration file is never edited after it has landed. | registry SQL | review: a diff modifies an existing file under `crates/store/migrations/` |
| ST-08 | A pure module imports no I/O, clock, environment or randomness. | default style; S1-R56, S1-X08, S1-X12 | archtest: no pure module contains `std::fs`, `std::net`, `std::env`, `std::process`, `std::thread`, `Utc::now`, `Instant::now`, `SystemTime`, `rusqlite` or `ureq` |
| ST-09 | A pure module holds no global or interior-mutable state. | default style; S1-R57 | archtest: no pure module contains `static mut`, `OnceLock`, `LazyLock`, `Mutex`, `RwLock`, `RefCell`, `Cell<`, `thread_local!` or `Atomic` |
| ST-10 | Library and binary code holds no panicking call. | default style; old architecture section 10 | lint: `clippy::unwrap_used`, `clippy::expect_used`, `clippy::panic`, `clippy::unreachable`, `clippy::todo`, `clippy::unimplemented` denied on `--lib --bins` |
| ST-11 | A `Result` is never discarded without a stated reason. | default style | review: a diff adds `let _ =` or `.ok();` under `crates/*/src` |
| ST-12 | An integer cast cannot wrap, truncate or lose the sign. | Clippy `pedantic`; `decisions.md` "Finding rule" (overflow) | lint: `clippy::cast_possible_wrap`, `clippy::cast_possible_truncation`, `clippy::cast_sign_loss` denied on `--lib --bins` |
| ST-13 | A new public function takes no `bool` parameter and no two adjacent parameters of one primitive type that mean different things, except the items of section 5.2. | default style; S1-R55 | review: a diff adds a `pub fn` under `crates/*/src` with a `bool` parameter or two adjacent `u64`, `i64`, `f64`, `&str` or `String` parameters, and the function is not listed in section 5.2 |
| ST-14 | A loop that only maps, filters or folds is written as an iterator chain. | default style | review: a diff adds a `for` loop whose body is one `push`, one `insert` or one `+=` |
| ST-15 | A new trait, generic helper or shared helper function has two callers or a requirement that names it. | default style | review: a diff adds a `trait`, a generic `fn` or a `pub(crate) fn` |
| ST-16 | No macro definition and no procedural-macro dependency is added. | default style | review: a diff adds `macro_rules!` or a `proc-macro` crate to a manifest |
| ST-17 | A change made for speed states a before and an after measurement. | default style | review: a diff changes a file named in section 5 or a commit subject contains "speed", "fast" or "perf" |
| ST-18 | A crate declares at most one error enum, in `src/error.rs`, deriving `thiserror::Error`. | `CLAUDE.md` | archtest: every `enum <Name>Error` under `crates/*/src` is in that crate's `error.rs`, one per crate, with `Error` in its derive list |
| ST-19 | Source is formatted with `rustfmt` defaults. | Rust Style Guide; `CLAUDE.md` | lint: `cargo fmt --all --check` |
| ST-20 | Clippy's default set reports nothing on any target. | `CLAUDE.md` | lint: `cargo clippy --workspace --all-targets --locked -- -D warnings` |
| ST-21 | No `unsafe` code. | `CLAUDE.md` | lint: `[workspace.lints.rust] unsafe_code = "forbid"` |
| ST-22 | A new public type derives `Debug`; a type that holds a key prints `***`. | Rust API Guidelines C-DEBUG; S1-X15 | review: a diff adds a `pub struct` or `pub enum` under `crates/*/src` |
| ST-23 | No source file names a live trading host. | S2-X03, S2-X07, S2-I02 | archtest: no file under `crates/alpaca/src`, `crates/mock-alpaca/src`, `crates/data/src` contains `api.alpaca.markets` other than the paper and data hosts |
| ST-24 | Every dependency has a permissive licence, no known advisory and a crates.io source. | registry Rust and security | lint: `cargo deny check -W unmaintained licenses advisories bans sources` |
| ST-25 | No secret is committed. | S1-X15, `CLAUDE.md`, registry security | lint: `gitleaks detect` over the tree and the branch history |
| ST-26 | A test that sleeps or asserts on elapsed time runs only at T3. | registry numerical (reproducible); old architecture 7.3 | archtest: every test function under `crates/*/tests` whose body contains `.elapsed()` or `thread::sleep` carries `#[ignore` |
| ST-27 | A property test runs a fixed number of cases from a fixed seed and writes no file. | registry numerical (reproducible seeds); S1-R56 | archtest: every file under `crates/*/tests` that contains `proptest` obtains its runner from `crates/validate/tests/common/prop.rs` |
| ST-28 | A floating-point result is compared within a named tolerance. | registry numerical | review: a diff adds `assert_eq!` or `==` on an `f64` under `crates/*/tests` |
| ST-29 | Every HTTP agent has a total timeout. | CWE-400 | archtest: every `Agent::config_builder()` under `crates/*/src` is followed, before `.build()`, by `.timeout_global(Some(` |
| ST-30 | A statement that ignores a conflict ignores only the documented key. | registry data pipelines | review: a diff adds `OR IGNORE`, `OR REPLACE` or `DO NOTHING` under `crates/store/src` |
| ST-31 | Library and binary code builds an `OrderIntent` only through `OrderIntent::new`. | default style (illegal states unrepresentable); S1-R55 | review: a diff adds the text `OrderIntent {` under `crates/*/src` outside `crates/core/src/types.rs` |
| ST-32 | An item-level `allow` attribute names no lint of ST-10 or ST-12. | default style (errors as values); Clippy `pedantic` and `restriction` subsets of section 2 | review: a diff adds `#[allow(clippy::` under `crates/*/src` |

## 4. Precedence

Order: digest and `decisions.md`, then domain standard, then language standard, then default style.

| # | Conflict | Rule that won |
| --- | --- | --- |
| 1 | ST-13 against existing boundary types (`OrderSummary.side: String`, the four `bool` fields of `AuthContext`, `FirstOrderApproval.side: String`) | `decisions.md` Q2 and Q3: no interface changes; ST-13 applies to new items only |
| 2 | Registry "UTC instants with stated precision" against pin G-16 (second precision in `ops.rs`, insertion order breaks ties) | `decisions.md` "Pinned behaviours": G-16 stays |
| 3 | ST-10 against `pt-mock-alpaca`, a test double with seven `expect` calls | Domain use wins: the crate carries `#![allow(clippy::expect_used)]` in `crates/mock-alpaca/src/lib.rs`; a panic in the double fails the test that uses it. Once the six fix steps of R-552 have landed, no other file under `crates/*/src` holds an inner `#![allow(clippy::` attribute, the other files of the mock included (scan of step W11). An item-level `#[allow(clippy::` is outside that scan and under ST-32; the three at `1b50b28` name `too_many_arguments` (`crates/engine/src/simulate.rs`, `crates/store/src/ops.rs`) and `type_complexity` (`crates/mock-alpaca/src/server.rs`) |
| 4 | ST-10 and ST-12 against helper functions of integration tests, which use `expect` | The strict lints run on `--lib --bins` only; ST-20 still covers every target |
| 5 | Clippy `pedantic` and `restriction` lints not selected: `cast_precision_loss` (26 findings), `indexing_slicing` (57), `arithmetic_side_effects` (155), `float_cmp` (2), measured on `--lib --bins` at `0708e82` | Default style "Plain over clever": the findings are index and float code that is correct by construction; overflow is covered by requirements R-599, R-600, R-606 and R-646 and the property tests |
| 6 | ST-14 against accounting loops that update one book in order | Section 5 exceptions |
| 7 | Old architecture 7.3 "no random-number crate" against `decisions.md` "`proptest` is added as a dev-dependency only" | `decisions.md`; ST-27 keeps runs reproducible |
| 8 | ST-13 against `pt_data::capture::redact(file: &str, body: &str, scrub: &[String])`, built and reviewed in chain `skeleton` with two adjacent `&str` parameters | `decisions.md` Q8: the signature stays; section 5.2 lists the exception |
| 9 | ST-10 against `Price::notional`, an unchecked `Decimal` multiplication that panics above `Decimal::MAX` and that `clippy::panic` does not see (`arithmetic_side_effects` is not selected, row 5) | `decisions.md` Q11: the call in `crates/ops/src/report.rs` is replaced by a checked multiplication (R-606); `Price::notional` and its four other call sites (`crates/engine/src/book.rs`, `simulate.rs`, `cost.rs`, `crates/shadow/src/daily.rs`) are not changed |
| 10 | Default style "Illegal states unrepresentable" against `pt_core::types::OrderIntent`, whose public fields let a caller build a quantity of 0 or a leg outside 1 and 2 without `OrderIntent::new` | Row 1 applies: an existing boundary type is not changed. No file under `crates/*/src` other than `crates/core/src/types.rs` holds the text `OrderIntent {` at `bd95f59` and at `1b50b28`; ST-31 keeps it so. `check_orders` does not exempt a zero-quantity order (R-599) |

## 5. Exceptions

### 5.1 Local mutation

Local mutation behind a pure interface is allowed in these items only. Each has a measured budget.

| Item | File | Measurement |
| --- | --- | --- |
| `pbo_cscv` and `BlockStats` | `crates/stats/src/pbo.rs` | `crates/stats/tests/pbo_speed.rs`: 12,870 combinations on 2,520 by 20 in under 10 s |
| `simulate` and `Book` | `crates/engine/src/simulate.rs`, `crates/engine/src/book.rs` | `crates/engine/tests/backtest_speed.rs`: ten years of forty symbols in under 30 s |
| `vector_equity` | `crates/vector/src/vector.rs` | Same data set as `simulate` in the cross-check tests |
| `Store::fold_ledger` | `crates/store/src/trading.rs` | None: one pass over the ledger, not optimised |

### 5.2 Rule exceptions

A rule of section 3 does not apply to these items only. Each cites a decision.

| Rule | Item | File | Decision |
| --- | --- | --- | --- |
| ST-13 | `pt_data::capture::redact(file: &str, body: &str, scrub: &[String])` | `crates/data/src/capture.rs` | `decisions.md` Q8: the signature stays as built and reviewed |
| ST-13 | `pt_ops::Alerter::try_alert(.., code: &str, message: &str, ..)` | `crates/ops/src/alert.rs` | `decisions.md` Q10: same shape as the existing `alert` |
| ST-13 | `pt_mock_alpaca::MockAlpaca::reply_next(method: &str, path: &str, status, body)` | `crates/mock-alpaca/src/server.rs` | `decisions.md` Q10: test helper; the signature stays as the architecture fixes it |
