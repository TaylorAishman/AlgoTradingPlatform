# codebase-audit: standards

Inputs: `docs/reference/digest/`, `standards/registry.md` of devteam 0.7.0, the code on `main` at `e206255`, `decisions.md` of this design.

## 1. Languages and domain

| Item | Value |
| --- | --- |
| Product language | Rust 2021, toolchain 1.100.0 (`rust-toolchain.toml`) |
| Other languages | SQL (SQLite migrations in `crates/store/migrations/`), Bash (`CHECK_T0`, `CHECK_T1`, `.github/scripts/*.sh`), YAML (`.github/workflows/`), TOML (manifests, config) |
| Domain | Financial calculation and trading (paper trading only) |
| Secondary domains | Security-sensitive service (broker API keys), numerical and scientific (`pt-stats`), data pipeline (`pt-data` ingest) |

## 2. Standards selected

| Standard | Source | Scope |
| --- | --- | --- |
| Digest items S1-X9, S1-R41, S1-R40, S1-R42, S1-R43, S1-X10, S1-X4, S1-R36, S1-R37, S1-X11, S1-R50, S1-X13, S2-X13, S2-X06, S1-I18, S1-R21 | `docs/reference/digest/cards/architecture.md`, `rust-crates.md`, `data-storage.md`, `owner-decisions.md`, `backtest-methodology.md` | Number types, order lifecycle, determinism, crate boundaries, append-only storage, credentials, test tools |
| Rust API Guidelines (C-GOOD-ERR, C-FAILURE, C-DEBUG, C-CONV, C-NEWTYPE, C-CUSTOM-TYPE) | registry, row Rust | Public items of the 18 library crates |
| Rust Style Guide | registry, row Rust | All Rust files, through `rustfmt` defaults |
| Clippy default groups and a named `pedantic` and `restriction` subset | registry, row Rust; `decisions.md` "Refactors and standards" | All targets (workspace lints) and library code (lint ratchet) |
| `cargo-deny` checks (advisories, bans, licences, sources) | registry, row Rust and row Security-sensitive services | Dependency tree |
| Financial calculation and trading rules | registry, row Financial | Decimal money, explicit rounding, UTC instants, idempotent submission, audit trail |
| Security-sensitive services: secret scan and dependency audit at T2 | registry, row Security-sensitive services | Repository history and dependency tree |
| Numerical and scientific: stated tolerances, reproducible seeds | registry, row Numerical | `pt-stats`, property tests |
| Data pipelines: validation at boundaries, idempotent stages | registry, row Data pipelines | `pt-alpaca`, `pt-data`, `pt-config`, `pt-gate` owner file |
| SQL: migrations forward-only | registry, row SQL | `crates/store/migrations/` |
| Google Shell Style Guide through `shellcheck` | registry, row Shell | `.github/scripts/*.sh` |
| GitHub Docs "Security hardening for GitHub Actions" (least-privilege token, no secrets) | researched; unlisted in the registry | `.github/workflows/*.yml` |
| Default style of the registry (five principles) | registry, "Default style" | All library crates |

## 3. Rules

Terms used in the Enforcement column:

- **workspace lints**: `[workspace.lints]` in the root `Cargo.toml`, level `deny`, applied to every target by `cargo clippy --workspace --all-targets --locked -- -D warnings`.
- **lint ratchet**: `.github/scripts/lint-ratchet.sh`. It runs `cargo clippy --workspace --lib --bins --locked --message-format=json` with the strict set as warnings, counts findings per (lint, file) for paths under `crates/*/src/` outside `crates/mock-alpaca/` and `crates/archtest/`, drops the pairs matched by `lint-exempt.tsv`, and fails when a count exceeds the maximum recorded in `lint-baseline.tsv` (no row means 0). Both files are in `crates/archtest/baselines/`.
- **archtest**: a test in `crates/archtest/tests/`.

