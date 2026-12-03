# codebase-audit: architecture

Stage 3 of the design. Extends `docs/design/paper-trader/` ("old") and `docs/design/paper-trader-fixes/` ("fixes"). Anything not listed here is unchanged. Code state: `main` at `0708e82`.

Revision 2026-11-30 (gap closure, `decisions.md` Q7 to Q9): sections 3, 4, 6.1, 6.2, 6.4, 7 and 8 changed; section 9 is new. Code state for the revision: `chain/codebase-audit/skeleton` at `39eeabb` (steps G26, G31, G32 and R67, built and reviewed).

Revision 2026-12-01 (wave-3 gap closure, `decisions.md` Q11): sections 2.1, 2.3, 3, 4, 5, 6.1, 6.3, 6.4, 7 and 8 changed; sections 6.5 and 10 are new. Code state for the revision: `integration/codebase-audit` at `81253b7` (chains `skeleton`, `mock-faults`, `redact`, `alpaca-timeout`, `gate-doors`, `store-atomic` and `ops-alerts`, built, reviewed and merged there).

Revision 2026-12-01 (second gap closure, `decisions.md` "Revision 2026-12-01 (second)"): sections 2.1, 2.3, 3, 4, 5, 6.1, 6.2, 6.3, 6.4 and 7 changed; section 11 is new. Code state for the revision: `integration/codebase-audit` at `1b50b28` (also holds chains `engine-book`, `stats-pbo`, `config-rate` and `live-hygiene`, and step J08 as `197599d`); `chain/codebase-audit/risk-overflow` at `bd95f59` (step J08 as rebuilt); `chain/codebase-audit/live-rebalance` at `70044ca`; `chain/codebase-audit/capture` at `634ad2e`. The revision changes no source file.

Revision 2026-12-01 (third gap closure, `decisions.md` "Revision 2026-12-01 (third)"): sections 3, 5, 6.1, 6.3, 6.4 and 7 changed; section 12 is new; `decisions.md` Q12 is answered. Code state for the revision: `main` at `d77e104`; `chain/codebase-audit/live-alerts` at `15c3dd2`; `chain/codebase-audit/live-killswitch-intents` at `11c9c7b`; `chain/codebase-audit/shadow-fixes` at `f6b2e70`. The three chains have every step committed and are not reviewed.

Revision 2026-12-01 (fourth gap closure, `decisions.md` "Revision 2026-12-01 (fourth)"): sections 3, 4, 5, 6.3, 6.4, 7 and 8 changed; section 13 is new; `decisions.md` Q13 is answered. Code state for the revision: `main` at `d875c5d`; `chain/codebase-audit/properties-money` at `bbeab1c` (steps V19 and V20); `chain/codebase-audit/engine-close` at `17d2720`; `chain/codebase-audit/capture-pins` at `730eb50`; `chain/codebase-audit/cli-wiring` at `a125b69`. The revision changes no source file.

Revision 2026-12-02 (owner decision, `decisions.md` "Revision 2026-12-02"): sections 2.1, 2.3, 3, 4, 5, 6.3, 6.4, 7 and 8 changed; section 14 is new; `decisions.md` Q14 and Q15 are answered. Code state for the revision: `main` at `7eb7f46`; `chain/codebase-audit/properties-money` at `0227d38` (steps V19, V20 and V21; V22 not built). The revision changes one source file, `crates/risk/src/pretrade.rs`, in two steps (J09, J10). The answer to Q15 was added at `main` `a4c17be`; `crates/risk` is the same at both.

Re-plan 2026-12-02 (chain `live-faults`, re-plan 1, reason `stuck` at step O95; `decisions.md` "Re-plan 2026-12-02"): sections 2.3, 3, 4, 5, 6.3, 6.4 and 7 changed; section 15 is new. Code state for the re-plan: `main` at `b8c3273`; `chain/codebase-audit/live-faults` at `bea1ed0` (steps O91 to O94 committed; O95 not committed). The re-plan changes one source file, `crates/live/src/reconcile.rs`, in one step (O106). No question was put to the owner.

Re-plan 2026-12-02 (new chain `deps-yanked`, owner decision; `decisions.md` "Re-plan 2026-12-02: chain deps-yanked", Q16): sections 3, 5, 6.4 and 7 changed; section 16 is new. Code state for the re-plan: `main` at `e70027d`; `integration/codebase-audit` at `0b7378b`, with the same `Cargo.lock`. The re-plan changes no source file: step W13 changes two lines of `Cargo.lock`.

Revision 2026-12-02 (second gap closure, `decisions.md` "Revision 2026-12-02 (second)"): sections 2.3, 3, 4, 5, 6.1, 6.3, 6.4, 7 and 8 changed; section 17 is new. Code state for the revision: `main` at `3179fda`; every chain is landed except `owner-capture`, `contract-fixtures` and `contract-mock`, which are not built. The revision changes `crates/cli/src/wiring.rs` and `crates/cli/src/main.rs` (step R76), `crates/risk/src/pretrade.rs` (steps J11 and J12: comments and one equal comparison), `deploy/cron.example` (steps R77 and R78) and one doc comment of `crates/validate/tests/prop_core.rs` (step V27). No question was put to the owner.

## 1. Scope

Every confirmed finding of the source audit (section 4) is fixed or pinned in the crate that owns it. One read-only command, `trader capture`, stores the real Alpaca paper responses so that parsers and `pt-mock-alpaca` are tested against them. Property tests, fault injection, strict lints and T2 and T3 guardrails are added.

## 2. Sources

### 2.1 Digest items used

| Item | Determines |
| --- | --- |
| S1-R46 | Idempotent submission by client order id and recovery after a restart: AF-01, AF-05, R-567, R-568 |
| S1-R45 | The risk gate runs before any order leaves: AF-05, AF-06, AF-10, AF-32, AF-33 |
| S1-R47 | Append-only records as the only source of P&L: AF-07, AF-18 |
| S1-X13, S1-R65 | Stored data is never overwritten: ST-06 |
| S1-X10, S1-R55 | Decimal money and newtypes: ST-01, AF-10, AF-11, AF-31 |
| S1-R56, S1-R57 | Injected clock, repeatable runs: ST-08, ST-09, ST-26, ST-27 |
| S1-X08, S1-X12 | Strategy code holds no broker or storage code: ST-08 |
| S1-R73 | Signals and orders must match exactly; a mismatch is a bug: AF-17 |
| S1-R75, S1-R04 | Paper against shadow daily returns is the pass condition: AF-09 |
| S1-R76 | Failure drills leave ledger and broker in agreement: R-567, R-569; the fault hooks that drive them: R-638 to R-642 |
| S1-R77 | Heartbeat with alerting: AF-04 |
| S1-R78 | A kill switch that flattens: AF-02, AF-05, AF-07 |
| S1-X15, S2-X07 | Credentials stay out of the repository: capture redaction (R-583, R-628, R-630, R-631, R-649), ST-25 |
| S2-I02, S2-I04, S2-I05, S2-I06, S2-I09 | Paper host, data host, order endpoint, client order id, auth headers: the capture requests |
| S2-C27 | 200 historical requests per minute on Basic: AF-14 |
| S2-C20, S2-R18 | Random partial fills on paper: R-567 seeds partial fills |
| S2-R16, S2-R17, S2-C23, S2-I03, S2-R30, S1-R66, S1-C31, S2-C22 | Which feed serves daily bars is not known: the capture requests both feeds |
| S2-X03 | No live endpoint: ST-23 |
| S2-R01 | Check anything not marked OPENED against its primary source: the capture |
| S2-R22 | The owner places the keys: the capture is an owner step |

### 2.2 Conflicts

| Conflict | State |
| --- | --- |
| K14, K18, K22 | Unresolved. `data.feed` stays a config value with default `sip` (`decisions.md` Q5). `MANIFEST.json` of the capture records the status of both feeds. |
| K04, K05, K06, K07, K09, K10, K11, K15, K16, K17, K19, K20, K21 | Settled by earlier decisions; not reopened. |
| K01, K02, K03, K08, K12, K13 | No effect on this goal. |

### 2.3 Audit coverage

| Read | Files |
| --- | --- |
| In full | Every file under `crates/{gate,core,live,portfolio,risk,engine,strategy,calendar,stats,vector,store,alpaca,data,config,ops,shadow,validate,cli}/src` except the `error.rs` and `lib.rs` files named below; `crates/store/migrations/*.sql`; `deploy/`; `config/*.example.toml`; `.github/workflows/ci.yml`; `.devteam/config` |
| Declarations only | `crates/mock-alpaca/src/{server,state,routes}.rs`; `error.rs` and `lib.rs` of `data`, `engine`, `ops`, `shadow`, `validate`, `vector`, `stats`, `calendar`, `config`, `portfolio` |
| By scan | `crates/*/tests`: wall-clock calls, fixture includes, the tests named in section 4; every item name under `crates/*/src` counted against `src` and `tests`; Clippy with the lints of ST-10 and ST-12 and four candidate lints on `--lib --bins` |
| Read for the 2026-12-01 revision, at `81253b7` | In full: `crates/mock-alpaca/src/server.rs`, `crates/mock-alpaca/src/state.rs`, `crates/ops/src/report.rs`. In part: `crates/core/src/money.rs` (`Price`), `crates/store/src/ops.rs` (trials and backtests), `crates/gate/src/gate.rs` (`authorize`, `authorize_first_order`), `crates/mock-alpaca/src/routes.rs` (`respond`). The test files `reply_next.rs`, `reject_nth.rs`, `backtest_register.rs`, `off_ledger_insert.rs`, `status_gross.rs`, `percent_encode_single.rs`, `first_order_id_prefix.rs`, `try_alert.rs` |
| Read for the second 2026-12-01 revision | In full: `crates/engine/src/book.rs`, `crates/engine/tests/book_apply.rs`, `crates/risk/src/pretrade.rs` and `crates/config/tests/validation_rate.rs` at `1b50b28`; `crates/risk/src/pretrade.rs` and `crates/risk/tests/overflow.rs` at `bd95f59`; `crates/live/src/rebalance.rs` and `crates/live/tests/rebalance_signal_close.rs` at `70044ca`; `crates/data/src/capture.rs`, `crates/data/tests/capture_failed.rs`, `capture_replace.rs` and `capture_common/mod.rs` at `634ad2e`. In part: `crates/engine/src/decision.rs` (`decide`, `finish`), `crates/portfolio/src/orders.rs` (`plan_orders`), `crates/core/src/types.rs` (`OrderIntent`), `crates/config/src/config.rs` (`Config`, `validate`), `crates/live/tests/rebalance_legs.rs`, `crates/live/tests/rebalance_late_pins.rs`. By scan: the text `OrderIntent {` and the attributes `allow(clippy::` under `crates/` at `1b50b28` and `bd95f59`; `record_alert` under `crates/live/src` at `70044ca`; the diff of `crates/config` and `crates/core` from `0708e82` to the parent of step C18 (`crates/config/src/lib.rs` only) |
| Read for the 2026-12-02 revision, at `7eb7f46` | In full: `crates/risk/src/pretrade.rs`, `crates/portfolio/src/orders.rs`, `crates/shadow/src/replay.rs`. In part: `crates/engine/src/decision.rs` (`finish`, `decision_to_json`), `crates/engine/src/simulate.rs` (`trade`), `crates/validate/src/crosscheck.rs`, `crates/cli/src/cmd_backtest.rs` (the `NotComparable` arm), `crates/shadow/src/fidelity.rs`, `crates/config/src/config.rs` (the limits of `validate`). By scan: `check_orders` and `rejected` under `crates/*/src`; `rejected` and `Rejection::` under `crates/*/tests`. The draft test of step V22 (not committed). Run on a copy outside the repository: the batches of R-659 and of AF-33 and 3,000,000 generated batches against `check_orders` as built; on a trial of step J09 (not committed), the tests of `pt-risk`, `pt-engine`, `pt-validate` and `pt-shadow`, the cases of R-659 and 2,000,000 generated batches against clauses (b) to (f) of R-614; on a trial of steps J09 and J10 (not committed, at `a4c17be`), the tests of `pt-risk`, `pt-engine`, `pt-validate` and `pt-shadow`, the cases of R-659 and R-660, 2,000,000 generated batches against the outcome as built and against clauses (b) to (g) of R-614, and 1,000,000 batches of `plan_orders` against the outcome as built |
| Read for re-plan 1 of chain `live-faults`, at `b8c3273` | In full: `crates/live/src/reconcile.rs`, `crates/live/tests/reconcile_open.rs`, `reconcile_foreign_order.rs` and `reconcile_cash.rs`. In part: `crates/live/src/cycle.rs` (the phases before a submission), `crates/live/src/error.rs`, `crates/live/src/snapshot.rs` (`expected_last_session`), `crates/alpaca/src/account.rs`, `crates/mock-alpaca/src/server.rs` (the seeds and the fault hooks), `crates/mock-alpaca/src/routes.rs` (the account route), `crates/store/src/trading.rs` (the ledger accessors), `crates/live/tests/common/mod.rs` (`LiveFixture::new`), `crates/live/tests/reconcile_position.rs`; `crates/live/tests/cycle_fault_sweep.rs` at `bea1ed0`; the test file of step O95 (not committed). Run in the re-plan worktree, not committed: the paths of R-661 and the sweep of R-662 against `reconcile` as built; a trial of D-114 with every test of `pt-live` (`decisions.md`, "Trials") |
| Read for the second 2026-12-02 revision, at `3179fda` | In full: `crates/cli/src/main.rs`, `wiring.rs`, `cmd_data.rs` and `cmd_capture.rs`; `crates/alpaca/src/endpoints.rs`; `crates/risk/src/pretrade.rs`; `deploy/cron.example` and the launchd example; `crates/cli/tests/deploy_files.rs` and `wiring_rate.rs`; `crates/validate/tests/prop_risk.rs`, `prop_engine_vector.rs`, `prop_stats.rs`, `prop_strategy.rs` and `common/prop.rs`. In part: `crates/cli/src/cmd_run.rs`, `cmd_kill.rs` and `cmd_backtest.rs` (the calls before `build_client`); `crates/risk/tests/overflow.rs` (the quantity-0 test); `crates/config/src/secrets.rs` (`load_api_keys`); `crates/stats/src/pbo.rs` (the `Err` returns); `crates/validate/tests/prop_core.rs` (`decimals`); `main.rs` and `wiring.rs` of the parent of step R69. Run: the `trader` binary of `main` with a refused override (`decisions.md`, "Trials") |
| Not examined, by `decisions.md` Q11 | Whether a real input can overflow `Price::notional` at its four call sites outside `pt-ops`: `crates/engine/src/book.rs`, `crates/engine/src/simulate.rs`, `crates/engine/src/cost.rs`, `crates/shadow/src/daily.rs` |
| Not read | `config/.secrets.toml`, any `.env`, `var/` |

