# frontier-research: guardrails

Stage 5 of the design. Built from `standards.md`, `requirements.md` and `CLAUDE.md`. Toolchain: cargo 1.100.0, `rustfmt`, Clippy, `pt-archtest`, `cargo deny`, `gitleaks`, `cargo llvm-cov`, `cargo mutants`, GitHub Actions, the devteam scripts. Code state: `main` at `bb699fa`.

Revision 1 (2026-12-06): GR-16 gains its holder-list edits (R-887); GR-52 is new (R-682); `T0_BUDGET` is 180 s. No tier and no other row changes.

Revision 2 (2026-12-06): GR-53 is new (R-889). GR-41 and GR-48 keep their mechanisms: the scan of GR-41 reads the text `is_loopback(`, which the call of `pt_core::loopback::is_loopback` in `crates/model/src/client.rs` holds; GR-48 passes with `pt-model` on `pt-core` (D-177). `crates/core/src/loopback.rs` is covered by the carried-over purity scan (directory `core/src/`). GR-48 also enforces D-185 (`decisions.md` Q-R3): a normal dependency of `pt-agent` on `pt-data` reaches `pt-gate` and fails the test; the `[dev-dependencies]` entry of step U21 is outside the closure it reads. `crates/archtest/tests/unused_deps.rs` requires that entry to be named by a file under `crates/agent/tests/`. No tier changes.

Revision 3 (2026-12-07, `decisions.md` "Revision 3"): the T3 command gains `--release` (Q-R4, D-188); GR-54 is new (R-904) and is built by step Z21, so chain `guardrails` gains one step; GR-46 names the profile and the changepoint inputs; GR-50 gains the test of R-898. The ST-13 exception of `ModelClient::new` (`standards.md` 5.2, Q-R5) has `review` enforcement and no row. No other tier and no other row changes.

Revision 4 (2026-12-08, `decisions.md` "Revision 4"): GR-55 is new (ST-47, R-909) and is built by step Z22, so chain `guardrails` gains one step; GR-56 (R-905, R-906, R-907, R-910) and GR-57 (R-908) are new and are built with the code they guard (section 5). GR-16 keeps its mechanism: Z22 adds a test to `crates/archtest/tests/http_timeouts.rs` and edits no existing test of the file. The ST-13 exceptions of `Store::last_fetch_ok` and `Store::features_known` (`standards.md` 5.2) have `review` enforcement and no row. No tier and no other row changes. Code state: `main` at `f7f499a`.

Revision 5 (2026-12-09, `decisions.md` "Revision 5"): no row is new and no row changes; chain `guardrails` gains no step and stays landed. `standards.md` gains no rule: its precedence rows 24 and 25 have `review` enforcement and no row. GR-48 keeps its mechanism and passes on the private copy of `average_ranks` in `crates/text/src/sestm.rs` (architecture D-204): `pt-text` has no workspace dependency. R-918 to R-925 are functional and are proven at T0 by the tests of T17 and H41. The unit test inside `crates/text/src/sestm.rs` (R-797, architecture D-207) runs at T0 and T1 with the tests of `pt-text`; the scans of GR-14 and GR-15 read `tests/` directories only, and that test neither sleeps nor draws a random case. GR-45 is unchanged: `crates/strategy/src/sma.rs` and `crates/text/src/sestm.rs` are outside `examine_globs`, so the equivalent mutant of architecture 8.4 (D-212) is reported by the scheduled full run and gates nothing. No tier, no workflow file and no `CHECK` value changes. Code state: `main` at `e8e3ee8`.