| ID | Rule | From | Enforcement |
| --- | --- | --- | --- |
| ST-01 | Money, prices, cash and quantities are `rust_decimal::Decimal` or integer shares; float arithmetic is allowed only in `crates/stats/`, `crates/strategy/`, `crates/validate/`, `crates/shadow/` and `crates/portfolio/src/weights.rs`. | S1-X9, S1-R41; registry Financial; `CLAUDE.md`; `decisions.md` | lint: lint ratchet, `clippy::float_arithmetic` with the five paths in `lint-exempt.tsv` |
| ST-02 | Every decimal rounding names its mode: `pt_core::money::round6` or `round_dp_with_strategy`; bare `.round()` and `.round_dp(` are not used on decimals. | registry Financial (explicit rounding mode) | archtest: no `.round()` or `.round_dp(` in `crates/*/src/**/*.rs` outside an allow-list of (file, line text) pairs |
| ST-03 | Instants are `DateTime<Utc>`; `chrono::Local` is not used. | registry Financial (UTC instants) | lint: `clippy::disallowed_types` and `clippy::disallowed_methods` in `clippy.toml` for `chrono::Local` and `chrono::Local::now`, through the `-D warnings` pass |
| ST-04 | The system clock is read only in `crates/core/src/clock.rs`, `crates/alpaca/src/limiter.rs` and `crates/cli/src/`. | S1-R42 | archtest: `Utc::now`, `SystemTime::now` and `Instant::now` occur in no other file under `crates/*/src/` outside `crates/mock-alpaca/` |
| ST-05 | An order POST is sent only by `submit_order`, which consumes an `OrderPermit`. | S1-X4, S1-R36; registry Financial (idempotent submission) | archtest: `fn post_trading` is declared `pub(crate)` and is called in exactly one file, `crates/alpaca/src/orders_write.rs` |
| ST-06 | A client order id is built only by the functions in `crates/live/src/ids.rs`. | S1-R36; S2-I05 | archtest: the text `format!("pt-` occurs in `crates/*/src/` only in `crates/live/src/ids.rs`, outside `crates/mock-alpaca/` |
| ST-07 | Audit tables are append-only: `bars`, `fills`, `ledger_entries`, `asset_snapshots`, `decisions`, `order_events`, `alerts`. | S1-R37, S1-X11, S1-R50; registry Financial (audit trail) | archtest: `crates/store/migrations/*.sql` holds a `BEFORE UPDATE ON <table>` and a `BEFORE DELETE ON <table>` trigger for every listed table, and `crates/store/src/` holds no `UPDATE <table>` or `DELETE FROM <table>` text naming a listed table |
| ST-08 | A released migration file never changes; a schema change is a new file with the next number. | registry SQL (forward-only) | archtest: the SHA-256 of each file `0001` to `0005` in `crates/store/migrations/` equals a recorded value, and file numbers are contiguous from 1 |
| ST-09 | Pure modules import no I/O, clock, environment or randomness. Pure modules: `crates/core/src/{cost,error,money,order_state,signal,types,view}.rs`; every file of `crates/{calendar,strategy,portfolio,risk,engine,vector,stats}/src/`; `crates/gate/src/{gate,status,error}.rs`; `crates/config/src/hash.rs`; `crates/live/src/{ids,slots,status}.rs`. | default style; S1-R33, S1-R42 | archtest: none of `std::fs`, `std::env`, `std::net`, `std::process`, `std::io`, `SystemTime`, `Instant`, `Utc::now`, `rand`, `ureq`, `rusqlite`, `tiny_http`, `println!`, `eprintln!`, `pt_store`, `pt_alpaca`, `pt_data`, `pt_ops` occurs in a listed file |
| ST-10 | Pure modules hold no shared mutable state. | default style; S1-R42 | archtest: none of `static mut`, `OnceLock`, `LazyLock`, `Mutex`, `RwLock`, `RefCell`, `Cell<`, `Atomic`, `thread_local!`, `lazy_static` occurs in a file listed in ST-09 |
| ST-11 | Library code has no unchecked failure path: no `unwrap`, `expect`, `panic!`, `unreachable!`, slice or map indexing, string slicing, or `let _ =` on a `must_use` value. Tests, `pt-mock-alpaca` and `pt-archtest` are exempt. | default style; `decisions.md` | lint: lint ratchet, `clippy::unwrap_used`, `clippy::expect_used`, `clippy::panic`, `clippy::unreachable`, `clippy::indexing_slicing`, `clippy::string_slice`, `clippy::let_underscore_must_use` |
| ST-12 | No target contains `todo!`, `unimplemented!`, `dbg!`, `mem::forget` or `process::exit`. | default style; Rust API Guidelines | lint: workspace lints `clippy::todo`, `clippy::unimplemented`, `clippy::dbg_macro`, `clippy::mem_forget`, `clippy::exit` |
| ST-13 | Library code has no `as` cast; conversions use `From`, `TryFrom` or a named helper that returns a typed error. | Rust API Guidelines C-CONV; `decisions.md` | lint: lint ratchet, `clippy::as_conversions` |
| ST-14 | A decimal division by a value that is not a non-zero constant uses `checked_div` and maps `None` to the crate's error enum. | `decisions.md` "Decimal overflow" | archtest: the number of non-comment lines containing ` / ` in each file of `crates/{core,engine,portfolio,risk,gate,live,store,shadow,vector,ops}/src/` does not exceed the ceiling recorded for that file |
| ST-15 | Module boundaries use distinct types, not bare strings or boolean flags: order side is `pt_core::types::Side` in every crate that depends on `pt-core`; no public struct has more than three `bool` fields; no function takes more than three `bool` parameters. | default style; S1-R41; Rust API Guidelines C-NEWTYPE, C-CUSTOM-TYPE | lint: workspace lint `clippy::fn_params_excessive_bools`; lint ratchet `clippy::struct_excessive_bools` |
| ST-16 | The text of a domain value has one definition: `"buy"` and `"sell"` are produced and parsed only in `crates/core/src/types.rs` and, because `pt-gate` has no workspace dependency, `crates/gate/src/gate.rs`; decision status text only in `crates/store/src/trading.rs`. | default style; S1-R40 | archtest: the literals `"buy"`, `"sell"`, `"planned"` and `"skipped_late"` occur in `crates/*/src/` only in the named files, outside `crates/mock-alpaca/` |
| ST-17 | A `match` on a workspace enum lists every variant; no `_` arm. | S1-R40 | lint: lint ratchet, `clippy::wildcard_enum_match_arm`; workspace lint `clippy::match_wildcard_for_single_variants` |
| ST-18 | A loop that only maps, filters or folds is written as an iterator chain. | default style | review: a diff adds a `for` or `while` loop whose body only pushes, inserts, adds or counts into one accumulator declared just before it |
| ST-19 | Code is formatted by `rustfmt` with default settings. | Rust Style Guide; `CLAUDE.md` | lint: `cargo fmt --all --check` |
| ST-20 | Clippy default groups are clean on every target with warnings denied. | registry Rust; `CLAUDE.md` | lint: `cargo clippy --workspace --all-targets --locked -- -D warnings` |
| ST-21 | The named subset is denied on every target: `bool_to_int_with_if`, `checked_conversions`, `copy_iterator`, `empty_structs_with_brackets`, `explicit_deref_methods`, `explicit_into_iter_loop`, `explicit_iter_loop`, `filter_map_next`, `flat_map_option`, `get_unwrap`, `if_not_else`, `if_then_some_else_none`, `ignore_without_reason`, `inconsistent_struct_constructor`, `index_refutable_slice`, `inefficient_to_string`, `invalid_upcast_comparisons`, `items_after_statements`, `large_types_passed_by_value`, `lossy_float_literal`, `manual_assert`, `manual_ok_or`, `manual_string_new`, `match_bool`, `mut_mut`, `no_effect_underscore_binding`, `option_option`, `range_minus_one`, `range_plus_one`, `redundant_else`, `ref_option`, `rest_pat_in_fully_bound_structs`, `same_functions_in_if_condition`, `should_panic_without_expect`, `string_add_assign`, `trivially_copy_pass_by_ref`, `try_err`, `unnecessary_wraps`, `unused_self`, `used_underscore_binding`, `verbose_file_reads`, `wildcard_imports`, `zero_sized_map_values`; rustc `trivial_numeric_casts`, `unused_lifetimes`, `single_use_lifetimes`, `unused_import_braces`. | registry Rust (pedantic subset); `decisions.md` | lint: workspace lints (`[workspace.lints.clippy]`, `[workspace.lints.rust]`) |
| ST-22 | `unsafe` is forbidden. | `CLAUDE.md` | lint: workspace lint `unsafe_code = "forbid"` |
| ST-23 | A fallible public function documents its errors, and a public function that can panic documents the panic. | Rust API Guidelines C-FAILURE | lint: lint ratchet, `clippy::missing_errors_doc`, `clippy::missing_panics_doc` |
| ST-24 | Every public type implements `Debug`. | Rust API Guidelines C-DEBUG | lint: lint ratchet, rustc `missing_debug_implementations` |
| ST-25 | A library function body is at most 100 lines. | `decisions.md` "Refactors are targeted" | lint: lint ratchet, `clippy::too_many_lines` at the default threshold |
| ST-26 | Each library crate has one error enum in `src/error.rs`, derived with `thiserror`; `anyhow` is a dependency of `pt-cli` only. | Rust API Guidelines C-GOOD-ERR; `CLAUDE.md` | archtest: every member with a `src/lib.rs`, except `pt-mock-alpaca`, `pt-archtest` and `pt-risk`, has `src/error.rs` with exactly one `pub enum` deriving `Error`; `anyhow` appears in no manifest but `crates/cli/Cargo.toml` |
| ST-27 | Only `pt-cli` and `crates/ops/src/alert.rs` write to stdout or stderr. | default style (effects at the edge) | lint: lint ratchet, `clippy::print_stdout`, `clippy::print_stderr`, with `crates/cli/` and `crates/ops/src/alert.rs` in `lint-exempt.tsv` |
| ST-28 | Crate boundaries hold: 20 members; `pt-strategy` reaches no broker, store or HTTP crate; `pt-vector` depends on `pt-core` only; `pt-stats` has no workspace dependency; `pt-engine` does not reach `pt-vector`. | S1-X10, S1-R33 | archtest: `boundaries.rs`, `members.rs` |
| ST-29 | Every dependency licence is permissive as an SPDX expression (no `GPL`, no `SSPL`). | registry Rust; S2-C24 | archtest: `licences.rs` |
| ST-30 | The dependency tree has no known advisory, no yanked crate, no source other than crates.io and no licence outside the allow-list. | registry Rust (`cargo-deny`); registry Security-sensitive | lint: `cargo deny --locked check advisories bans licenses sources` with `deny.toml` |
| ST-31 | Every declared dependency is used by its crate. | Rust API Guidelines (minimal dependencies) | archtest: `unused_deps.rs` |
| ST-32 | Every cargo command in a check uses the lockfile. | registry Rust | archtest: each `cargo` invocation of `build`, `test`, `clippy`, `llvm-cov` or `deny` in `.devteam/config`, `.github/workflows/*.yml` and `.github/scripts/*.sh` carries `--locked`, and each `cargo mutants` invocation carries `--cargo-arg=--locked` |
| ST-33 | No credential is committed. | S1-X13; registry Security-sensitive | lint: `gitleaks detect --redact` over the full history with `.gitleaks.toml` |
| ST-34 | The live trading host appears nowhere in source. | S2-X06, S2-X13 | archtest: `forbidden_strings.rs` |
| ST-35 | A workflow has `permissions: contents: read`, triggers only `push`, `schedule` and `workflow_dispatch`, and references no `secrets.` value. | GitHub Actions security hardening; `decisions.md` Q6 | archtest: text scan of `.github/workflows/*.yml` |
| ST-36 | A test that reads the wall clock or sleeps carries `#[ignore = "<reason>"]`. | S1-R42; registry Numerical; `decisions.md` "Tests" | archtest: in `crates/*/tests/**/*.rs`, every `#[test]` function whose body contains `Instant::now`, `.elapsed()`, `thread::sleep` or `SystemTime::now` is preceded by `#[ignore = `; workspace lint `clippy::ignore_without_reason` |
| ST-37 | A property test fixes its case count and seed and persists failures beside its source file. | S1-I18; S1-R42; registry Numerical (reproducible seeds); `decisions.md` "Tests" | archtest: every file under `crates/*/tests/` containing `proptest!` contains `ProptestConfig`, `cases:`, `RngSeed::Fixed(` and `FileFailurePersistence::WithSource("proptest-regressions")`; no `.gitignore` line matches `*.proptest-regressions` |
| ST-38 | A float comparison in library code states a tolerance; `==` and `!=` on floats are not used. | registry Numerical (stated tolerances) | lint: lint ratchet, `clippy::float_cmp` |
| ST-39 | Every requirement ID in `docs/design/*/requirements.md` is cited by a test or a source comment. | `decisions.md` "CI" (traceability) | archtest: each `R-nnn` that starts a table row in a requirements file occurs in a file under `crates/`, `.github/` or `deploy/`, or in `.devteam/config`, `Cargo.toml`, `clippy.toml` or `deny.toml` |
| ST-40 | A value read from the broker, a CSV file, the config or the owner file is parsed into a validated type before use; a parse failure is a typed error, never a default. | registry Data pipelines (schema validated at boundaries) | review: a diff under `crates/{alpaca,data,config,gate}/src/` adds `unwrap_or`, `unwrap_or_default` or `.ok()` to the result of a parse or deserialize call |
| ST-41 | A shell script used by a check starts with `set -euo pipefail` and passes `shellcheck`. | Google Shell Style Guide | lint: `shellcheck .github/scripts/*.sh` |
| ST-42 | No test or CI job reads `config/.secrets.toml`, a `*.secrets.toml` file or `.env`; tests use fake keys, `pt-mock-alpaca` and loopback only. | `CLAUDE.md`; `decisions.md` "Secrets"; S1-X13 | archtest: no file under `crates/*/tests/`, `.github/` or `.devteam/config` contains `.secrets.toml` other than `secrets.example.toml`, or `.env` as a path |