## 3. Constraints

- Store: one new migration, `0006`. A database at version 5 must open and keep every row.
- Unchanged: every formula of old 5.10; the decision JSON layout; client order id formats; the order of run phases; exit codes 0, 1, 2, 3, 4; `config_hash`; every registered trial hash; every existing command, flag, config key and output line except the rows of section 6.4.
- The twenty workspace packages stay (R-001).
- Dependencies: no crate new to the workspace at run time; `pt-data` gains the workspace dependency `serde_json` (step G26). One new dev-dependency, `proptest` 1 with `default-features = false, features = ["std"]` (MIT OR Apache-2.0), in `pt-validate` only, which also gains the dev-dependencies `pt-portfolio`, `pt-risk` and `pt-gate`. `proptest` is not in the local cargo cache: step V19 needs crates.io once.
- `Cargo.lock` changes only in step G26, in step W13 of chain `deps-yanked` and in the chains `properties-money` and `properties-system`, which come after both.
- Tests use fake keys, `pt-mock-alpaca` and loopback. No agent reads a secrets file, a `.env` file or `var/`.
- The capture changes nothing in `pt-alpaca`: `AlpacaError::RateLimited` and `AlpacaError::Server` carry no body, and `percent_encode` stays `pub(crate)` (`decisions.md` Q7).
- `serde_json` 1.0.154 is built with the features `default` and `std` only at `39eeabb`; `preserve_order` and `arbitrary_precision` stay off (`decisions.md` Q9).
- `pt-data` gains no dev-dependency. Its capture tests build scratch directories under `std::env::temp_dir()` through `crates/data/tests/capture_common/mod.rs`.
- Chains `guardrails` (landed) and `skeleton`, `mock-faults`, `redact`, `alpaca-timeout`, `gate-doors`, `store-atomic` and `ops-alerts` (reviewed, merged into `integration/codebase-audit`) get no new step. The signatures of 6.1 they built do not change.
- The 2026-12-01 revision changes one source file, `crates/ops/src/report.rs`. `pt-mock-alpaca` and `pt-store` get tests only; `pt-gate` and `pt-alpaca` get nothing. No `Store` accessor is added (D-86).
- `Price::notional` and its four call sites outside `pt-ops` do not change (`decisions.md` Q11).
- Chains `risk-overflow`, `engine-book`, `stats-pbo`, `config-rate`, `live-hygiene`, `live-rebalance`, `data-hygiene`, `strategy-cast`, `mock-pins`, `capture` and `store-pins` are built. This revision gives them no new step. The signatures and the behaviour they built do not change. Chain `live-hygiene` got the tests-only step O96 from its own re-plan.
- The second 2026-12-01 revision changes no source file. Its five new steps (K33, G42, G43, O97, O98) are tests only. O96 belongs to chain `live-hygiene` (re-plan 1 of that chain).
- Not reopened: pin G-03 / old 457; `decisions.md` Q11; old 146 and old 448 (an ineligible symbol closes with its reason recorded and no alert).
- `OrderIntent` keeps its public fields (standards precedence row 10).
- Pins of `decisions.md` stay: G-01 to G-04, G-26, G-27, G-50 to G-52, G-57 to G-59, G-61 to G-63, G-90, G-91, G-93.
- The landed chains and the chains in flight (`ops-overflow`, `live-rebalance-pins`, `validate-fixes`, `shadow-fixes`, `live-alerts`, `live-killswitch-intents`) get no new step from the third 2026-12-01 revision. The signatures and the behaviour they built do not change.
- The third 2026-12-01 revision changes six source files: `crates/alpaca/src/error.rs`, `crates/live/src/killswitch.rs`, `crates/live/src/context.rs`, `crates/live/src/rebalance.rs`, `crates/live/src/settle.rs` and `crates/shadow/src/fidelity.rs`. No observable behaviour of 6.3 changes; 6.4 row 11 is narrowed (D-105). `LiveError` and `OpsError` gain no variant and no `From` implementation. `AlpacaError::is_order_reject` does not change.
- `fidelity` keeps its signature. A store failure inside a replay is returned, not counted (`decisions.md` Q12, D-105); every other replay error stays one mismatch, as step P23 built it.
- The landed chains and the chains in flight (`properties-money`, `cli-wiring`, `capture-pins`, `engine-close`, `shadow-replay-store`, `live-killswitch-intents`, `alpaca-not-cancelable`) get no new step from the fourth 2026-12-01 revision. The signatures and the behaviour they built do not change.
- The fourth 2026-12-01 revision changes no source file. Its one new step, R75, is tests only.
- `target_weights` keeps the order of old 5.10.3: clamp, gross scale, `round6` (`decisions.md` Q13, D-106).
- `backtest crosscheck`, `validate dsr`, `validate pbo` and `validate benchmark` keep `Store::open` and create no directory (`decisions.md` Q2, D-109).
- The 2026-12-02 revision changes one source file, `crates/risk/src/pretrade.rs` (steps J09 and J10). `check_orders` keeps its signature, `GateOutcome`, `Rejection` and the order of its checks. Step J09 changes only the listing order of `rejected` (6.4 row 21, D-110; `decisions.md` Q14). Step J10 changes only which orders that passed the first three checks are approved in a batch over the gross cap (6.4 row 22, D-113; `decisions.md` Q15).
- After step J10 an order approved before it is approved or rejected `Gross`; an order rejected before it is rejected with the same reason. A batch within the gross cap, a batch that cannot be valued and a batch of `plan_orders` keep their outcome.
- No file of `pt-engine`, `pt-validate` or `pt-shadow` changes in the 2026-12-02 revision. The decision JSON keeps its layout; the entries of its `rejected` array follow the order of `GateOutcome.rejected`. `replay_decision` keeps comparing the stored and the replayed outputs as text.
- The landed chains and the chains in flight get no new step from the 2026-12-02 revision. Steps V19, V20 and V21 of `properties-money` are committed and keep their rows; the row of V22 keeps its text. `properties-money` gains `risk-rejected-order` in its After column.
- Re-plan 1 of chain `live-faults` changes one source file, `crates/live/src/reconcile.rs` (step O106). `reconcile` keeps its signature, `ReconcileReport`, the halt reasons and the order of its checks, and the requests of each path with their order (D-115). One observable behaviour changes: 6.4 row 23 (D-114). No `Store` interface is added.
- The landed chains and the other chains in flight get no new step from re-plan 1 of chain `live-faults`. Steps O91 to O94 are committed and keep their rows; the row of O95 keeps its text. R-569 keeps its text.
- Step W13 changes the `version` and the `checksum` of the `pin-project-lite` entry of `Cargo.lock`, 0.2.18 to 0.2.19, and nothing else (D-116; `decisions.md` Q16). No `Cargo.toml`, no source file, `deny.toml`, `.github/workflows/` or `.devteam/config` changes. `pin-project-lite` is not compiled for the host: the dependency tree of the host is the same before and after.
- The `unmaintained` warnings for chrono and chrono-tz stay warnings (`decisions.md` Q6).
- The landed chains and the other chains in flight get no new step from the re-plan that adds chain `deps-yanked`. `properties-money` gains `deps-yanked` in its After column; steps V19, V20 and V21 are committed and keep their rows; the row of V22 keeps its text.
- The second 2026-12-02 revision gives no landed chain a new step or a changed step row. Chains `owner-capture`, `contract-fixtures` and `contract-mock` keep their rows and their After columns.
- Step R76 changes when a refused endpoint override is reported by the six commands with a minimum stage, and nothing else (D-117). The message `endpoint not allowed: <url>`, exit code 1, the stage check and the key load before it, and every run with loopback overrides or with none are as built. `build_client` keeps its signature. `crates/cli/src/main.rs` holds no `build_client` and no `load_config` (the test of step R69). `cancel-open`, `flatten` and `backtest run` are not changed.
- Steps J11 and J12 change no behaviour of `check_orders` (D-119): J11 replaces one comparison by an equal one and its comment; J12 changes doc-comment lines only.
- Steps R77 and R78 change `deploy/cron.example` only (D-118). The launchd example, `crates/cli/tests/deploy_files.rs` and every key of R-593 are not changed.
- Step V27 changes the doc comment of `decimals` only (D-120). The generator of R-611 (D-108) is not edited.
- The cells of R-614 clause (f), R-615, R-616 and R-617 state what the tests of steps V22 to V25 assert (D-121). Those tests are not edited.
- `docs/reference/`, `REVIEW.md`, earlier design documents: not edited. `.devteam/config` and `.github/workflows/`: edited only by the `guardrails` chain.

## 4. Findings

Order: order safety, money correctness, data integrity, broker contract, hygiene. "Fix" names the requirement.

| ID | Class | Where | What the code does | Consequence | Fix |
| --- | --- | --- | --- | --- | --- |
| AF-01 | order safety | `crates/live/src/rebalance.rs` `PlannedOrder`, `order_rows`, `stored_orders` | Drops `OrderIntent.leg`; every row gets leg 1 and id suffix `-1` | A position that changes sign plans two rows with one id; `insert_decision_with_orders` returns `Duplicate`; every run fails; no position can ever flip | R-557, R-558, R-559 |
| AF-02 | order safety | `crates/alpaca/src/http.rs` `HttpClient::new` | Builds the `ureq` agent with no timeout | A stalled connection blocks `trader run` for ever with the run lock held; later runs exit 3; `flatten` can block the same way | R-573, R-574 |
| AF-03 | order safety | `crates/live/src/rebalance.rs` readiness check | Checks the raw bar on the reference date only | A universe symbol with no adjusted close on the signal date becomes ineligible, gets weight 0 and a held position in it is closed without a warning (carried finding) | R-560 |
| AF-04 | order safety | `crates/live/src/rebalance.rs` (4 calls at `0708e82`, 5 since step O83), `crates/live/src/settle.rs` (2 calls) | Writes `data_not_ready`, `late_rebalance_skipped`, `asset_missing`, `not_tradable`, `incomplete_fill`, `order_abandoned` with `Store::record_alert` | These six warnings are never logged, scrubbed or posted to the webhook | R-561, R-562, R-607 |
| AF-05 | order safety | `crates/live/src/submit.rs` `submit_planned`; `crates/gate/src/gate.rs` `authorize` | Sends every `Intent` row; `authorize` accepts a `pt-flatten-` id | A flatten row left `Intent` by a failed POST is sent by the next daily run without the position check of `authorize_kill_switch`; it can open a short | R-553, R-563 |
| AF-06 | order safety | `crates/gate/src/gate.rs` `authorize_first_order` | Compares symbol, side, quantity and day, not the id | Any `Intent` row with those values is sent as the first order | R-554 |
| AF-07 | order safety | `crates/live/src/killswitch.rs` `flatten` | Calls `insert_order`, then `mark_off_ledger` | A stop between the two leaves an on-ledger flatten order in an empty ledger; its fill is booked before the opening balance and reconciliation breaks for ever | R-596, R-564 |
| AF-08 | money | `crates/ops/src/report.rs` `status_json` | `gross_exposure = abs(sum of signed position values) / equity` | A long and short book reports net exposure under the key `gross_exposure` | R-606 |
| AF-09 | money | `crates/shadow/src/daily.rs` `shadow_day` | Simulates every sent order of the day, off-ledger ones included | A flatten sent before the opening balance gives the shadow book a position the paper book never had; the daily difference is wrong | R-603 |
| AF-10 | money | `crates/risk/src/pretrade.rs` `check_orders` | `o.qty as i64`, `before + delta`, `Decimal` multiplication, all unchecked | A quantity above `i64::MAX` wraps to a negative position; an overflow panics | R-599 |
| AF-11 | money | `crates/engine/src/book.rs` `apply_fill` | `expect` on the quantity; unchecked `+=` and `-=` | A panic path in library code | R-600, R-601 |
| AF-12 | money | `crates/validate/src/runner.rs` `PERIODS_PER_YEAR` | Annualises with the constant 252 | `stats.periods_per_year` is ignored by `backtest run` and used by `validate benchmark` | R-608 |
| AF-13 | money | `crates/cli/src/strategies.rs`, `crates/ops/src/report.rs` | The binary always runs `tsmom-v1`; `strategy.id` is only hashed and used as the trial family of the report | A config with another `strategy.id` runs `tsmom-v1` and reports 0 trials | R-590 |
| AF-14 | money | `crates/cli/src/wiring.rs` `REQUESTS_PER_MINUTE` | Passes the constant 180 to the limiter | `data.max_requests_per_minute` is ignored (carried finding) | R-589, R-594 |
| AF-15 | data integrity | `crates/validate/src/runner.rs` `run_and_record_with` | `save_backtest_with_capital`, then `register_trial` | A stop between the two stores a run whose trial is not counted; the Deflated Sharpe Ratio is then too high | R-597, R-609 |
| AF-16 | data integrity | `crates/shadow/src/signoff.rs` `write_signoff` | `fs::write` to the final path | A stop during the write leaves a truncated sign-off report | R-604 |
| AF-17 | data integrity | `crates/shadow/src/fidelity.rs` `fidelity` | Returns the error of the first decision that cannot be replayed | `status.json`, `status.md` and `signoff.md` are not written while one decision cannot be replayed | R-605 |
| AF-18 | data integrity | `crates/store/migrations/` | `order_events` has no append-only trigger | The order audit trail can be updated or deleted | R-598 |
| AF-19 | data integrity | `crates/stats/src/pbo.rs` `pbo_cscv` | `Vec::with_capacity(n_combinations)` with no upper limit; config allows any even `pbo_partitions` | `pbo_partitions = 40` asks for 1.1 TB and aborts | R-602 |
| AF-20 | broker contract | `crates/alpaca/tests/fixtures/*.json`, `crates/mock-alpaca/src/routes.rs` | Fixtures and mock responses are written by hand from documentation | No parser has been run against a real response (old 2.4) | R-575 to R-588 |
| AF-21 | hygiene | `crates/live/src/submit.rs`, `crates/live/src/killswitch.rs` | Match `403 \| 422` inline; `AlpacaError::is_order_reject` has no caller | Two definitions of a broker reject (against fixes F-05) | R-570 |
| AF-22 | hygiene | `crates/alpaca/src/data.rs` `percent_encode` | A second copy of `orders_read::percent_encode` | Duplicate helper | R-572 |
| AF-23 | hygiene | `crates/live/src/error.rs` `LiveError::FirstOrderExhausted` | No constructor, no match, no test | Unreferenced variant | R-571 |
| AF-24 | hygiene | `crates/cli/src/cli.rs` line 4 | `#![allow(dead_code)]`; removing it produces no warning | Redundant attribute | R-591 |
| AF-25 | hygiene | `crates/config/src/config.rs:64`, `crates/data/src/quality.rs:79,80` | `expect("valid date")` in library code | Panic paths (ST-10) | R-552 |
| AF-26 | hygiene | `crates/live/src/first_order.rs:42,147,167`, `crates/live/src/cycle.rs:226`, `crates/strategy/src/vol.rs:10` | `usize as u32`, `usize as i32` | Truncating casts (ST-12) | R-552 |
| AF-27 | hygiene | `crates/cli/src/cmd_data.rs` (5 functions), `crates/cli/src/cmd_backtest.rs` `run` | Loads the config twice per command; repeats the body of `wiring::open_store` | Duplicate code | R-592 |
| AF-28 | hygiene | `crates/engine/src/cost.rs:87` | `round_dp` with the implicit rounding mode | ST-02 | R-610 |
| AF-29 | hygiene | `deploy/cron.example`, `deploy/launchd/com.paper-trader.run.plist.example` | No working directory, no `PT_CONFIG`, no `PT_SECRETS_FILE` | Installed as written, the job fails: no config path, and `var/` resolves against `/` | R-593 |
| AF-30 | hygiene | `crates/alpaca/tests/loopback_no_wait.rs` (3 tests), `crates/engine/tests/backtest_speed.rs` (1), `crates/stats/tests/pbo_speed.rs` (1), `crates/ops/tests/alert_failure.rs` (1) | Assert on elapsed wall-clock time inside CHECK | Load-sensitive tests in T1 (ST-26) | R-622 |
| AF-31 | money | `crates/ops/src/report.rs` `status_json` | Values each position with `Price::notional`, an unchecked `Decimal` multiplication | A position whose value exceeds `Decimal::MAX` panics inside `write_status`; neither `status.json` nor `status.md` is written (`decisions.md` Q11) | R-606 |
| AF-32 | data integrity | `crates/risk/src/pretrade.rs` `check_orders` | Pushes the `NoEquity`, `OrderNotional` and `WeightCap` rejections while it walks the input and appends the `Gross` rejections afterwards | `rejected` is not in input order when a per-order rejection follows an order rejected `Gross`; the stored decision and `SimResult.rejected` list the batch in that order (`decisions.md` Q14) | R-659 |
| AF-33 | order safety | `crates/risk/src/pretrade.rs` `check_orders` | Tests an order as reducing against the position left by every earlier order that passed the first three checks, an order later rejected `Gross` included | With held -8 A and +1000 B, both priced 1, equity 100, `max_order_notional` 1000, `max_weight` 0.1, `max_gross` 1 and the orders [buy 18 A, sell 9 A]: the buy is rejected `Gross`, the sell is approved, and the approved order alone takes A to -17, a value of 17 against a weight cap of 10 (old 5.10.4, old 181). No batch of `plan_orders` reaches it: a symbol gets at most two orders and the first closes the position to zero | R-660 |
| AF-34 | data integrity | `crates/live/src/reconcile.rs` `reconcile` | On the first run appends the opening balance after its third broker request, then makes up to three more (`/v2/orders`, `/v2/positions`, `/v2/account`) | A failure of one of the three leaves a ledger entry written by a failed run: with the body `{` on `GET /v2/orders` the run is `Failed` and the paper ledger goes from 0 to 1 entry (step O95, R-569). The entry holds the true account cash and the next run goes on from it | R-662 |
| AF-35 | hygiene | `crates/cli/src/main.rs` `dispatch`, `crates/cli/src/wiring.rs` `build_client` (since step R69) | Checks `PT_ALPACA_TRADING_URL` and `PT_ALPACA_DATA_URL` only inside `build_client`, which each command module calls after its config load and, in `calendar sync`, `data ingest`, `universe verify` and `run`, after its store | A refused override is reported after the directory and the database of the store were created (`run`: after the run lock and the store), and a config problem is reported before it. Before step R69 `dispatch` refused the override before any command module ran. No request is sent in either case | R-664 |
| AF-36 | hygiene | `deploy/cron.example` lines 2 and 13 | Redirects the output to `/home/you/paper-trader/var/run.log`; the header says the keys come from the environment "or a file you source yourself" | With no `var/` the shell cannot open the log and never starts `trader run --if-due`; the header contradicts the `PT_SECRETS_FILE` line, which names a file that `trader` reads itself | R-665, R-666 |
| AF-37 | hygiene | `crates/risk/src/pretrade.rs` lines 36 and 79 | The doc comment of `check_orders` says each order sees the position left by the approved orders; a comment in `step` says every quantity is at least 1 and uses `cmp` to avoid a mutant it calls equivalent | Both are wrong: the first walk uses the position left by every earlier order that passed the first three checks (AF-33), and an order of quantity 0 reaches `step` (D-99), where `<=` differs from `<` | R-667, R-668 |
| AF-38 | hygiene | `crates/validate/tests/prop_core.rs` line 12 | The doc comment of `decimals` says the 96-bit cap applies at 12 places | It also applies at 11 places: 10^29 exceeds 2^96 - 1 | R-669 |