Revision 6 (2026-12-09, `decisions.md` "Revision 6"): no row is new and no row changes; chain `guardrails` gains no step and stays landed. `standards.md` gains no rule: its precedence rows 26 to 28 and the ST-13 exception of `pair_position` (section 5.2) have `review` enforcement and no row. R-926 to R-932 are functional and are proven at T0 by the tests of H43 to H46; the amended R-814 and R-822 are proven at T0 by H30, H42 and H38. GR-30 (step size, `step.sh`) is the mechanism that refused the review fix of H30 at 440 changed lines; the replan adds H42 (architecture D-223) and changes no limit. GR-14 and GR-15 read the new test files: none sleeps and none draws a random case. GR-45 is unchanged: `crates/strategy/src/erc.rs` and `crates/strategy/src/pairs.rs` are outside `examine_globs`, so the two unreachable mutants of architecture 8.4 are reported by the scheduled full run (GR-25) and gate nothing. The ST-28 trigger (`assert_eq!` on an `f64` under `crates/*/tests`) stays a review rule: the tests of R-814 and R-932 compare a signal within `1e-9`. No tier, no workflow file and no `CHECK` value changes. Code state: `main` at `bbec655`.

Revision 7 (2026-12-11, `decisions.md` "Revision 7"): no row is new and no row changes; chain `guardrails` gains no step and stays landed. `standards.md` gains no rule: its precedence rows 29 and 30 have `review` enforcement and no row. R-933 is functional and is proven at T0 by the tests of H48, which start red; R-934 to R-939 are functional and are proven at T0 by the tests of H49 to H53 and H55; the amended R-815 to R-820 stay proven by the committed tests of H31 to H36 and H47, which no step edits apart from the one comment of H54. GR-14 and GR-15 read the new test files: none sleeps and none draws a random case. The ST-28 trigger (`assert_eq!` on an `f64` under `crates/*/tests`) stays a review rule: the new tests compare a finite value within `1e-9`, test a NaN with `is_nan()` and an infinity with `is_infinite()`, and compare an `Option<f64>` with `None` as the committed tests of H31 and H32 do. The carried-over purity scan (directory `strategy/src/`) reads `crates/strategy/src/lazy.rs` after H48: the repeated lookup calls `HistoryView::feature` only. GR-45 is unchanged: `crates/strategy/src/alphas.rs`, `gpa.rs`, `lazy.rs` and `sestm_signal.rs` are outside `examine_globs`, so the unreachable mutants of architecture 8.4 and the mutants of the H48 change are reported by the report-only step of job `mutants` and by the scheduled full run (GR-25) and gate nothing. GR-30 (step size, `step.sh`): H48 to H55 are planned under `STEP_MAX` 400 (`plan.md`, row "Sizes, revision 7"). No tier, no workflow file and no `CHECK` value changes. Code state: `main` at `69ace80`.

Revision 8 (2026-12-11, `decisions.md` "Revision 8"): no row is new and no row changes; chain `guardrails` gains no step and stays landed. `standards.md` gains no rule: its precedence rows 31 to 33 have `review` enforcement and no row. R-940 is functional and is proven at T0 by the tests of D72, which start red; R-941 to R-945 are functional and are proven at T0 by the tests of D73 to D76 and T18; the amended R-717 to R-720, R-879, R-880, R-882 and R-886 stay proven by the committed tests of D56 to D59, T12, T13, X05 and D63, which no step edits. GR-45 applies to D72: `crates/store/src/pit.rs` is inside `examine_globs`, so a missed mutant of the lines D72 adds fails job `mutants` at T2 and gates the landing of chain `store-document-scope`; the cases of R-940 read every field of `ScopedDocument` and the result of every filter, and the filters and the order are SQL text, which `cargo mutants` does not change. The test-only steps D73 to D76 and T18 change no file under `src` and add no mutant. GR-51 (ST-36, a `REVIEW.md` rule): D72 adds one `available_at >=` under `crates/store/src`, the inclusive lower bound of `documents_of`, which `standards.md` section 4 row 32 tells the reviewer to pass; the comparison with the cut stays strict. GR-34 is unchanged: D72 adds no table, and the temporary table `row_probe` of `crates/store/tests/migrate_0007_constraints.rs` (R-886) is created by the test in the `temp` schema, outside `crates/store/migrations`, which is all the scan reads. GR-14 and GR-15 read the new test files: none sleeps and none draws a random case; the loop of T18 walks fixed ranges. The ST-28 trigger (`assert_eq!` on an `f64` under `crates/*/tests`) stays a review rule: the tests of R-942 compare a stored value within `1e-12`, as the committed `pit_features.rs` does. GR-30 (step size, `step.sh`): D72 to D76 and T18 are planned under `STEP_MAX` 400 (`plan.md`, row "Sizes, revision 8"). No tier, no workflow file and no `CHECK` value changes. Code state: `main` at `4ccac3c`.