## 4. Precedence

Order: digest > domain safety standard > language standard > default style. `decisions.md` overrides every preference of the architect.

| # | Conflict | Rule that won |
| --- | --- | --- |
| 1 | S1-I18 names `criterion` for hot-path benchmarks; `decisions.md` "Tests" says no `criterion` and no fuzzing. | `decisions.md`. Hot paths are guarded by the four wall-clock tests at T3. |
| 2 | Registry Financial "decimal arithmetic for money and prices" against float use in signals, volatility and weights. | No conflict in substance: S1-X9 covers prices, quantities and cash. Floats stay inside the five paths of ST-01 and become `Decimal` through `round6` at the boundary. |
| 3 | Default style "errors as values" against Rust API Guidelines C-FAILURE, which permits a documented panic. | The stricter rule holds in library code (ST-11); C-FAILURE applies to `pt-mock-alpaca` and to the allow-listed sites (ST-23). |
| 4 | Default style "transformations over mutation" against the index loops of `pbo_cscv` and `vector_equity`. | Exceptions below. |
| 5 | Registry Rust "workspace lints" against `decisions.md` "panic-family lints apply to library code, not to tests or `pt-mock-alpaca`". Workspace lints cannot differ by target or path. | `decisions.md`. Target-independent lints are workspace lints (ST-12, ST-21); path-scoped lints run in the lint ratchet. |
| 6 | Registry Rust `cargo-deny` licences against the existing `licences.rs` archtest. | Both kept: the archtest at T1 (no network), `cargo-deny` at T2. |
| 7 | S1-X11 "never overwrite" against `put_equity_snapshot`, `put_shadow_day` and `put_slippage`, which replace a row. | Recorded, not changed: those tables are derived from the ledger, fills and bars. ST-07 lists the audit tables only. |
| 8 | Rust API Guidelines C-MUST-USE and full `missing_docs` against the size of the existing code (81 and 567 findings in library code). | Not selected. ST-23 and ST-24 are the documentation and trait rules enforced. |
| 9 | GitHub hardening "pin actions to a full commit SHA" against the present `@v4` tags. | Not selected: the workflows hold no secret and a read-only token (ST-35). |

## 5. Exceptions

Measured hot paths that keep local mutation and indexing behind a pure interface:

| Function | File | Measured by | Allowed |
| --- | --- | --- | --- |
| `pbo_cscv` and its helpers | `crates/stats/src/pbo.rs` | `crates/stats/tests/pbo_speed.rs` (10 s limit) | index loops, in-place buffers |
| `simulate` | `crates/engine/src/simulate.rs` | `crates/engine/tests/backtest_speed.rs` (30 s limit) | one mutable `Book` and `SimResult` inside the session loop |
| `vector_equity` | `crates/vector/src/vector.rs` | `crates/validate/tests/` cross-check against `simulate` | index loops over `[date][symbol]` grids |
| `RateLimiter::acquire` | `crates/alpaca/src/limiter.rs` | `crates/alpaca/tests/loopback_no_wait.rs` (5 s limit) | a `Mutex<VecDeque>`; the module is effectful, not pure |

Existing violations of a lint-ratchet rule are allow-listed by path in `lint-baseline.tsv`, and existing violations of an archtest rule in an allow-list inside that test. An allow-list entry is a maximum: the check passes when the violation is gone. `architecture.md` lists the entries that this design removes and the entries that stay.