Scan results with no finding:

| Scan | Result |
| --- | --- |
| Items under `crates/*/src` referenced by neither `src` nor `tests` | None besides AF-23 |
| Manifest dependencies unused | None (`crates/archtest/tests/unused_deps.rs` passes) |
| Config keys read by no code | None besides AF-12, AF-13, AF-14 |
| `unwrap` in library or binary code | None |
| The three flaky tests of the fixes gap list | Their test files use no clock, sleep, port or shared file; no cause found; unchanged |

Behaviours examined and left as they are:

| Behaviour | Reason |
| --- | --- |
| An intent one session late is still sent (`submit_planned`) | Pinned by R-285 |
| A held symbol outside the decision universe (not configured, without a stored asset snapshot, or not tradable) is checked for a raw bar of the reference date and not for an adjusted close. With the raw bar present, `plan_orders` returns `PortfolioError::MissingPrice`; `rebalance` returns `LiveError::Engine` and writes no decision, no order and no alert | Pin G-03 / old 457, not reopened: the position is not closed silently, the call fails; pinned by R-650 (D-94) |
| Reconciliation can halt while the broker's activity feed lags its positions | Fails closed; the owner clears the halt (old D-21) |
| A cleared `daily_loss` or `drawdown` halt is set again by the next run while the breach persists | Unspecified; pinned by R-565 |
| `estimate_risk` makes a symbol with a shorter history than the shared window ineligible (`gap`) | Conservative; R-146 and R-448 unchanged |
| `orders_since` loses an order on an exact `submitted_at` tie at a page boundary | Accepted in fixes F-25 |
| The kill-switch commands take no run lock; SQLite waits 5 s for a writer | By design: the kill switch must work while a run is stuck |
| `trial_hash` writes `asset_class` with `Debug` | Registered hashes must stay valid |
| `dispatch` builds the Alpaca client once to check the keys and `cmd_capture::capture` builds it again, so the keys are loaded twice | No observable effect; every command with a minimum stage shares the first build (`decisions.md` revision, "Manifest and command") |
| `HttpClient` drops the body of a 429 and of a 5xx reply | `decisions.md` Q7: `pt-alpaca` is not changed; the capture file is empty (D-63) |
| The mock answers a request by the first of `fail_next`, `reject_nth`, `reject_next`, `reply_next`, the key-header check and the route; a fault hook answers a request without key headers; the `reject_nth` countdown counts every recorded request | Unspecified; pinned by R-638 to R-641 (D-79, D-80, D-81) |
| `reply_next` compares its `path` with the request path without the query | Unspecified; pinned by R-642 (D-82) |
| `save_backtest_and_register` compares neither the family nor the hash of the run with those of the trial | It has no production caller at `81253b7`; `run_and_record_with` (step V18) passes one family and one hash to both; pinned by R-643 (D-83) |
| A NaN trial Sharpe is refused by the `NOT NULL` constraint on `trials.sharpe`, not by a check in Rust | Fails closed, nothing stored; the variant is pinned by R-644 (D-84) |
| `status.json` keeps a held symbol that has no raw bar in `positions` with `value: null`; a sum of absolute values above `Decimal::MAX` gives `gross_exposure: null` | Unspecified; pinned by R-645 and R-646 (D-85) |
| In the first-order stage `first_order_already_sent` is reported before the id prefix is looked at | The order of checks of 6.3 is unchanged; pinned in R-554 (D-87) |
| `Price::notional` multiplies unchecked at `crates/engine/src/book.rs`, `simulate.rs`, `cost.rs` and `crates/shadow/src/daily.rs` | `decisions.md` Q11: not changed and not examined (2.3) |
| Until chain `live-killswitch-intents` lands, `submit_planned` returns `LiveError::Gate(GateError::KillSwitchOnly)` at a `pt-flatten-` `Intent` row and sends no row after it | Fails closed; accepted (`decisions.md` revision 2026-12-01, D-89); R-563 replaces it |
| In `rebalance` the raw-bar check of the reference date comes before the adjusted-close check of the signal date; when both fail, only `no bar for <symbols> on <reference date>` is raised | As built by step O83; the message of old 304 stays; pinned by R-651 (D-95) |
| `Book::apply` with a quantity of 0 moves cash by the cost, creates no position entry and leaves a held quantity unchanged | Unspecified; pinned by R-647 (D-90) |
| `Book::apply` reports its overflow cases with `EngineError::Invalid` texts that no test pins | `simulate`, its one caller at `1b50b28`, passes the error on unread; the variant is the contract (D-91) |
| `capture` returns `DataError::Invalid` for an empty universe and for a `today` with no date 30 days before it, before `out_dir` is created and before any request | Unspecified; fails closed; the binary reaches neither; pinned by R-648 (D-92) |
| A scrub string that occurs in the layout text, a key or a number of `MANIFEST.json` is replaced there too; with the scrub string `"` the file does not parse and `capture` returns `Ok` | D-65: the scrub wins over valid JSON; pinned by R-649 (D-93) |
| `check_orders` does not treat an order of quantity 0 as reducing: it gets the `WeightCap` and `Gross` checks | `OrderIntent::new` refuses quantity 0, and no library or binary code builds an `OrderIntent` another way; fails closed; pinned in R-599 (D-99) |
| `OrderIntent` has public fields, so a caller can build one without the checks of `OrderIntent::new` | Standards precedence row 10: the type is not changed; ST-31 keeps `OrderIntent::new` the only constructor in library and binary code (D-100) |
| `target_weights` rounds to 6 places after the clamp and the gross scale, so a weight can exceed `max_weight` by at most 0.0000005; it never exceeds `round6(max_weight)` | `decisions.md` Q13: the order of old 5.10.3 stays; the property of R-613 states the bound (D-106) |
| `backtest crosscheck`, `validate dsr`, `validate pbo` and `validate benchmark` open the store with `Store::open`; with a `run.db_path` whose parent directory is missing they exit 1 with `opening store <db_path>: ...` and create nothing | `decisions.md` Q2: no command changes; `wiring::open_store` would create the directory and an empty database; pinned by R-658 (D-109) |

## 5. Components

Letters are those of the old design. `Z` is guardrails.

| Prefix | Component | Kind | Change | Owned files touched |
| --- | --- | --- | --- | --- |
| W | Workspace, `pt-archtest` | effectful (reads the tree) | Policy scans that close the lint and timeout rules; `pin-project-lite` moved past its yanked version in the lock (step W13) | `crates/archtest/tests/`, `Cargo.lock` |
| A | `pt-core` | pure | None; property tests only (in V) | none |
| B | `pt-calendar` | pure | None; property tests only (in V) | none |
| C | `pt-config` | pure, except `load` and `secrets` | Rate-limit bound; no `expect` | `crates/config/src/config.rs`, `crates/config/tests/` |
| D | `pt-store` | effectful | Migration 0006; two atomic writes; two pins of `save_backtest_and_register` (tests only) | `crates/store/migrations/0006_order_events.sql`, `crates/store/src/{db,trading,ops}.rs`, `crates/store/tests/` |
| E | `pt-alpaca` | effectful | Timeout; one `percent_encode`; captured fixtures; the predicate `is_not_cancelable` | `crates/alpaca/src/{http,data,error}.rs`, `crates/alpaca/tests/` |
| F | `pt-mock-alpaca` | effectful (test double) | Two fault hooks; the rules of 6.5 pinned (tests only); conformance to captured responses | `crates/mock-alpaca/src/{server,state,routes}.rs`, `crates/mock-alpaca/tests/` |
| G | `pt-data` | effectful | `capture`; no `expect`; the refusals before any request and the scrub limit of the manifest pinned (tests only) | `crates/data/src/{capture,lib,quality}.rs`, `crates/data/Cargo.toml`, `Cargo.lock`, `crates/data/tests/` |
| H | `pt-strategy` | pure | One cast | `crates/strategy/src/vol.rs` |
| I | `pt-portfolio` | pure | None; property tests only (in V) | none |
| J | `pt-risk` | pure | Checked arithmetic; `rejected` listed in input order; in a batch over the gross cap, approval only for an order that reduces the position left by the approved orders | `crates/risk/src/pretrade.rs`, `crates/risk/tests/` |; two comments of `check_orders` corrected, with the size comparison of `step` written as `<`
| K | `pt-engine` | pure | `Book::apply`; explicit rounding; the zero-quantity fill pinned (tests only) | `crates/engine/src/{book,simulate,cost}.rs`, `crates/engine/tests/` |
| L | `pt-vector` | pure | None; property tests only (in V) | none |
| M | `pt-stats` | pure | Combination limit | `crates/stats/src/pbo.rs`, `crates/stats/tests/` |
| N | `pt-gate` | pure, except `load_owner_file` | Two id-prefix rules | `crates/gate/src/{gate,error}.rs`, `crates/gate/tests/` |
| O | `pt-live` | effectful | Legs; readiness; alerts; kill-switch intents; atomic flatten row; casts; dead variant; the failure of a held symbol outside the decision universe and the order of the readiness checks pinned (tests only); a stale cancel recognised by a named predicate; one `warn` helper; the warning texts and the error of a warning that cannot be stored pinned (tests only); the requests of each path of `reconcile` pinned (tests only); every broker request of `reconcile` before its first store write | `crates/live/src/{rebalance,settle,submit,killswitch,first_order,cycle,error,context,reconcile}.rs`, `crates/live/tests/` |
| P | `pt-shadow` | effectful | Off-ledger orders; atomic sign-off; replay errors; a store failure of a replay returned | `crates/shadow/src/{daily,signoff,fidelity}.rs`, `crates/shadow/tests/` |
| Q | `pt-ops` | effectful | Gross exposure; `try_alert`; checked position value in `status_json` | `crates/ops/src/{report,alert}.rs`, `crates/ops/tests/` |
| V | `pt-validate` | effectful | Periods per year; atomic record; all property tests | `crates/validate/src/runner.rs`, `crates/validate/Cargo.toml`, `crates/validate/tests/`, `Cargo.toml`, `Cargo.lock` |; the doc comment of the decimal generator corrected
| R | `pt-cli`, `deploy/` | effectful | `capture` command; wiring; strategy id check; clean-up; deploy examples; the store of the four read-only commands pinned (tests only) | `crates/cli/src/`, `crates/cli/tests/`, `deploy/` |; the endpoint overrides checked before a command module runs; the cron example creates its log directory and says where the keys are read
| Z | Guardrails | effectful | T0, T2 and T3 mechanisms | `.devteam/config`, `.github/workflows/`, `deny.toml`, `.gitleaks.toml`, `.cargo/mutants.toml`, `crates/archtest/tests/`, crate-root lint attributes, `crates/engine/src/cost.rs`, the four test files of AF-30 |