Revision 9 (2026-12-12, `decisions.md` "Revision 9"): no row is new and no row changes; chain `guardrails` gains no step and stays landed. `standards.md` gains no rule: its precedence rows 34 to 36 have `review` enforcement and no row. GR-56 keeps its row and its tier: step E46 tightens its mechanism test `crates/alpaca/tests/http_direct.rs` (the eight proxy variables restored after the call; the one `accept` must return `ErrorKind::WouldBlock`; architecture D-244), and section 5 names E46. GR-16 and GR-55 are unchanged: E46 edits no agent builder and not `crates/archtest/tests/http_timeouts.rs`. R-946 is functional and is proven at T0 by the tests of S22; R-947 to R-949 are functional and are proven at T0 by the tests of S21, H57 and G55; the amended R-725, R-771, R-821, R-824 and R-939 stay proven by the committed tests of G54, S01, H37, H39 and H55, which no step edits; the amended R-772 to R-775 are proven at T0 by S02, S06, S07 and S05. GR-51 (ST-42, a `REVIEW.md` rule): `standards.md` section 4 row 34 tells the reviewer to pass a `filter_map` or a `continue` that skips a missing or `null` field of a kept row in `crates/sources/src/extract.rs`; a row that fails a check is still pushed to `rejected`. GR-35 (ST-34) reads `crates/sources/src/extract.rs` after S02 and S22: the value rule calls `serde_json` and `parse_instant` only, and `parse_instant` reads the zone rules of `chrono-tz` and no clock. GR-32 (no unused dependency): S21, S22, H57, G55 and E46 declare no dependency; `serde_json` of `pt-sources` is declared by S02. GR-43 (ST-46): no step of revision 9 adds a fixture file; the bodies of R-946 are written in the test file and carry `"synthetic":true`. GR-14 and GR-15 read the new test files: none sleeps and none draws a random case; the test of E46 polls the proxy listener once and does not wait. The ST-28 trigger (`assert_eq!` on an `f64` under `crates/*/tests`) stays a review rule: the tests of R-949 compare a feature value within `1e-9`, as the committed `view_features.rs` does; the tests of R-947 compare text. GR-45 is unchanged: `crates/sources/src/extract.rs`, `crates/data/src/view.rs` and `crates/strategy/src/registry.rs` are outside `examine_globs`, so the mutants of the S22 change and the unreachable mutant of architecture 8.4 (`view.rs`, D-246) are reported by the report-only step of job `mutants` and by the scheduled full run (GR-25) and gate nothing. GR-30 (step size, `step.sh`): E46, S21, S22, H57 and G55 are planned under `STEP_MAX` 400 (`plan.md`, row "Sizes, revision 9"). No tier, no workflow file and no `CHECK` value changes. Code state: `main` at `26130c4`.

## 1. Tiers

| Tier | Trigger | Command | Budget |
| --- | --- | --- | --- |
| T0 | each step | `CHECK_T0` in `.devteam/config`: format, both Clippy calls and the tests of the changed crates and `pt-archtest` | `T0_BUDGET=180` s |
| T1 | chain tip, merge, landing | `CHECK_T1`: format, both Clippy calls, `cargo test --workspace --locked`, `cargo build --workspace --locked` | `T1_BUDGET=600` s |
| T2 | integration commit, in CI | T1 at every step commit; `cargo deny`; `gitleaks`; `cargo llvm-cov`; `cargo mutants --in-diff` | gates landing |
| T3 | scheduled, default branch | `cargo test --workspace --locked --release -- --ignored` (from Z21; debug profile before it); `cargo mutants --workspace` | reports |