## 6. Interfaces

Visibility is `pub` unless stated. Signatures not listed are unchanged.

### 6.1 New and changed signatures

```rust
// pt-gate, error.rs
pub enum GateError { /* existing */ KillSwitchOnly }
//   Display: "kill-switch orders are sent only by the kill switch"

// pt-store, trading.rs
impl Store {
    /// The order row, its creation event and `off_ledger = 1` in one transaction.
    pub fn insert_order_off_ledger(&self, o: &OrderRow) -> Result<(), StoreError>;
}
// pt-store, ops.rs
pub struct BacktestSave<'a> {
    pub family: &'a str, pub trial_hash: &'a str, pub config_hash: &'a str,
    pub initial_capital: Decimal, pub capital_source: &'a str,
    pub equity: &'a [(NaiveDate, Decimal)], pub at: DateTime<Utc>,
}
impl Store {
    /// The run, its equity curve and the trial registration in one transaction.
    /// `run` and `trial` are each stored as given; their families and hashes are
    /// not compared (D-83). `run.at` is stored truncated to the second.
    pub fn save_backtest_and_register(&self, run: &BacktestSave<'_>, trial: &TrialRow) -> Result<i64, StoreError>;
}

// pt-alpaca, http.rs
pub const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);
impl HttpClient {
    /// `new` is `with_timeout` with `REQUEST_TIMEOUT`.
    pub fn with_timeout(endpoints: Endpoints, creds: Credentials, limiter: RateLimiter,
                        sleeper: Arc<dyn Sleeper>, timeout: Duration) -> HttpClient;
}
// pt-alpaca, orders_read.rs: `percent_encode` stays pub(crate) and is the only definition.

// pt-mock-alpaca, server.rs
impl MockAlpaca {
    /// The next request with this method whose path starts with `path` is answered
    /// with `status` and `body` verbatim. It is recorded and changes no state.
    /// `path` is compared with the request path without its query (6.5).
    /// ST-13 exception (standards 5.2).
    pub fn reply_next(&self, method: &str, path: &str, status: u16, body: &str);
    /// The `k`th request from now (counting from 1) is answered with `status` and a
    /// JSON message. It is recorded and changes no state. Other requests are normal.
    /// Every recorded request counts toward `k` (6.5).
    pub fn reject_nth(&self, k: u32, status: u16);
}

// pt-data, capture.rs (new module, `pub mod capture;` in lib.rs)
/// `status`: the HTTP status, 200 for any 2xx, 0 when no HTTP status was obtained.
/// `records`: the count of 6.2; `None` unless `status` is 200. Derives `Debug, Clone, PartialEq, Eq`.
pub struct CaptureEntry { pub file: String, pub request: String, pub status: u16, pub records: Option<usize> }
/// Pure. Output as 6.2 "File format" and "Redaction". ST-13 exception (standards 5.2).
pub fn redact(file: &str, body: &str, scrub: &[String]) -> String;
/// Returns the entries unscrubbed, in request order. `Err(DataError::Invalid)` for an empty
/// universe and for a `today` with no date 30 days before it (both before `out_dir` is
/// created and before any request, D-92), and for a file or directory that cannot be
/// written. A failed request is an entry, never an `Err`.
pub fn capture(http: &HttpClient, cfg: &Config, out_dir: &Path, scrub: &[String], today: NaiveDate)
    -> Result<Vec<CaptureEntry>, DataError>;

// pt-ops, alert.rs
impl Alerter {
    /// As `alert`, but a failed store write is returned after the log line and the post.
    pub fn try_alert(&self, store: &Store, level: Level, code: &str, message: &str,
                     run_id: Option<i64>, at: DateTime<Utc>) -> Result<bool, OpsError>;
}

// pt-engine, book.rs
impl Book {
    /// Replaces `apply_fill`. Cash moves by the signed notional and the cost; a position
    /// that becomes 0 has no entry. A quantity above `i64::MAX`, a position outside `i64`
    /// and a sum or a cash value outside `Decimal` give `EngineError::Invalid`; the text is
    /// not a contract (D-91). On any error the book is unchanged. A quantity of 0 moves
    /// cash by the cost only and changes no position (D-90). The multiplication inside
    /// `Price::notional` stays unchecked (`decisions.md` Q11).
    pub fn apply(&mut self, fill: &Fill) -> Result<(), EngineError>;
}

// pt-live, error.rs: `LiveError::FirstOrderExhausted` is removed.

// pt-alpaca, error.rs
impl AlpacaError {
    /// True exactly for `Rejected` with status 422: the broker's answer to the cancel of
    /// an order that can no longer be cancelled (D-101). `is_order_reject` is unchanged.
    pub fn is_not_cancelable(&self) -> bool;
}

// pt-live, context.rs
/// Raises one warning of `settle` or `rebalance` through `Alerter::try_alert` at
/// `Level::Warn` with no run id (D-103). `OpsError::Store(e)` gives `LiveError::Store(e)`;
/// `OpsError::Io(e)` gives `LiveError::Invalid("alert <code>: <e>")` (D-102).
pub(crate) fn warn(ctx: &LiveContext, code: &str, message: &str, at: DateTime<Utc>)
    -> Result<(), LiveError>;

// pt-cli, wiring.rs (binary crate)
/// The hosts of the client: `Endpoints::production()` when neither `PT_ALPACA_TRADING_URL`
/// nor `PT_ALPACA_DATA_URL` is set, else `Endpoints::with_overrides`, which refuses a host
/// that is not loopback (D-117). Called by `dispatch` after `load_keys`, for a command with
/// a minimum stage, and by `build_client`.
pub fn endpoints() -> anyhow::Result<Endpoints>;

// pt-validate, tests/common/prop.rs (test support, not library code)
pub fn runner() -> proptest::test_runner::TestRunner;   // 256 cases, fixed seed, no persistence
```

### 6.2 `trader capture`

Step names: "identifier step", "tree scrub" and "text scrub" are the three steps of the Redaction row.

| Item | Value |
| --- | --- |
| Command | `trader capture --out <dir>` |
| Minimum stage | `ingest`; below it exit 4 and no request |
| Needs | API keys, config. Without keys: exit 1 and no request |
| Scrub strings | The API key id and the secret key, passed by `cmd_capture::capture` in that order |
| `<today>` | The UTC date of the system clock, `chrono::Utc::now().date_naive()`, read once in `cmd_capture::capture` and passed to `capture`. The broker clock is not asked. `<today-Nd>` is `today` minus `N` whole days. Every date is written `YYYY-MM-DD` |
| Requests | GET only, in this order: `/v2/account`, `/v2/clock`, `/v2/calendar?start=<today-30d>&end=<today>`, `/v2/assets/<first universe symbol>`, `/v2/positions`, `/v2/orders?status=all&direction=desc&limit=50`, `/v2/account/activities/FILL?direction=desc&page_size=50`, then on the data host `/v2/stocks/bars?symbols=<symbol>&timeframe=1Day&start=<today-14d>&end=<today-1d>&adjustment=<a>&feed=<f>&limit=10000&sort=asc` for (`sip`, `raw`), (`sip`, `all`), (`iex`, `raw`), (`iex`, `all`). The first universe symbol is sent verbatim, with no percent-encoding |
| Retries and pages | Only those of `HttpClient` (6.3): a 429 is sent again four times, a 5xx four times, anything else never. `capture` adds no retry. A `next_page_token` is not followed: eleven requests when none is retried |
| Refused before any request | An empty `cfg.universe`, then a `today` with no date 30 days before it (`today` within 30 days of `NaiveDate::MIN`): `capture` returns `DataError::Invalid`, sends no request and does not create `<dir>`. The 14-day and the 1-day date exist whenever the 30-day date does. The binary reaches neither case: config validation refuses an empty universe, and `<today>` is the system date (D-92) |
| Files | `account.json`, `clock.json`, `calendar.json`, `asset.json`, `positions.json`, `orders.json`, `activities.json`, `bars_sip_raw.json`, `bars_sip_all.json`, `bars_iex_raw.json`, `bars_iex_all.json`, `MANIFEST.json`. All twelve exist after a capture that returns `Ok`, whatever the status of each request |
| Status of an entry | From the result of `get_trading` or `get_data`: `Ok` (any 2xx) gives 200; `AlpacaError::Rejected { status, .. }` gives `status`; `RateLimited` gives 429; `Server { status }` gives `status`; every other error gives 0 (no HTTP status was obtained) |
| File content | Status 200: `redact` of the body. `Rejected` (a status that is not 2xx, 429 or 5xx): `redact` of the reply body. 429, 5xx and 0: an empty file of 0 bytes |
| File format | A body that parses as JSON is written by `serde_json::to_string_pretty`: two-space indent, no trailing newline, object keys in ascending byte order, numbers re-serialised (`1.50` becomes `1.5`, `1e2` becomes `100.0`), whitespace around the document dropped, escapes re-serialised, non-ASCII text written as UTF-8. A duplicate key keeps its last value. The broker's key order and whitespace are not kept. A body that does not parse as JSON, the empty body included, is kept byte for byte apart from the text scrub |
| Redaction | Identifier step, JSON bodies only: in `account.json` the value of the top-level `id`; in every file the values of `account_id` and `account_number` at any depth; each becomes the string `"REDACTED"` whatever its JSON type. Tree scrub, JSON bodies only: in every key and every string value each occurrence of a non-empty scrub string becomes `***`, scrub strings applied in list order; the value under `account_id` or `account_number` is not visited. Text scrub, every body: the whole output text passes through the same replacement once more, so a scrub string in a number or across separators is removed. An empty scrub string is ignored |
| Redaction guarantee | For scrub strings that contain no `*`, the output of `redact` contains no scrub string. Where the text scrub changes text outside a JSON string, the output is not valid JSON; this is accepted (D-65). The same holds for `MANIFEST.json`: its layout and its validity as JSON are kept only when no scrub string occurs in its layout text (quotation marks, braces, brackets, colons, commas, spaces, line feeds), in one of its keys, in `null` or in a number. With the scrub string `"` the file holds no quotation mark and does not parse, and `capture` still returns `Ok` (D-93) |
| Key collision | When two keys of one object are equal after the tree scrub, the value of the key that is later in byte order before scrubbing is kept |
| `records` | Status 200 only; counted on the body as received, before `redact`. An array: its length. An object in a file whose name starts with `bars_`: the sum of the lengths of the arrays under its `bars` object, a value there that is not an array adding 0, so `{"bars":{}}` gives 0; `null` when `bars` is missing or not an object. An object in any other file: 1. A scalar or a body that is not JSON: `null`. Any other status: `null` |
| `MANIFEST.json` | Written last. `serde_json::to_string_pretty` of `{"captured_on": "<today>", "entries": [...]}`, then the text scrub. Top-level keys exactly `captured_on` and `entries`. `entries` holds one object per request in request order, with exactly the keys `file`, `records`, `request`, `status`, serialised in that order. `request` is path and query; `status` is a number, 0 when no HTTP status was obtained; `records` is a number or `null`. No trailing newline. The entries `capture` returns are not scrubbed |
| Write | `<dir>` and its missing parents are created before the first request. Each of the twelve files is written to `<file>.tmp` in `<dir>` and renamed over `<file>`; a failed rename removes the temporary file. On the first directory or file that cannot be written `capture` stops with `DataError::Invalid` whose text names the path: files already written stay, no later request is sent, and later response files and `MANIFEST.json` are neither written nor replaced. A `<dir>` that is a file gives `DataError::Invalid` before any request |
| Standard output | After `capture` returns `Ok`: one line per entry, `<file> <status> <records or ->`. After an `Err`: no line; the error is logged to standard error and the exit code is 1 |
| Exit | 0 when the seven trading-host requests have status 200; otherwise 1. An entry whose file name starts with `bars_` does not change the exit code. `records` never changes it |

### 6.3 Behaviour of existing interfaces that callers can observe

The decision universe is `DecisionInputs.universe`: every configured universe symbol that has a stored asset snapshot and is tradable there (D-94).