No tier changes other than the release profile of the T3 timing command (revision 3): every wall-clock bound of GR-46 and of the carried-over GR-24 is a release-profile bound. `CHECK_T0` maps `crates/<dir>/` to `-p pt-<dir>`, which holds for the five new crates (`sources`, `text`, `agent`, `model`, `mock-model`).

## 2. Carried-over invariants

GR-01 to GR-33 of `docs/design/codebase-audit/guardrails.md` stay as written. Each mechanism exists at `bb699fa`: the fifteen files of `crates/archtest/tests/`, `deny.toml`, `.gitleaks.toml`, `.cargo/mutants.toml`, `.github/workflows/ci.yml`, `.github/workflows/t3.yml`, the two `CHECK` values and the devteam hooks. They cover ST-01 to ST-32 and every `CLAUDE.md` invariant.

| Carried row | Covers in this design without change | Exists |
| --- | --- | --- |
| GR-01, GR-02, GR-03, GR-04 | Format, Clippy, no panicking call, no `unsafe` in the five new crates (workspace lints, `crates/archtest/tests/lints.rs` reads every manifest) | yes |
| GR-10 | ST-18 and the first clause of R-682: one error enum per new crate in `src/error.rs` (`crates/archtest/tests/purity.rs` reads every crate) | yes |
| GR-14, GR-15 | ST-26, ST-27 for the new tests (`crates/archtest/tests/determinism.rs` reads every `tests/` directory) | yes |
| GR-16 | ST-29, R-887: the agents of `pt-sources` and `pt-model` set a total timeout (`crates/archtest/tests/http_timeouts.rs` reads every crate and asserts the exact list of files that build an agent; the step that adds a builder adds its file to the list, section 5) | yes |
| GR-18, GR-19, GR-20, GR-21, GR-23 | Licences, advisories, secrets, the 80% coverage floor, the per-step check | yes |
| GR-26, GR-30, GR-31, GR-32, GR-33 | Step budget, step size, no agent reads a secrets file, no unused dependency, owner-only paths | yes |

## 3. New invariants