| Interface | Observable today | Stays |
| --- | --- | --- |
| `trader` commands of old 5.8 and fixes 5.14 | Names, flags, standard output lines and their order, exit codes 0 to 4, JSON lines on standard error for `run` | Yes, except 6.4 |
| Client order ids | `pt-<strategy>-<yyyymmdd>-<symbol>-<leg>`, `dry-` prefix in dry-run mode, `pt-first-<yyyymmdd>-<symbol>[-rN]`, `pt-flatten-<yyyymmdd>-<symbol>[-rN]` | Yes |
| `status.json` | The sixteen top-level keys and nested keys of fixes 5.12; a `positions` entry has `symbol`, `qty` and `value`, where `value` is a decimal string or `null`; `write_status` panics when a position value exceeds `Decimal::MAX` | Yes; one value changes (6.4 row 4) and the panic becomes two `null` values (6.4 row 20) |
| Alerts | Codes and levels of fixes 5.10; one stored row per alert; webhook JSON keys `ts`, `level`, `code`, `message`, `run_id` | Yes; six codes gain delivery (6.4 row 3) |
| Halt reasons | Old 5.11 list | Yes |
| `Gate::authorize`, `authorize_kill_switch` | Error variants and the order of checks: stage, flat confirmation, first-order rules or allowlist, halt. First-order rules in order: `is_first_order`, halt, already sent, match with the approval | Yes; the kill-switch id check is added after the flat confirmation (6.4 row 9) and the id prefix joins the match with the approval (6.4 row 10) |
| `check_orders` | Order of checks `NoEquity`, `OrderNotional`, `WeightCap`, `Gross`; `approved` in input order; `rejected` holds the `NoEquity`, `OrderNotional` and `WeightCap` rejections in input order, then the `Gross` rejections in input order; an order that leaves a smaller position on the same side, or none, is reducing and exempt from `WeightCap` and `Gross`; reducing is tested against the position left by the earlier orders that passed the first three checks, an order later rejected `Gross` included (AF-33); an order of quantity 0 is not reducing | Yes, with two exceptions: the listing order of `rejected` becomes input order (6.4 row 21), and in a batch over the gross cap an order found reducing is approved only when it also reduces the position left by the approved orders before it (6.4 row 22). Every rejection and its reason stay |
| `Decision.rejected`, the `rejected` array of `decision_to_json`, `SimResult.rejected` | `GateOutcome.rejected` copied in order. A JSON entry is `{"order": .., "reason": ..}`. `SimResult.rejected` adds the trade date to each entry and appends batch after batch | Yes; the order inside a mixed batch follows 6.4 row 21 |
| `trader backtest crosscheck` on a run with rejected orders | One standard-output line `results are not comparable: the engine rejected <n> order(s), the first on <date> (<order>: <reason>)`, naming the first entry of `SimResult.rejected`; exit 1 | Yes; the entry named follows 6.4 row 21 |
| `replay_decision` | The stored `outputs_json` and the replayed JSON are compared as text; a difference gives one diff line per top-level key that differs, `<key>: stored .. but replayed ..` | Yes |
| Readiness check of `rebalance` | `DataNotReady` with one `data_not_ready` alert `no bar for <symbols> on <reference date>` when a symbol of the decision universe, a held symbol or the risk-free symbol has no raw bar on the reference date; symbols sorted and joined by `, `; no decision and no order | Yes; the adjusted-close check comes after it (6.4 row 2) |
| `cancel_open` | A cancel answered 404 or 422 is skipped and not counted, and the call goes on; any other error fails the call with `LiveError::Alpaca` (403, 429 and 500 are tested) | Yes; the 422 is recognised by `AlpacaError::is_not_cancelable` (D-101) |
| Warnings of `settle` and `rebalance` | The five message texts of R-655 and R-656; `LiveError::Store` when the alert cannot be stored, raised before the state change | Yes; pinned (D-102, D-104) |
| `reconcile` | With `P` `GET /v2/positions`, `A` `GET /v2/account`, `C` `GET /v2/clock` and `O` `GET /v2/orders`, the requests of a call with an empty paper ledger are P, A, C, O, P, A and those of a later call O, P, A; a halt ends the call at the request that found it: `account_not_flat` after the first P, `foreign_order` after O, `reconciliation_position` after the P that follows O, `reconciliation_cash` after the last A. `account_not_flat` writes no ledger entry; a first call that halts for another reason writes the opening balance before the halt. A first call that fails on its fourth, fifth or sixth request leaves the opening balance in the paper ledger | Yes; pinned (D-115). One exception: a call that fails on a request writes nothing (6.4 row 23) |
| `target_weights` | The order of old 5.10.3: clamp to `[-max_weight, +max_weight]`, scale to `max_gross`, round to 6 places with midpoints away from zero; so `\|w\| <= round6(max_weight)` | Yes (`decisions.md` Q13, D-106) |
| `backtest crosscheck`, `validate dsr`, `validate pbo`, `validate benchmark` with a `run.db_path` whose parent directory is missing | Exit 1; nothing on standard output; the last standard-error line is JSON whose `message` starts with `opening store <db_path>`; the directory is not created | Yes; pinned (D-109) |
| `PT_ALPACA_TRADING_URL`, `PT_ALPACA_DATA_URL` on a command with a minimum stage (`calendar sync`, `data ingest`, `universe verify`, `doctor`, `capture`, `run`) | Before step R69: after the stage check and the key load, before the config is read and before the store is opened, a host that is not loopback in either variable gives exit 1 with the last standard-error line `endpoint not allowed: <url>`; nothing is created and no request is sent | Yes. Step R69 moved the check behind the config load and the store of the command module (AF-35); step R76 restores it (D-117) |
| Store schema | Versions 1 to 5; column names; text encodings | Yes; version becomes 6 |
| Timing | Rate-limit waits 15, 30, 45, 60 s; server-error waits 1, 2, 4, 8 s; first-order waits 1, 2, 4, 8, 16 s; webhook timeout 5 s | Yes |
| Defaults | Every config default of old 5.3 and fixes 5.2 | Yes |
| `MockAlpaca` fault hooks `fail_next`, `reject_next`, `reject_but_keep_next_order`, `reply_next`, `reject_nth` | Signatures; which hook answers a request; what uses a hook up; the body `{"message":"injected failure"}` of `fail_next`, `reject_next` and `reject_nth`; every request is recorded | Yes; pinned in 6.5 |

### 6.4 Observable changes

Each row has a requirement sourced to the decision named.

| # | Change | Decision | Requirement |
| --- | --- | --- | --- |
| 1 | A sign-changing rebalance stores two rows, `-1` and `-2`, where it failed before | D-32 | R-557 |
| 2 | `rebalance` returns `DataNotReady` when a symbol of the decision universe or the risk-free symbol has no adjusted close on the signal date, with one alert `no adjusted close for <symbols> on <signal date>`, symbols sorted and joined by `, `. The raw-bar check of 6.3 still comes first | D-36, D-94, D-95, D-96 | R-560, R-651 |
| 3 | Six warning codes are logged to standard error, scrubbed and posted to the webhook | D-37 | R-561 |
| 4 | `status.json` `gross_exposure` is the sum of absolute position values over equity | D-39 | R-606 |
| 5 | A request to Alpaca fails with `AlpacaError::Transport` after 30 s without a complete response | D-35 | R-573 |
| 6 | `run`, `report` and `signoff report` exit 1 when `strategy.id` is not `tsmom-v1` | D-44 | R-590 |
| 7 | Config load refuses `data.max_requests_per_minute = 0`; the client limits itself to the configured value | D-45 | R-589, R-594 |
| 8 | `pbo_cscv`, and so `trader validate pbo`, refuses more than 1,000,000 combinations | D-50 | R-602 |
| 9 | `Gate::authorize` returns `KillSwitchOnly` for a `pt-flatten-` id; `submit_planned` abandons such an intent | D-33 | R-553, R-563 |
| 10 | First-order authorisation returns `FirstOrderMismatch` for an id without the `pt-first-` prefix; `FirstOrderAlreadySent` still comes first | D-34, D-87 | R-554 |
| 11 | A decision that cannot be replayed counts as one replay mismatch; the reports are written. A store failure inside the replay is not such a decision: `fidelity` returns it, as before step P23 | D-48, D-105 | R-605 |
| 12 | The shadow comparison leaves out off-ledger orders | D-40 | R-603 |
| 13 | Backtest metrics annualise with `stats.periods_per_year` | D-43 | R-608 |
| 14 | `order_events` rejects `UPDATE` and `DELETE`; schema version 6 | D-49 | R-598 |
| 15 | `Book::apply_fill` is replaced by `Book::apply`; `LiveError::FirstOrderExhausted` is removed | D-42, D-59 | R-600, R-601, R-571 |
| 16 | `check_orders` rejects where it wrapped or panicked | D-41 | R-599 |
| 17 | The deploy examples set a working directory, `PT_CONFIG` and `PT_SECRETS_FILE` | D-60 | R-593 |
| 18 | New command `trader capture`, with the behaviour of 6.2 | D-51, D-62 to D-77, D-92, D-93 | R-582 to R-588, R-626 to R-637, R-648, R-649 |
| 19 | Six wall-clock tests run at T3, not in CHECK | D-56 | R-622 |
| 20 | `status.json`: a position whose value exceeds `Decimal::MAX` has `value: null` and `gross_exposure` is `null`; `write_status` panicked before | D-78 | R-606 |
| 21 | `check_orders` lists `rejected` in input order; before, the `Gross` rejections came after every other rejection. Only a batch with a per-order rejection after an order rejected `Gross` (a mixed batch) changes. For such a batch the `rejected` array of the stored decision and `SimResult.rejected` change with it, `trader backtest crosscheck` can name another first rejected order, and a decision stored before step J09 replays with one diff line on `rejected`, which `fidelity` counts as one replay mismatch | D-110 | R-659 |
| 22 | In a batch over the gross cap that can be valued, `check_orders` approves an order only when the first walk found it reducing and it is reducing against the position left by the approved orders before it; every other order that passed the first three checks is rejected `Gross`. Before, the first condition alone approved it. An approval can become a `Gross` rejection; no rejection changes. No batch of `plan_orders` changes, so no stored decision, simulation result or replay changes | D-113 | R-660 |
| 23 | A first `reconcile` that fails on a broker request writes no opening balance: every broker request of a call comes before its first store write. Before, a failure of the fourth, fifth or sixth request (`/v2/orders`, the second `/v2/positions`, the second `/v2/account`) left the opening balance in the paper ledger of a failed run. The requests, their order and every call that returns `Ok` are unchanged; the next call writes the opening balance from its own reads | D-114 | R-662, R-569 |
| 24 | The schedule line of `deploy/cron.example` creates `var` under the working directory before it appends to `var/run.log`, a path relative to that directory; the header says that `trader` reads the keys from the file `PT_SECRETS_FILE` names and the webhook from the owner file | D-118 | R-665, R-666 |

The third 2026-12-01 revision adds no row: steps E41, O100 and O104 change no observable behaviour, and step P24 narrows row 11.

The fourth 2026-12-01 revision adds no row: it changes no source file.

The 2026-12-02 revision adds rows 21 and 22. Chain `risk-rejected-order` builds both, row 21 in step J09 and row 22 in step J10. No test outside `crates/risk/tests` is added for them: `finish` and `trade` copy the lists as returned.

Re-plan 1 of chain `live-faults` adds row 23. Step O106 builds it; step O105 pins the `reconcile` row of 6.3 before it.

The re-plan that adds chain `deps-yanked` adds no row: step W13 changes no source file and no crate compiled for the host.

The second 2026-12-02 revision adds row 24. Step R76 adds no row: it restores the override row of 6.3 as it was before step R69 (D-117, R-664). Steps J11, J12 and V27 change no observable behaviour.

Row 10 and the `Gate::authorize` half of row 9 are built by chain `gate-doors`. The `submit_planned` half of row 9 is built by chain `live-killswitch-intents`, which comes after it (D-89).

### 6.5 Fault hooks of `pt-mock-alpaca`

As built at `81253b7` and pinned (D-79 to D-82). No source change.

| Item | Value |
| --- | --- |
| Order | One request is answered by the first that applies of: `fail_next`, `reject_nth`, `reject_next`, `reply_next`, the key-header check (401), the route. `reject_but_keep_next_order` is part of the route `POST /v2/orders` |
| Used up | A hook is used up only by a request it answers. Exception: the `reject_nth` countdown decrements on every recorded request, and on its `k`th request the hook is spent whether or not `fail_next` answers that request |
| `fail_next` and `reject_nth` on one request | The `fail_next` status is sent; `reject_nth` is spent and rejects no later request |
| Key headers | `fail_next`, `reject_nth`, `reject_next` and `reply_next` answer a request that lacks a key header. Without a hook that request gets 401 |
| Count of `reject_nth` | Every recorded request from the call on, on any route and with any method: with or without key headers, answered by a hook or by the route |
| Match of `reject_next` | `method` equal; the request path without its query equal to `path` |
| Match of `reply_next` | `method` equal; the request path without its query starts with `path`. A `path` that holds `?` matches no request. An empty `path` matches every path |
| Body | `fail_next`, `reject_nth` and `reject_next` send `{"message":"injected failure"}`; `reply_next` sends its `body` byte for byte |
| Order of the calls | The order in which a test sets hooks of different kinds does not change which hook answers |

## 7. Decisions

| ID | Decision | Alternative rejected | Reason |
| --- | --- | --- | --- |
| D-32 | `PlannedOrder` carries `leg`; the row id suffix and `leg` column come from it; `stored_orders` reads `leg` and fails on a missing one | Netting a flip into one crossing order | Old D-04 forbids a crossing order |
| D-33 | The daily cycle abandons a `pt-flatten-` intent with an `order_abandoned` warning, and `Gate::authorize` refuses that prefix with `KillSwitchOnly` | Letting the cycle resend it after a position check | A kill-switch order is valid only for the positions read when the owner asked |
| D-34 | `authorize_first_order` also requires the `pt-first-` id prefix | Leaving the id unchecked | The approval authorises one planned order, not any row with equal fields |
| D-35 | One total timeout of 30 s per request through `timeout_global`; `with_timeout` exists for the test | Separate connect and read limits | One number; the webhook already uses one total limit of 5 s |
| D-36 | The readiness check also requires an adjusted close on the signal date for every universe symbol and the risk-free symbol | Leaving it to the strategy's ineligibility | Ineligibility closes a held position without a warning |
| D-37 | `settle` and `rebalance` raise their six warnings through `Alerter::try_alert`, still before the state change, and stop on a store error | Keeping `record_alert`; using `alert` | The owner must see a skipped rebalance; `alert` hides a failed store write |
| D-38 | `Store::insert_order_off_ledger` writes the row and the flag together; `mark_off_ledger` stays for its existing tests | A `bool` parameter on `insert_order` | ST-13 |
| D-39 | `gross_exposure` keeps its key and becomes gross | Renaming the key | The key list is a contract (G-50) |
| D-40 | `shadow_day` skips orders for which `is_off_ledger` is true | Dating the opening balance later | Fixes F-03 already states the intent |
| D-41 | `check_orders` rejects on overflow: `OrderNotional` for the order's own notional, `WeightCap` for the resulting position, `Gross` for the batch | Returning `Result` | The signature and the fail-closed rule (G-26) stay |
| D-42 | `Book::apply` is added, used by `simulate`, then by `shadow_day`, then `apply_fill` is deleted, in three chains | One step across two crates | Chains follow components |
| D-43 | `Metrics` reads `stats.periods_per_year` | Deleting the key | `decisions.md` Q2: no config key changes |
| D-44 | `run`, `report` and `signoff report` refuse a `strategy.id` other than the running strategy's id; the kill-switch commands do not check it | Validating in `pt-config` | `pt-config` must not name strategy ids; the kill switch must not depend on config text |
| D-45 | `wiring::build_client` takes the limit from the config; config validation requires at least 1 | A constant | Carried finding of `decisions.md` |
| D-46 | `Store::save_backtest_and_register` replaces the two calls in `run_and_record_with` | Registering the trial first | One transaction leaves no partial state |
| D-47 | `write_signoff` writes a temporary file and renames it | `fs::write` | Same rule as `write_status` (R-359) |
| D-48 | `fidelity` counts a replay error as a mismatch; narrowed by D-105 to the errors that are not a store failure | Returning the error | A mismatch fails the sign-off; an error hides every report |
| D-49 | Migration `0006_order_events.sql` adds no-update and no-delete triggers on `order_events` | Triggers on `decisions`, `alerts`, `runs`, `halts` too | `runs` and `halts` are updated by design; the order audit trail is the gap |
| D-50 | `pbo_cscv` returns `OutOfDomain` above 1,000,000 combinations and allocates nothing first | A config bound | The limit belongs with the allocation; 22 partitions (705,432) still run |
| D-51 | `trader capture` is its own command and module | Extending `doctor` | `doctor` prints verdicts; the capture stores bodies |
| D-52 | Captured files live in `crates/alpaca/tests/fixtures/captured/`; the owner's commit carries the subject of step E36; an endpoint whose captured array is empty keeps its hand-written fixture | Blocking until every array is non-empty | A fresh paper account has no orders; account, clock, calendar, asset and bars are always present |
| D-53 | The mock conforms when every key of its response object exists in the captured object with the same JSON type | Byte equality | Values differ by account and day |
| D-54 | All property tests live in `crates/validate/tests` | A dev-dependency in each pure crate | One chain owns `Cargo.lock`; `pt-validate` already depends on most pure crates |
| D-55 | The strict lints of ST-10 and ST-12 are passed on the Clippy command line for `--lib --bins`; step Z02 adds a crate-root `#![allow]` to the six crates with findings; each fix chain removes its own | `[workspace.lints.clippy]` | Workspace lints also apply to test helpers; the gate must exist before the fixes |
| D-56 | The six tests of AF-30 get `#[ignore]` and run in the scheduled T3 job | Leaving them in CHECK | `decisions.md` "Guardrail tooling": timing tests at T3 |
| D-57 | The three flaky tests of the fixes gap list are not changed | Adding retries | No cause found in code (`decisions.md`) |
| D-58 | A cleared equity halt that is set again while the breach persists is pinned | Remembering the clear | Fails closed; unspecified behaviour is pinned (`decisions.md` "Finding rule") |
| D-59 | Deleted as redundant: `LiveError::FirstOrderExhausted`, `#![allow(dead_code)]` in `cli.rs`, the private `percent_encode` in `data.rs`, the inline `403 \| 422` matches, the second config load in five `cmd_data` functions, the copy of `open_store` in `cmd_backtest::run`, `Book::apply_fill` | Deleting items used only by tests | `decisions.md` Q2: unreferenced only |
| D-60 | The cron example changes directory and sets `PT_CONFIG` and `PT_SECRETS_FILE`; the launchd example sets `WorkingDirectory` and `EnvironmentVariables` | Leaving the examples | Installed as written they cannot find the config |
| D-61 | Property tests use one shared runner with a fixed seed, 256 cases and no failure file | Random seeds | ST-27; CHECK must be deterministic |
| D-62 | A captured JSON body is normalised: parsed, redacted and written with `serde_json::to_string_pretty`, `preserve_order` off | Keeping the broker's bytes and key order | `decisions.md` Q9 |
| D-63 | A 429, a 5xx and a request with no reply give an empty file; `pt-alpaca` is not changed | Carrying the body in `AlpacaError::RateLimited` and `AlpacaError::Server` | `decisions.md` Q7 |
| D-64 | `redact` keeps the signature `(file: &str, body: &str, scrub: &[String])` under an ST-13 exception | Splitting it into `redact` and `redact_account` | `decisions.md` Q8 |
| D-65 | The serialised output of `redact` and the `MANIFEST.json` text pass through the scrub once more; output that is then not valid JSON is accepted | Pinning that numbers and text across separators are not scrubbed | S1-X15: a key must reach no file, wherever it stands in the body |
| D-66 | After the tree scrub the value of the key later in byte order wins a key collision; a duplicate input key keeps its last value | Returning an error; numbering the keys | `decisions.md` "Finding rule": unspecified behaviour is pinned as built |
| D-67 | A body that is not JSON is kept byte for byte apart from the text scrub | Wrapping it in a JSON string | The owner reads what the broker sent |
| D-68 | `records` follows the rule of 6.2 on the one reply; `next_page_token` is not followed | Following pages; counting after `redact` | R-584 fixes eleven requests; the exit code depends on status only |
| D-69 | Any 2xx is recorded as status 200; every error other than `Rejected`, `RateLimited` and `Server` is recorded as status 0 | Recording the exact 2xx; one code per error kind | `get_trading` and `get_data` return only the body of a 2xx; the exit rule has one success value |
| D-70 | The `MANIFEST.json` layout of 6.2 is pinned as built | Compact JSON; a trailing newline | Steps E38 to F20 read the file (R-575 to R-581) |
| D-71 | `<today>` is the UTC date of the system clock, read once in `cmd_capture::capture` | The broker clock; the New York date | The capture must not depend on a reply it is about to store; one read keeps `captured_on` and both windows on one date |
| D-72 | The first universe symbol is sent verbatim | Making `pt_alpaca::orders_read::percent_encode` public | `Symbol::new` admits only `A-Z`, `0-9` and `.`, which percent-encoding leaves unchanged |
| D-73 | `capture` adds no retry of its own | A retry loop around each request | `HttpClient` already retries a 429 and a 5xx (6.3) |
| D-74 | A write fault is tested with a directory that has the name of the target file; the temporary file is `<file>.tmp` and a failed rename removes it | A fault hook inside `capture` | No test-only code in the library; same pattern as `replace_file` in `crates/ops/src/report.rs` |
| D-75 | Capture tests of `pt-data` use scratch directories under `std::env::temp_dir()` from `capture_common` | The dev-dependency `tempfile` in `pt-data` | Section 3 limits the steps that change `Cargo.lock`; as built |
| D-76 | The end-to-end scrub check feeds the fake keys through `reply_next` in a string value, a key and a body that is not JSON, with one reply pending per capture; the cash-seeding test of G31 stays | A mock hook that seeds any account field | `reply_next` answers with any body (R-578) |
| D-77 | A capture test injects a 5xx with `reject_next(method, path, 5, status)`; the failure case of the binary test uses one 404 | `reply_next` repeated five times with status 500 | R-578 defines one pending reply, not a queue; the binary's client sleeps 15 s over the four retries of a 5xx |
| D-78 | `status_json` values a position with a checked multiplication of the close and the quantity; on overflow the entry has `value: null` and `gross_exposure` is `null`; `Price::notional` is not changed | A checked `Price::notional` at all five call sites | `decisions.md` Q11 |
| D-79 | The mock answers one request by the first that applies of `fail_next`, `reject_nth`, `reject_next`, `reply_next`, the key-header check and the route; pinned as built | `reply_next` first | `decisions.md` "Finding rule": unspecified behaviour is pinned as built |
| D-80 | A hook that does not answer is not used up; the `reject_nth` countdown decrements on every recorded request and is spent on its `k`th request even when `fail_next` answers it | A countdown that skips a request another hook answers | The sweep of R-567 numbers the requests of a clean run from 1 to `n`; `k` must stay a request index |
| D-81 | The four fault hooks answer before the key-header check | 401 before any hook | As built: `fail_next` and `reject_next` already answer before the check; a fault stands for a broker that fails whatever was sent |
| D-82 | `reply_next` compares `path` with the request path without its query, by prefix | Matching the query too | R-569 and R-633 script replies for requests whose queries vary |
| D-83 | `save_backtest_and_register` stores the run and the trial each as given and compares neither family nor hash | `StoreError::Invalid` when they differ | `run_and_record_with`, its one production caller after step V18, passes one family and one hash to both; pinned as built |
| D-84 | A NaN trial Sharpe fails through the `NOT NULL` constraint on `trials.sharpe` with `StoreError::Sql`; the variant is pinned, the text is not | A finite check in Rust that returns `StoreError::Invalid` | As built; the text belongs to SQLite |
| D-85 | A held symbol without a raw bar keeps its `positions` entry with `value: null`; a sum of absolute values above `Decimal::MAX` gives `gross_exposure: null`; both pinned as built | Dropping the entry; an error from `write_status` | The owner must see the position; the key list is a contract (G-50) |
| D-86 | `Store` gains no `order_events` accessor; the check of R-596 reads the table through a second `rusqlite::Connection` on a file-backed store | `Store::order_events` | ST-15: no caller outside tests; the pattern exists in `crates/store/tests` |
| D-87 | In the first-order stage the already-sent check stays before the match with the approval, which holds the id prefix rule | The id prefix first | The order of checks of 6.3 stays; as built and tested |
| D-88 | The edge rows of R-572 are reached through `daily_bars` (page token) and `order_by_client_id` (empty id); `percent_encode` stays `pub(crate)` | Making `percent_encode` public for a direct test | Section 3: the visibility does not change |
| D-89 | Chain `live-killswitch-intents` comes after chain `gate-doors`; until it lands `submit_planned` fails closed at a `pt-flatten-` `Intent` row | Moving step O86 into `gate-doors` | Chains follow components; `gate-doors` is reviewed; accepted in `decisions.md` |
| D-90 | A fill of quantity 0 moves cash by the cost, creates no position entry and leaves a held quantity unchanged; pinned as built | `EngineError::Invalid` for quantity 0 | `decisions.md` "Finding rule": unspecified behaviour is pinned as built; the R-600 edge row already fixed the cash |
| D-91 | Of the errors of `Book::apply` only the variant `EngineError::Invalid` is pinned, not the text | Pinning the three texts | `decisions.md`, second revision; `simulate` passes the error on unread |
| D-92 | `capture` refuses an empty universe and a `today` with no date 30 days before it with `DataError::Invalid`, before `out_dir` is created and before any request; pinned as built, variant only | A panic; a window clamped to `NaiveDate::MIN` | Fails closed; the 14-day and 1-day floors cannot be reached after the 30-day one |
| D-93 | The layout and JSON validity of `MANIFEST.json` (R-631, R-635) are guaranteed only when no scrub string occurs in its layout text, keys, `null` or numbers; otherwise the scrub is applied, `capture` returns `Ok` and the file may not parse; pinned with the scrub string `"` | An error from `capture`; leaving such a scrub string out of the manifest scrub | D-65: a scrub string reaches no file; the scrub wins over valid JSON |
| D-94 | "Every universe symbol" of D-36 is every symbol of the decision universe: configured, with a stored asset snapshot, tradable. A held symbol outside it is not checked for an adjusted close; it fails `rebalance` through `PortfolioError::MissingPrice`; pinned as built | Adding held symbols to the adjusted-close check | Pin G-03 / old 457 is not reopened; the strategy reads no adjusted close of a symbol outside the universe; the position is not closed silently |
| D-95 | The raw-bar check of the reference date stays before the adjusted-close check; when both fail only the raw-bar alert is raised; pinned as built | One alert that names both | The message of old 304 stays; one alert per call |
| D-96 | Several symbols without an adjusted close are named in one alert, sorted and joined by `, ` | One alert per symbol | As built and tested by step O83; same form as the raw-bar message |
| D-97 | The check of R-552 has two clauses: (a) per crate, proven by the step that removes that crate's exemption; (b) the workspace scan, proven by step W11. The scan reads every `.rs` file under `crates/<crate>/src` recursively and matches `#![allow(clippy::` with whitespace removed; an item-level `#[allow(` is outside it (ST-32) | The archtest path in the Files of six fix steps; W11 alone proving R-552 | Chains follow components: `pt-archtest` belongs to W; a fix step proves its own crate with CHECK_T0 |
| D-98 | Both `data_not_ready` call sites of `rebalance` go through `try_alert`; R-561 holds a scan for `.record_alert(` in `rebalance.rs` and `settle.rs` | Listing the call sites by number | The count of AF-04 went stale when step O83 added a call |
| D-99 | `check_orders` does not treat an order of quantity 0 as reducing; pinned as built by step J08 | A new `Rejection` variant; treating it as reducing | `OrderIntent::new` refuses quantity 0; not exempting it fails closed; `Rejection` is a contract (6.3) |
| D-100 | `OrderIntent` keeps its public fields; ST-31 keeps `OrderIntent::new` the only constructor in library and binary code | Private fields with accessors | Standards precedence row 10: existing boundary types are not changed; no literal construction exists under `crates/*/src` at `bd95f59` |
| D-101 | `AlpacaError::is_not_cancelable` names the 422 answer to a cancel; `cancel_matching` skips a cancel answered 404 or one for which it is true, and compares no status by order | `status >= 404 && (status == 404 \|\| is_order_reject())` as built by step O87; a carve-out for `422` in the scan of R-570; one predicate that also covers 404 | The scan of R-570 keeps `403` and `422` out of `pt-live`; a comparison by order hides which status is meant; 404 is "not found", a literal the scan allows |
| D-102 | A warning of `settle` or `rebalance` that cannot be stored fails the call with `LiveError::Store` carrying the store's error; `OpsError::Io` maps to `LiveError::Invalid("alert <code>: <text>")`; pinned as built, the variant only | A `LiveError::Ops` variant; `impl From<OpsError> for LiveError` | `LiveError` is a public enum that callers match (6.3); the `Io` text needs the alert code, which a `From` cannot see; `decisions.md` "Finding rule": unspecified behaviour is pinned as built |
| D-103 | One `pub(crate) fn warn` in `crates/live/src/context.rs` holds the call of `try_alert` and the mapping of D-102; `rebalance.rs` and `settle.rs` call it with the instant they passed before | The two private copies as built by steps O84 and O85 | `decisions.md` Q2: duplicate helpers are removed; ST-15: two callers; steps O84 and O85 each owned one file |
| D-104 | The message texts of `late_rebalance_skipped`, `asset_missing`, `not_tradable`, `incomplete_fill` and `order_abandoned` for a leg 2 are pinned as built | Asserting only that the posted and the stored message are equal | The owner reads the text at the webhook; `decisions.md` "Finding rule": unspecified behaviour is pinned as built |
| D-105 | `fidelity` returns `ShadowError::Store(_)` and `ShadowError::Data(DataError::Store(_))` raised by `replay_decision`; every other replay error stays one mismatch (narrows D-48) | Counting every replay error as a mismatch, as step P23 built it | `decisions.md` Q12 and "Finding rule": a swallowed error is a defect; `fidelity` already returns the error of its own store reads; no command reports the cause of a mismatch |
| D-106 | `target_weights` keeps the order of old 5.10.3 (clamp, gross scale, `round6`); the cap clause of R-613 is `\|w\| <= round6(max_weight)`, compared exactly as decimals | Any change to the order; a float tolerance on the cap | `decisions.md` Q13; section 3: every formula of old 5.10 is unchanged; `round6` is monotone, so a weight clamped to `max_weight` rounds to at most `round6(max_weight)` |
| D-107 | The sizing property of R-613 draws signals and volatilities that are finite or NaN, `+inf`, `-inf`; a finite, symmetric covariance with a positive diagonal, not forced positive semi-definite; `target_vol`, `max_weight` and `max_gross` in (0, 1]; no ineligible symbol. "A non-finite input" is a non-finite signal or volatility | Non-finite covariance entries in the property; a covariance built positive semi-definite | `target_weights` returns every weight 0 when `u' C u` is not finite and positive, so every clause holds for any such matrix; a positive `target_vol` is what makes `w >= 0` hold outside `shortable` |
| D-108 | The generators and the runner checks of R-611, R-612 and R-618 are those steps V19 and V20 built: decimals from a mantissa below the smaller of 10^(18 + places) and 2^96 - 1; session lists from a first date 0 to 2999 days after 2010-01-01 and gaps of 1 to 45 days; the errors `CoreError::NonPositivePrice` and `CoreError::NotFinite`; the runner checked through `config()` and through two runners in one process | Decimals up to 10^18 at 12 places; a test that compares two test processes | A `Decimal` holds a 96-bit mantissa; gaps up to 45 days leave months without a session; the seed is a constant of `common/prop.rs` (ST-27) |
| D-109 | `backtest crosscheck`, `validate dsr`, `validate pbo` and `validate benchmark` keep `Store::open` and create no directory; R-592 covers the config load and the commands that create the store's directory; the four commands and the count of `Store::open(` per file of `crates/cli/src` are pinned as built | Opening their store through `wiring::open_store` | `decisions.md` Q2: no command changes; today they exit 1 on a missing directory, and `open_store` would create it with an empty database; D-59 removed the copy in `backtest run` only |
| D-110 | `check_orders` lists `rejected` in input order, each order with its reason; `approved`, the set of rejected orders and each reason are as built | The listing as built (per-order rejections, then `Gross`), with R-614 reworded to it; sorting the list in `pt-engine` | `decisions.md` Q14; R-614 asks that each list keeps its input order; the list is built in one place, and both callers copy it |
| D-111 | The property of R-614 draws the inputs of the draft test of step V22: four symbols with one reference price each; 0 to 12 orders with quantities 1 to `u64::MAX`; positions over the whole `i64` range; prices 0.01 to 10^12; equity -10^9 to 10^12; `max_order_notional` in (0, 10^15]; `max_weight` and `max_gross` in (0, 1] in steps of 0.0001. The price of an order is the `prices` entry of its symbol, else its reference price | No upper bound for `max_order_notional`; a quantity of 0 in the property | `pt-config` bounds `max_order_notional` only from below, and 10^15 is 1000 times the largest equity drawn; `max_weight` and `max_gross` have the range `pt-config` accepts; D-99 pins the quantity 0 |
| D-112 | Clause (f) of R-614 applies the approved orders of a symbol to its input position and bounds the final position when one of them is not reducing, for every symbol; clause (g) asks that every approved order is reducing in that sense when an order of the batch is rejected `Gross` | Leaving out a symbol with an order rejected `Gross`, as before `decisions.md` Q15 was answered; a clause over the running position of `check_orders`, which needs each input order matched to its outcome | Clause (f) over every symbol fails for `check_orders` as built (AF-33; 1162 of 675122 checked symbols in 3,000,000 generated batches) and holds after step J10 (D-113); equal orders can have different outcomes, so a match by value is not unique |
| D-113 | In a batch over the gross cap that can be valued, a second walk over the orders that passed the first three checks, in input order, keeps the position left by the approved orders; an order is approved when the first walk found it reducing and it is reducing against that position too, and is rejected `Gross` otherwise. The first walk, the projected gross exposure and the rule for a batch that cannot be valued stay as built | Pinning AF-33 as built; approving every order that reduces the position left by the approved orders, also one the first walk did not find reducing; a gross exposure recomputed over the approved orders | `decisions.md` Q15; the fix only takes approvals away, so it fails closed and no rejection changes; old 5.10.4 projects the gross exposure over all orders; no batch of `plan_orders` changes |
| D-114 | `reconcile` makes every broker request of a call before the first store write of that call: the opening-balance entry of a first run is built from the reads and appended after the last request of the path, before a halt of `foreign_order`, `reconciliation_position` or `reconciliation_cash` | Narrowing R-569 to leave out the opening balance; moving only the order read before the write; one read of the positions and of the account per first run; a store transaction around the call | R-569 and `decisions.md` "Finding rule": a non-atomic write is fixed, and the check is not weakened; the second `/v2/positions` and `/v2/account` requests also follow the write; one read changes the requests of a run and the `n` of R-567; a transaction needs a new `Store` interface in a second component |
| D-115 | The requests of each path of `reconcile`, their order and the rows each path writes are pinned as built at `b8c3273`: a first run that halts `foreign_order`, `reconciliation_position` or `reconciliation_cash` writes the opening balance, and `account_not_flat` writes none | No opening balance on a first run that halts; no pin | Step O106 rewrites the body of `reconcile` and no test asserts the requests of a path; a halted first run is outside AF-34, and old 296 names the one path without an entry |
| D-116 | Step W13 moves `pin-project-lite` in `Cargo.lock` from the yanked 0.2.18 to 0.2.19 with `cargo update -p pin-project-lite --precise 0.2.19`; no other entry changes. Chain `deps-yanked` is After `skeleton`, and `properties-money` is After it | `yanked = "warn"`, an ignore entry or a `targets` list in `deny.toml`; a full `cargo update`; the step inside `properties-money` or after `properties-system` | `decisions.md` Q16; `CLAUDE.md`: the code is fixed, not the check; with `CI_GATE=1` no chain lands while the `audit` job fails; two chains that change `Cargo.lock` are ordered by After |
| D-117 | For a command with a minimum stage, `dispatch` checks the endpoint overrides after the key load and before the command module runs, through one `wiring::endpoints()` that `build_client` also calls; the order is stage, keys, overrides, command module, as before step R69 | Pinning the order as built by step R69; moving `build_client` above `open_store` in each command function; a throwaway client in `dispatch`, as before step R69 | 6.3: a behaviour that 6.4 does not list does not change; `decisions.md` Q2: no command changes; a refused override creates no store; the test of step R69 keeps `build_client` and `load_config` out of `main.rs`; ST-15: two callers |
| D-118 | The schedule line of `deploy/cron.example` is `cd /home/you/paper-trader && mkdir -p var && /usr/local/bin/trader run --if-due >> var/run.log 2>&1`; its header says that `trader` reads the keys from the file `PT_SECRETS_FILE` names and the webhook from the owner file | A comment that tells the owner to create `var/` first; a log path outside `var/`; a wrapper script | The example must run as written (AF-29); `mkdir -p` leaves an existing directory as it is; `standards.md` 1: shell scripts are not in scope |
| D-119 | `step` in `check_orders` compares the two sizes with `<`; its comment and the doc comment of `check_orders` state what the code does: a quantity of 0 leaves the size equal and is not reducing, and the first walk uses the position left by the earlier orders that passed the first three checks. No behaviour changes | Keeping `cmp` with a corrected comment; a new test for the quantity 0 | `<=` is not an equivalent mutant: `zero_quantity_order_on_an_overweight_long_is_not_reducing` of `crates/risk/tests/overflow.rs` fails under it (read, not run); D-99 and step J08 pin the quantity 0; default style: plain over clever |
| D-120 | The doc comment of `decimals` in `crates/validate/tests/prop_core.rs` names 11 and 12 places as the scales at which the 96-bit cap binds; the generator stays as step V19 built it | Editing the generator; leaving the comment | R-611 and D-108 state both bounds; a comment that contradicts them misleads the next reader |
| D-121 | The generators, the equality test and the non-vacuity checks of R-615, R-616 and R-617, and the final position of R-614 clause (f) that no `Decimal` holds, are those steps V22 to V25 built | New steps that tighten the tests: a count of skipped cases; named `Err` variants of `pbo_cscv` in the property | `decisions.md` "Finding rule": unspecified behaviour is pinned by a requirement and a test, and each test exists and is reviewed; `crates/stats/tests/pbo_validation.rs` and `pbo_combinations.rs` test the `Err` cases of `pbo_cscv` with literal inputs; a skipped case asserts nothing, and each run compares at least one |