| ID | Invariant | Tier | Mechanism | Exists |
| --- | --- | --- | --- | --- |
| GR-34 | ST-33, R-865: every table of migration `0007` or later has a no-update and a no-delete trigger | T1 | `crates/archtest/tests/append_only_tables.rs` | no |
| GR-35 | ST-34, R-872: the pure files of the new crates import no I/O, clock or environment and hold no shared state | T1 | `crates/archtest/tests/purity.rs`, pure-file list | no |
| GR-36 | ST-35, R-866: no source file of `pt-sources`, `pt-model`, `pt-agent`, `pt-text` names a host | T1 | `crates/archtest/tests/no_hosts.rs` | no |
| GR-37 | ST-37, R-869: no ML runtime, Python bridge, async runtime or columnar engine among the dependencies | T2 | `cargo deny check bans` with `[bans] deny` in `deny.toml`, job `audit` of `.github/workflows/ci.yml`; the list is asserted at T1 by `crates/archtest/tests/repo_content.rs` | no |
| GR-38 | ST-38, R-867: model output becomes an allocation in one file | T1 | `crates/archtest/tests/agent_boundaries.rs` | no |
| GR-39 | ST-39, R-867: message roles are written in two files | T1 | `crates/archtest/tests/agent_boundaries.rs` | no |
| GR-40 | ST-40, R-867: no order, file or process call under `crates/agent/src` or `crates/model/src` | T1 | `crates/archtest/tests/agent_boundaries.rs` | no |
| GR-41 | ST-44, R-867: the model client checks `is_loopback` and is the only agent builder of `pt-model` | T1 | `crates/archtest/tests/agent_boundaries.rs` | no |
| GR-42 | ST-45, R-868: no tracked `.py`, `.ipynb`, `.onnx`, `.gguf` or `.safetensors` file | T1 | `crates/archtest/tests/repo_content.rs` | no |
| GR-43 | ST-46, R-868: every source fixture is marked synthetic | T1 | `crates/archtest/tests/repo_content.rs` | no |
| GR-44 | R-683 (standards precedence row 17): the one new crate-level lint exemption is `expect_used` in `crates/mock-model/src/lib.rs` | T1 | `crates/archtest/tests/lint_exemptions.rs` | no |
| GR-45 | R-871: the files that decide what can trade are mutation-tested | T2 | `examine_globs` of `.cargo/mutants.toml`, job `mutants`; the list is asserted at T1 by `crates/archtest/tests/repo_content.rs` | no |
| GR-46 | R-870, each bound in the release profile: tick of 20 sources not due under 1 s; bundle of 500 records under 1 s; changepoint on 2,520 seeded returns (`lambda = 250`, `a = 1`, `b = 0.0001`, `tail_mass = 1e-4`) under 1 s; 1,000,000 term counts under 2 s; model timeout of 2 s returns in under 4 s | T3 | Five `#[ignore]` tests run by job `timing` of `.github/workflows/t3.yml`; R-839 and R-845 are `#[ignore]` tests of the same run | no |
| GR-47 | R-680, `CLAUDE.md`: twenty-five workspace packages | T1 | `crates/archtest/tests/members.rs` | no |
| GR-48 | R-681: `pt-text` has no workspace dependency; `pt-agent` and `pt-model` cannot reach `pt-live` or `pt-gate`; `pt-sources` cannot reach `pt-agent`, `pt-model`, `pt-strategy` | T1 | `crates/archtest/tests/boundaries.rs` | no |
| GR-49 | ST-01, R-873, `CLAUDE.md` "money is decimal": `crates/agent/src/proposal.rs` holds no float | T1 | `MONEY_FILES` of `crates/archtest/tests/money_and_orders.rs` | no |
| GR-50 | `CLAUDE.md` "use fake keys": no source key reaches an output, an error text or a `Debug` text; a credential written into `sources[].host` is refused and not repeated in the error (R-898) | T0 | Tests of R-708, R-777 and R-874 with `FAKE-SOURCE-KEY`; the test of R-898 with the fake userinfo `u5er:s3cr3t` | no |
| GR-51 | ST-36, ST-41, ST-42, ST-43 (`review` enforcement) | - | No row: `REVIEW.md` rules, read by the reviewer | - |
| GR-52 | ST-18, R-682 (revision 1): the error enums of the four new crates hold exactly the variants and message texts of architecture 6.13, and the two aliases of `AgentError` exist | T1 | `crates/archtest/tests/error_enums.rs` | no |
| GR-53 | ST-44, R-889 (revision 2): `crates/alpaca/src/endpoints.rs` re-exports `pt_core::loopback::is_loopback` and holds no definition of it | T0 | `crates/alpaca/tests/is_loopback_source.rs` | no |
| GR-54 | R-904, D-188 (revision 3): the scheduled timing job runs the `#[ignore]` tests in the release profile | T3 | Job `timing` of `.github/workflows/t3.yml` with `--release`; the command line is asserted at T1 by `crates/archtest/tests/repo_content.rs` | no |
| GR-55 | ST-47, R-909 (revision 4): every HTTP agent builder under `crates/*/src` sets `.proxy(None)` and `.max_redirects(0)`; the (file, call) pairs still lacking are an exact asserted list, three pairs from Z22 and none from Q23 | T1 | `crates/archtest/tests/http_timeouts.rs`, test `every_agent_builder_is_direct` | no |
| GR-56 | ST-47 in behaviour, `CLAUDE.md` "real API keys" (revision 4; R-905, R-906, R-907, R-910, R-777): a redirect target and a proxy named in the environment receive no request, so neither the Alpaca key headers, a source key nor the alert text reaches them | T0 | Tests of `crates/alpaca/tests/` (R-905; `http_direct.rs`), `crates/ops/tests/alert_direct.rs`, `crates/sources/tests/http_transport.rs` and `http_transport_direct.rs`, each on loopback with fake keys | no |
| GR-57 | R-908 (revision 4): every agent builder of `crates/mock-alpaca/tests` sets `.proxy(None)`, so loopback test traffic never goes to a proxy of the host | T0 | `crates/mock-alpaca/tests/direct_agents.rs` | no |