## 8. Testing

| Component | Level | Notes |
| --- | --- | --- |
| W, Z | Policy tests in `crates/archtest/tests` over the source tree | Each scan has a self-test with one passing and one failing sample |
| C, J, K, M, N | Integration tests on pure functions with literal inputs | `crates/<name>/tests/`; the listing order of R-659 in `crates/risk/tests/rejected_order.rs` and the batches of R-660 in `crates/risk/tests/gross_reducing.rs`, with `approved` and `rejected` each compared as a whole `Vec`. Steps J11, J12 and V27 have no test file: their Proof holds text checks of the one file they change and the existing tests, which pass unedited |
| A, B, H, I, J, K, L, M, N | Property tests in `crates/validate/tests/prop_*.rs` through `common/prop.rs` | 256 cases, fixed seed; the generators of R-611 to R-613 are fixed by D-107 and D-108, that of R-614 by D-111; those of R-615 to R-617 by D-121 |
| D | Integration tests on an in-memory store; the migration test builds a version-5 database from the first five files; a column with no accessor is read through a second `rusqlite::Connection` on a file-backed store (D-86) | `crates/store/tests/` |
| E | Integration tests against a loopback listener; captured-fixture tests after step E36 | `crates/alpaca/tests/` |
| F | Integration tests of the mock over loopback; the hook pins send requests with and without the key headers | `crates/mock-alpaca/tests/` |
| G | Integration tests with the mock and a scratch directory under `std::env::temp_dir()` (`capture_common::Scratch`); `redact` is tested as a pure function with literal bodies | `crates/data/tests/` |
| O | Integration tests with the live fixture (`crates/live/tests/common/mod.rs`): in-memory store, mock, fixed clock; fault sweeps with `reject_nth` and `reply_next` | `crates/live/tests/` |
| P, Q, V | Integration tests with an in-memory or temporary store; the alerter against a loopback listener | `crates/<name>/tests/` |
| R | End-to-end tests of the built `trader` binary with a scrubbed environment, a temporary store and the mock; the pin of R-658 uses a config whose `run.db_path` lies under a missing directory; the test of R-664 sets one override to `http://127.0.0.1.invalid:9`, a host that is refused and that no resolver answers, so a failing test reaches no host; the test of R-665 runs the schedule command with `/bin/sh -c` in a scratch directory, with `echo` in place of `trader` (Unix only) | `crates/cli/tests/` |

Full check:

| Tier | Runs |
| --- | --- |
| T0 | `cargo fmt --all --check`; Clippy on the changed crates; `cargo test -p <crate>` for each changed crate |
| T1 (CHECK) | `README.md` exists; no tracked PDF; `cargo fmt --all --check`; `cargo clippy --workspace --all-targets --locked -- -D warnings`; the strict Clippy pass on `--lib --bins`; `cargo test --workspace --locked`; `cargo build --workspace --locked` |
| T2 | T1; CHECK at every step commit; `cargo deny check`; `gitleaks detect`; `cargo llvm-cov` with the floor of R-619; `cargo mutants --in-diff` with the rule of R-620 |
| T3 | `cargo test --workspace --locked -- --ignored`; `cargo mutants --workspace` |

## 9. Gap closure (revision 2026-11-30)

Source: `.devteam/state/gaps/codebase-audit.md` (20 lines of chain `skeleton`), its re-plan and its review. "Kind" is fix (code changes), pin (behaviour as built gets a requirement and a test), spec (wording only) or none.

| # | Logged by | Gap | Kind | Closed by |
| --- | --- | --- | --- | --- |
| 1 | G26 | The "no file written by `capture`" sentence of R-583 needs `capture` | spec | Sentence moved to R-582; R-583 covers the pure function |
| 2 | G26 | Compact or pretty JSON is unspecified | pin | D-62; 6.2 "File format"; R-626 |
| 3 | G26 | A body that is not JSON and holds no scrub string | pin | D-67; R-627 |
| 4 | G26 | Pretty output with keys in byte order; the broker's key order is lost | pin | D-62 (`decisions.md` Q9); R-626 |
| 5 | G26 | Numbers and text across JSON separators are not scrubbed | fix | D-65; 6.2 "Redaction"; R-628, R-631; steps G36, G37 |
| 6 | G26 | Two keys that collide after scrubbing | pin | D-66; R-629 |
| 7 | G27 | The mock cannot put a scrub string into a body | fix | D-76; R-630; step G38 after chain `mock-faults` |
| 8 | G27 | The "file that cannot be written" edge of R-587 has no fault | spec | D-74; R-587; step G34 |
| 9 | G27 | Tests use `std::env::temp_dir()`; `tempfile` is not a dev-dependency of `pt-data` | pin | D-75; section 3 |
| 10 | G27 | The eleven-files check of R-587 depends on R-585 | spec | 6.2 "Files"; R-587 names R-585; step G34 comes after G33 |
| 11 | G27 | G27 built all eleven requests and overlapped G28 and G29 | none | Re-plan 1 of chain `skeleton` (G27 retired; G31, G32) |
| 12 | G27 | `HttpClient` drops the body of a 429 and of a 5xx | spec | D-63 (`decisions.md` Q7); 6.2 "File content"; R-585, R-632 |
| 13 | G27 | The universe symbol is not percent-encoded | spec | D-72; R-584 edge row |
| 14 | G27 | Bar count as the sum of the array lengths under `bars` | pin | D-68; 6.2 "`records`"; R-633 |
| 15 | G31 | The scrub check can seed a scrub string only through the cash value | fix | D-76; R-630 |
| 16 | G31 | An error that is not an HTTP status is recorded as status 0 | pin | D-69; R-634 |
| 17 | G31 | Any 2xx is recorded as 200 | pin | D-69; R-634 |
| 18 | G32 | The `MANIFEST.json` layout is unspecified | pin | D-70; R-635 |
| 19 | R67 | The source of `<today>` is unspecified | pin | D-71; R-636 |
| 20 | R67 | `dispatch` and `cmd_capture` each build the client | none | Section 4, "Behaviours examined and left as they are" |
| 21 | Re-plan 1 | No step for the bytes of a 429 or 5xx file | spec | D-63; R-632 |
| 22 | Review | `redact` has two adjacent `&str` parameters (ST-13) | spec | D-64 (`decisions.md` Q8); standards 5.2 |
| 23 | Revision | "`reply_next` repeated five times" in R-585 and R-588 assumes a queue that R-578 does not state | spec | D-77; R-585, R-588, R-637 |

## 10. Gap closure (revision 2026-12-01)

Source: `.devteam/state/gaps/codebase-audit.md` (15 lines of chains `mock-faults`, `alpaca-timeout`, `gate-doors`, `store-atomic` and `ops-alerts`) and `decisions.md`, revision 2026-12-01. "Kind" is as in section 9.

| # | Logged by | Gap | Kind | Closed by |
| --- | --- | --- | --- | --- |
| 1 | D44 | `Store` has no `order_events` accessor | spec | D-86; R-596 reworded to the built check |
| 2 | Q19 | "Blocked alerts" is undefined | spec | R-607 names the definition in `requirements.md`, "Reading an acceptance check" |
| 3 | F17 | Rank of `reply_next` against `fail_next` and `reject_next`; a losing reply stays queued | pin | D-79, D-80; 6.5; R-638, R-639; step F21 |
| 4 | F17 | `reply_next` answers without a key-header check | pin | D-81; 6.5; R-640; step F23 |
| 5 | `decisions.md` | What `path` of `reply_next` is compared with | pin | D-82; 6.5; R-578 reworded; R-642; step F24 |
| 6 | N20 | `submit_planned` gets `KillSwitchOnly` for a `pt-flatten-` `Intent` row | none | D-89; R-563 (step O86); chain `live-killswitch-intents` is After `gate-doors` |
| 7 | D45 | The hash of the run and of the trial are assumed equal | pin | D-83; R-643; step D47 |
| 8 | D45 | The error variant of a NaN Sharpe | pin | D-84; R-644; step D48 |
| 9 | D45 | Empty equity with a NaN Sharpe | spec | R-597 and its edge row reworded to the built test |
| 10 | D45 | `at` stored to the second has no accessor | spec | R-597 edge row reworded to the built test (second connection, D-86) |
| 11 | E37 | The edge rows of R-572 cannot reach `percent_encode` | spec | D-88; R-572 edge row reworded to the built tests |
| 12 | F18 | Signature of `reject_nth` | spec | 6.1; R-579 names it |
| 13 | F18 | Which requests count toward `k` | pin | D-80; 6.5; R-641; step F22 |
| 14 | F18 | `reject_nth` against `fail_next` and `reject_next` on one request | pin | D-79, D-80; 6.5; R-638, R-639, R-641; steps F21, F22 |
| 15 | N21 | Order of the already-sent check and the id prefix | spec | D-87; R-554 edge row reworded to the built test |
| 16 | Q20 | A symbol with a missing bar in `positions` | pin | D-85; R-645; step Q22 |
| 17 | Q20 | Overflow of the sum of absolute values | pin | D-85; R-646; step Q22 |
| 18 | `decisions.md` Q11 | A position value above `Decimal::MAX` panics in `status_json` | fix | AF-31; D-78; 6.4 row 20; R-606; step Q21 |

Rows 3 and 4 are one line of the gap file. Rows 5 and 18 are not in it.

## 11. Gap closure (second revision 2026-12-01)

Source: `.devteam/state/gaps/codebase-audit.md` (21 lines of chains `engine-book`, `config-rate`, `risk-overflow`, `live-rebalance` and `capture`) and `decisions.md`, "Revision 2026-12-01 (second)". "Kind" is as in section 9.

| # | Logged by | Gap | Kind | Closed by |
| --- | --- | --- | --- | --- |
| 1 | K30 | The signature of `Book::apply` was assumed | spec | 6.1 states it with its error cases; R-600 names it |
| 2 | K30 | The position entry after a zero-quantity fill | pin | D-90; R-647; step K33 |
| 3 | K30 | The text of `EngineError::Invalid` | spec | D-91; R-600: the variant only |
| 4 | C18 | The pre-design hash value was not given | spec | R-594 names the config and the hash |
| 5 | C18 | The error variant of a negative limit | spec | R-594 edge row: neither `Ok` nor `ConfigError::Invalid`; the variant is not asserted |
| 6 | J08 | The check of R-552 is a `pt-archtest` scan outside the Files of J08 | spec | D-97; R-552 clauses (a) and (b); step W11 Uses the six `lib.rs` files |
| 7 | J08 | The inputs of the gross-sum case of R-599 | spec | R-599 takes the inputs as built |
| 8 | O83 | "Every bar missing" is not tested; the message for several symbols | spec | D-96; R-560 and its edge row reworded to the built test (every `all` bar missing); every raw bar missing: R-651 |
| 9 | O83 | A held position outside the universe is not checked for an adjusted close | pin | D-94; section 4; R-560 reworded; R-650; step O97 |
| 10 | O83 | With every bar missing the reference-date check alerts first | pin | D-95; 6.3; R-651; step O98 |
| 11 | G28 | An empty universe | pin | D-92; 6.1; 6.2 "Refused before any request"; R-648; step G42 |
| 12 | G28 | `today` minus 30 days before `NaiveDate::MIN` | pin | D-92; 6.2 "Refused before any request"; R-648; step G42 |
| 13 | G29 | `today` minus 14 days and minus 1 day before `NaiveDate::MIN` | spec | 6.2: both dates exist whenever the 30-day date does |
| 14 | G39 | G29 had built the `records` rule; G39 holds tests only | none | Plan: G39 is marked tests only, as built |
| 15 | G33 | "The ten other entries are those of R-584" | spec | R-585: equal to a capture of the same mock without the fault |
| 16 | G33 | The UTF-8 test pins the whole file text | spec | R-582 edge row cites the form of R-626 |
| 17 | G34 | The rename itself is not observable | spec | R-587: checked by "no `.tmp` file" and the two `clock.json` faults (D-74) |
| 18 | G34 | The cash of the first capture is unstated | spec | R-587: no claim on the first capture |
| 19 | G37 | A scrub string that holds JSON syntax | pin | D-93; 6.2 "Redaction guarantee"; R-649; step G43 |
| 20 | J08 | A zero-quantity order in `check_orders` | pin | D-99; 6.3; R-599 edge row states the built test |
| 21 | J08 | `OrderIntent` has public fields (logged as outside scope) | spec | D-100; standards ST-31 and precedence row 10; section 4 |
| 22 | `decisions.md` | Step O83 added a fifth `record_alert` call to `rebalance.rs` | spec | D-98; R-561 gains the case and the scan; steps O84 and O85 reworded |
| 23 | `decisions.md` | Steps F19 and F20 must not widen the mock's exemption | spec | R-552 clause (b) scans every file of the mock; chain `contract-mock` comes after chain `policy-close` |

Rows 20 and 21 were added to the gap file after `decisions.md` was written; they are closed under its "Finding rule" and standards precedence row 1. Rows 22 and 23 are not in the gap file.

## 12. Gap closure (third revision 2026-12-01)

Source: `.devteam/state/gaps/codebase-audit.md` (10 lines of chains `live-alerts`, `live-killswitch-intents` and `shadow-fixes`) and `decisions.md`, "Revision 2026-12-01 (third)". "Kind" is as in section 9.

| # | Logged by | Gap | Kind | Closed by |
| --- | --- | --- | --- | --- |
| 1 | O84 | The error variant of R-562 for blocked alerts | pin | D-102; R-654; step O101 |
| 2 | O84 | The message texts of the late skip and of the missing asset | pin | D-104; R-655, R-656 (all five unpinned texts); steps O102, O103 |
| 3 | P22 | The rename of R-604 is not observable; the tests pass on a plain write | spec | R-604 reworded to the built test: on Unix a hard link to the first report keeps the first verdict |
| 4 | O87 | The scan of R-570 against the 404 and 422 of a stale cancel | fix | D-101; 6.1; 6.3; R-652, R-653; steps E41, O100 |
| 5 | O87 | Status 429 of the R-570 edge row is not tested | none | Built by step O87 with `reject_next(.., 10, 429)`; the R-570 edge row states it |
| 6 | P23 | "Deleted from a copy of the store" is built as a store without the bars | spec | R-605 reworded |
| 7 | P23 | Every `Err` of `replay_decision` counts as a mismatch, a store failure too | fix | `decisions.md` Q12; D-105; 6.4 row 11; R-605 gains the clause; step P24 |
| 8 | O84 | The mapping from `OpsError` to `LiveError`; the private `warn` helper, copied by step O85 | fix | D-102, D-103; 6.1; R-657; step O104 |
| 9 | O88 | The scan of R-564 for `mark_off_ledger` has no test | none | Built by step O88 in `crates/live/tests/flatten_off_ledger_atomic.rs` |
| 10 | O87 | `killswitch.rs` encodes 422 by the order of the statuses | fix | As row 4 |

## 13. Gap closure (fourth revision 2026-12-01)

Source: `.devteam/state/gaps/codebase-audit.md` (10 lines of chains `properties-money`, `engine-close`, `capture-pins` and `cli-wiring`) and `decisions.md`, "Revision 2026-12-01 (fourth)". "Kind" is as in section 9.

| # | Logged by | Gap | Kind | Closed by |
| --- | --- | --- | --- | --- |
| 1 | V19 | R-611: a decimal of magnitude 10^18 with 12 places exceeds the 96-bit mantissa of `Decimal` | spec | D-108; R-611 reworded to the built generator |
| 2 | V19 | R-611: the `Err` variants are not named | spec | D-108; R-611 names `CoreError::NonPositivePrice` and `CoreError::NotFinite`, as built |
| 3 | V19 | R-618: "failure persistence is off" is not observable; the fixed seed is checked by two runners only | spec | D-108; R-618 reworded to the built test |
| 4 | K33 | R-647: the two edge rows give no costs and no starting positions | spec | The edge row of R-647 states the built numbers |
| 5 | G41 | R-637: the status of the `clock.json` entry after five 500 replies | none | R-585, built by step G33 (`crates/data/tests/capture_failed.rs`); R-637 names it |
| 6 | V20 | R-612: the date distribution is not specified | spec | D-108; R-612 reworded to the built generator |
| 7 | V20 | R-612: "lies in another calendar month" | spec | R-612: the `trade_date` has another year and month than the `signal_date` |
| 8 | K32 | R-601: "unchanged" has no new test; the Uses entry `crates/shadow/src/daily.rs` holds no `apply_fill` | spec | R-601 names the five existing test files that pass unedited; the Uses entry is a file the scan reads (step P20 moved it to `Book::apply`); the committed row of K32 is not edited |
| 9 | R72 | `backtest crosscheck` opens the store with `Store::open`; no scan flags it | pin | D-109; 6.3; R-592 narrowed; R-658; step R75 (also `validate dsr`, `validate pbo`, `validate benchmark`) |
| 10 | V21 | R-613: the cap clause against the rounding of 5.10.3; "non-finite input" for a covariance | spec | `decisions.md` Q13; D-106, D-107; R-613 reworded; step V21 keeps its row |

## 14. Owner decision (revision 2026-12-02)

Source: `decisions.md`, "Revision 2026-12-02", and the notes of step V22 (not built). "Kind" is as in section 9.

| # | Logged by | Gap | Kind | Closed by |
| --- | --- | --- | --- | --- |
| 1 | V22 | R-614: `rejected` does not keep its input order when a per-order rejection follows an order rejected `Gross` | fix | `decisions.md` Q14; AF-32; D-110; 6.3; 6.4 row 21; R-659; step J09 |
| 2 | V22 | R-614: "reducing" and "touched" are not defined for the weight clause | spec | D-112; R-614 clause (f) |
| 3 | V22 | R-614: `max_order_notional` has no upper bound | spec | D-111; R-614 |
| 4 | architect | The weight clause of the draft of V22 fails for `check_orders` as built: an order approved as reducing against an order rejected `Gross` | fix | `decisions.md` Q15; AF-33; D-113; 6.3; 6.4 row 22; R-660; step J10. D-112: clause (f) of R-614 covers every symbol and clause (g) is new |

## 15. Re-plan 1 of chain `live-faults` (2026-12-02)

Source: the failure of step O95 (its locked test `orders_that_are_not_json_fail_the_run`) and `decisions.md`, "Re-plan 2026-12-02". "Kind" is as in section 9.

| # | Logged by | Gap | Kind | Closed by |
| --- | --- | --- | --- | --- |
| 1 | O95 | R-569: the body `{` on `GET /v2/orders` fails the run and leaves one paper ledger entry, the opening balance | fix | AF-34; D-114; 6.3; 6.4 row 23; R-662; step O106. R-569 keeps its text; step O95 keeps its row |
| 2 | architect | No test asserts the requests of a path of `reconcile`, whose body step O106 rewrites | pin | D-115; 6.3; R-661; step O105 |

## 16. Re-plan: chain `deps-yanked` (2026-12-02)

Source: the failure of the CI `audit` job on `main` and on `integration/codebase-audit`, and `decisions.md`, "Re-plan 2026-12-02: chain deps-yanked". "Kind" is as in section 9.

| # | Logged by | Gap | Kind | Closed by |
| --- | --- | --- | --- | --- |
| 1 | CI job `audit` (GR-18) | `pin-project-lite` 0.2.18 in `Cargo.lock` was yanked upstream: `error[yanked]`, `advisories FAILED` | fix | `decisions.md` Q16; D-116; R-663; step W13. R-621, `deny.toml` and the job keep their text |

## 17. Gap closure (second revision 2026-12-02)

Source: `.devteam/state/gaps/codebase-audit.md` (11 lines of chains `cli-wiring`, `risk-rejected-order`, `properties-money` and `properties-system`) and `decisions.md`, "Revision 2026-12-02 (second)". "Kind" is as in section 9.

| # | Logged by | Gap | Kind | Closed by |
| --- | --- | --- | --- | --- |
| 1 | R69 | The override check of `PT_ALPACA_TRADING_URL` and `PT_ALPACA_DATA_URL` moved from `dispatch` into the client build of each command; `calendar sync`, `data ingest` and `universe verify` create the store before they report a refused override; no test pins the order | fix | AF-35; D-117; 6.1; 6.3; R-664; step R76 |
| 2 | R73 | `deploy/cron.example` line 13: the redirect to `var/run.log` fails when `var/` does not exist, so `trader run --if-due` is never started | fix | AF-36; D-118; 6.4 row 24; R-665; step R77 |
| 3 | R73 | `deploy/cron.example` line 2: the header says the keys come from "a file you source yourself", against the `PT_SECRETS_FILE` line | fix | AF-36; D-118; 6.4 row 24; R-666; step R78 |
| 4 | J10 | `pretrade.rs` line 79: the comment says every quantity is at least 1; an order of quantity 0 reaches `step` | fix | AF-37; D-119; R-667; step J11. No behaviour changes |
| 5 | J10 | `pretrade.rs` line 36: the doc comment names the position left by the approved orders; the first walk uses the position left by every order that passed the first three checks | fix | AF-37; D-119; R-668; step J12. Doc comment only |
| 6 | V22 | R-614 clause (f): the text does not say what the clause does for a final position beyond the range of a `Decimal` | spec | D-121; R-614 clause (f): such a position fails the clause |
| 7 | V23 | R-615 gives no initial capital, limits, dates, volume, high or low | spec | D-121; R-615 states the built values |
| 8 | V23 | R-615 "2 trade dates": where they are drawn from; the number of skipped cases is not measured | spec | D-121; R-615: two different sessions among the 60 simulated ones; skipped cases are not counted; at least one case is compared |
| 9 | V24 | R-616: no length or range for the equity series; the `Err` conditions of `pbo_cscv` | spec | D-121; R-616: 1 to 100 values in [0.01, 1e6]; any `Err` passes; at least one case is `Ok` |
| 10 | V25 | R-617: the numbering of "session 280"; no calendar, lookbacks or `VolParams` | spec | D-121; R-617 states the built values, sessions numbered from 0 |
| 11 | V19 | `prop_core.rs` line 12: the doc comment says the 96-bit cap applies at 12 places; it also binds at 11 | fix | AF-38; D-120; R-669; step V27. Doc comment only |