## 4. Chain `guardrails`

The chain builds the rows whose mechanism does not depend on new code. Each test passes while the scanned packages, directories and files do not exist, and binds from the step that creates them; `members.rs` (GR-47) pins their existence from W14.

| Row | Built by |
| --- | --- |
| GR-34 | Z12 |
| GR-35 | Z13 |
| GR-36 | Z14 |
| GR-38, GR-39, GR-40, GR-41 | Z15 |
| GR-42, GR-43 | Z16 |
| GR-37 | Z17 |
| GR-45 | Z18 |
| GR-44 | Z19 |
| GR-48 | Z20 |
| GR-54 | Z21 (revision 3) |
| GR-55 | Z22 (revision 4) |

Z12 to Z20 have landed. Z21 reopens the chain: `chains.sh` orders every other chain after `guardrails`, so each unfinished chain waits until Z21 has landed (or, with `STACK=1`, starts on the reviewed `guardrails` branch). Z21 is built by the integrator: it changes one line of `.github/workflows/t3.yml` and adds the assertion to `crates/archtest/tests/repo_content.rs`.

Z21 has landed. Z22 reopens the chain again, with the same effect on every unfinished chain. Z22 is built by the integrator: it adds the test `every_agent_builder_is_direct` with its self-tests to `crates/archtest/tests/http_timeouts.rs` and changes no source file. The test passes on the tree at `f7f499a` because it asserts the three pairs that hold there (architecture D-196): the two landed builders are fixed after it, by E44, E45 and Q23, each of which removes its pair from the asserted list in the commit of the fix.

## 5. Rows that are not built first

Their mechanism needs code of this design.

| Row | Built by | Reason |
| --- | --- | --- |
| GR-47 | W14 (chain `skeleton`) | The member list changes in the commit that adds the crates |
| GR-49 | W15 (chain `skeleton`) | The scan reads a file that W14 creates; the landed scan fails on a missing file |
| GR-46 | X02, S19, U17, M26, T07, Y01 | Each test measures code of its own chain |
| GR-50 | C29, S03, R85, C34 | The tests exercise the code they guard |
| GR-16 (list edit) | X02 (chain `skeleton-model`), then S03 (chain `skeleton-sources`) | The asserted list changes in the commit that adds the builder; `skeleton-sources` is ordered after `skeleton-model` through `skeleton-store-pit`, so the two edits do not meet in a merge |
| GR-52 | W16 (chain `error-enums`) | The scan reads four files that W14 creates; the `guardrails` chain has landed and gains no step |
| GR-53 | E43 (chain `skeleton-model`) | The test reads the file that E43 changes; the `guardrails` chain has landed and gains no step |
| GR-55 (list edit) | E44, E45 (chain `alpaca-direct`), then Q23 (chain `ops-direct`) | The asserted list changes in the commit that fixes the builder. S03 (chain `skeleton-sources`) adds a builder that holds both calls and edits only the holder list of GR-16. The four chains that edit the file are ordered: `guardrails`, `alpaca-direct`, `ops-direct`, `skeleton-sources` |
| GR-56 | E44, E45, Q23, S03, S20; revision 9: E46 aligns the test of E45 with architecture section 10 | The tests exercise the code they guard |
| GR-57 | F25 (chain `mock-alpaca-direct`) | The scan fails until the 25 builders hold the call; the scan and the edits are one commit |

No change to `.devteam/config`. One change to `.github/workflows/`: the `timing` job of `t3.yml` gains `--release` (Z21, GR-54). The scheduled workflow already runs every `#[ignore]` test, and the `audit` and `mutants` jobs already read `deny.toml` and `.cargo/mutants.toml`. Revision 4 changes no workflow file and no `CHECK` value.
