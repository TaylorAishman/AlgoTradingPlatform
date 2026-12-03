# Decisions: codebase-audit

Goal: take an in-depth audit of the code base top to bottom; since the owner has the Alpaca API key, remove redundant code and focus on the core; find gaps, improvements or bugs through an adversarial approach.

Answered by the owner on 2026-11-30.

## Questions

**Q1. What does this design deliver: fixes, or a findings list?**
Answer: audit plus fixes. The architect reads every source file at design time and records each confirmed finding in `architecture.md`. Each finding becomes a requirement and a step, so the chains change code in this one design and run.

**Q2. What does "redundant" cover, that is, what may be removed?**
Answer: unreferenced only. Delete code, dependencies, config keys, fixtures and duplicate helpers that no command, requirement or test needs. No command, flag, config key, output or exit code changes. `pt-mock-alpaca` stays, because agents and CI never hold keys. `trader data import-csv`, `trader calendar import`, `pt-vector`, `trader backtest crosscheck` and `trader validate dsr|pbo|benchmark` all stay.

**Q3. Do the five operating stages and the one-time first-order flow stay?**
Answer: keep all. `backtest`, `ingest`, `dry_run`, `first_order`, `paper`, the flat confirmation, the strategy allowlist and `[first_order]` stay as built. The audit attacks them only for bypasses, with no change to order safety.

**Q4. How is the real Alpaca paper API used as evidence, given that agents may never read the keys?**
Answer: an owner-run capture. The plan adds one read-only command that the owner runs with keys. It writes the real responses for account, clock, calendar, asset, bars, orders, positions and activities to files, with the keys, account number and account id redacted. The owner commits the files, and they replace the hand-written fixtures in `crates/alpaca/tests/fixtures/`. The parsers and `pt-mock-alpaca` are then tested against them. The capture is one owner step, and build work that depends on the captured files comes After it.

**Q5. Which feed do daily bars come from on the owner's plan?**
Answer: not yet known. `data.feed` stays a config value with default `sip`, and both feeds stay supported. The IEX consequences in paper-trader architecture 3.3 stay guarded, and the audit treats the feed as unverified. The Q4 capture may settle it later (K14, K18, K22).

## Assumptions (stated by the architect, not challenged by the owner)

- **Authority order:** unchanged from paper-trader architecture 2.1 (owner decisions, then primary sources, then the brief, then review). The precedence table in `docs/reference/README.md` is still TODO.
- **Earlier decisions:** every answer in `docs/design/paper-trader/decisions.md` and `docs/design/paper-trader-fixes/decisions.md` stands.
- **Pinned behaviours:** the accepted confirmations of paper-trader-fixes stay pinned (G-01 to G-04, G-26, G-27, G-50 to G-52, G-57 to G-59, G-61 to G-63, G-90, G-91, G-93). Where the audit disagrees with a pin, it is listed as an open question and not changed.
- **Finding rule:** a defect is fixed. Defects are wrong money, a hole in order safety, data loss, a swallowed error, an overflow, a non-atomic write or a secret leak. Unspecified behaviour is pinned by a requirement and a test.
- **Finding scope:** all confirmed findings in all 20 crates, `deploy/` and the example configs. They are ordered order safety, then money correctness, data integrity, the broker contract, and finally hygiene.
- **Known carried findings in scope:**
  - A late rebalance with a missing bar on the signal date becomes `DataNotReady` and fails closed.
  - `crates/cli/src/wiring.rs` ignores `data.max_requests_per_minute`; it is fixed to read the config value.
  - The three flaky tests are investigated, and changed only where a cause is found in code.
- **Tests:** a test is deleted only together with the feature it proves. No test is merged, loosened or removed for size alone.
- **Adversarial method:** the architect reads the source at design time. The plan then adds property tests on the pure crates, fault injection through `pt-mock-alpaca`, boundary and non-finite inputs, repeat and crash-restart runs of `trader run`, and mutation testing. `proptest` is added as a dev-dependency only.
- **Guardrail tooling:**
  - At T2: `cargo-deny`, a secret scan, a `cargo-llvm-cov` coverage floor, and `cargo-mutants` on changed files.
  - At T3: a full mutation run and timing tests.
  - The integrator builds these in a `guardrails` chain. There is no `cargo-fuzz`, because it needs nightly and the toolchain is pinned to 1.100.0.
- **Design files:** the five-file format. Earlier design documents are not edited, and a superseded requirement is restated under its R-number.
- **IDs:** new requirements start at R-552 and new decisions at D-32. Component letters keep the paper-trader-fixes assignment, and `Z` is guardrails.
- **Standards:** Rust API Guidelines, the Rust Style Guide, a Clippy `pedantic` subset, the registry's "Financial calculation and trading" row, and the `CLAUDE.md` conventions.
- **Secrets and run data:** no agent reads a secrets file, a `.env` file, or the owner's `var/` database and logs. All tests use fake keys and loopback.
- **Scope limits unchanged:** no live endpoint, Rust only, SQLite only, daily-bar ETFs only, and REST polling (the `trade_updates` websocket stays deferred). Whole shares only.
- **No new features:** no new strategy, estimator, data source or command, except the Q4 capture command.
- **Conflicts settled by recorded decisions, not reopened:** K04, K05, K06, K07, K09, K10, K11, K15, K16, K17, K19, K20, K21. K14, K18 and K22 are covered by Q5 and Q4. K01, K02, K03, K08, K12 and K13 have no effect on this goal.

## Later decisions

**Q6. How are the chrono and chrono-tz "unmaintained" advisories handled?** (2026-11-30, raised in the guardrails review)
Answer: unmaintained notices warn. Vulnerability and unsound advisories fail. No advisory ID is ignored by hand. `deny.toml` sets `unmaintained = "all"`, and every cargo-deny run passes `-W unmaintained`, because cargo-deny 0.22.2 has no file-level warn setting. RUSTSEC-2026-0543 (chrono) and RUSTSEC-2026-0555 (chrono-tz) have no fixed version.

## Revision 2026-11-30: close the requirement gaps

Goal: close the requirement gaps logged in `.devteam/state/gaps/codebase-audit.md` by the `skeleton` chain (20 lines), plus two items from its replan and review. Answered by the owner on 2026-11-30.

**Q7. Capture files for 429 and 5xx replies: the HTTP client drops their body. Which wins?**
Answer: narrow the spec. Architecture 6.2 "File content" becomes: the redacted body for a 2xx reply and for a 4xx reply other than 429; an empty file for 429, 5xx and any failure with no reply. `pt-alpaca` is not changed. R-585 gains "the 500 file is empty".

**Q8. `redact(file: &str, body: &str, scrub)` has two adjacent `&str` parameters, against ST-13. How is it resolved?**
Answer: exempt it from ST-13. The signature stays as built and reviewed. `standards.md` gains an exceptions row for `pt_data::capture::redact`, citing this decision. (The architect's alternative, splitting it into `redact` and `redact_account`, was not chosen.)

**Q9. Format of the captured files?**
Answer: normalised JSON, as built. Each body is parsed, redacted, and written with `serde_json::to_string_pretty`: two-space indent, no trailing newline, object keys in byte order, numbers re-serialised. The broker's key order and whitespace are not kept. `serde_json` `preserve_order` stays off.

### Assumptions for the remaining gaps (stated by the architect, not challenged by the owner)

**Scrub and redaction**
- The R-583 sentence "no file written by `capture` ... contains either" moves to R-582. R-583 covers the pure function only.
- A non-JSON body with no scrub strings is returned unchanged, byte for byte. This is pinned.
- Numbers and separators are fixed, not pinned. After serialisation the whole output text passes through the scrub once more, and the `MANIFEST.json` text passes through the same scrub. The guarantee holds for scrub strings that contain no `*`.
- Key collision is pinned. When two keys become equal after scrubbing, the value of the later key in byte order is kept. A duplicate key in the input keeps its last value.
- Idempotency of `redact` is stated for scrub strings that share no substring with `***` or `REDACTED`.

**Tests and faults**
- The end-to-end scrub check uses `MockAlpaca::reply_next` with a 200 body that holds the fake keys in a string value, in a key, and in a non-JSON body. It runs in a chain After `mock-faults`. The cash-seeding test stays.
- The R-587 unwritable-file fault is a directory named `clock.json` inside `out_dir`. The rename fails, `capture` returns `DataError::Invalid`, files written before it stay, and `MANIFEST.json` is not written or replaced.
- Test scratch directories stay under `std::env::temp_dir()`, built by `crates/data/tests/capture_common/mod.rs`. No dev-dependency is added.

**Requests and status recording**
- The R-584 edge row becomes "the first universe symbol is sent verbatim". `Symbol::new` admits only `A-Z`, `0-9` and `.`.
- `records` for status 200:
  - an array body gives its length;
  - a bars file gives the sum of the array lengths in its `bars` object, so `{}` gives 0;
  - any other JSON object gives 1;
  - a non-JSON body, a scalar, or a bars file without a `bars` object gives `null`.
  - `next_page_token` is not followed. The exit code depends on status only.
- Every error from `get_trading` or `get_data` other than `Rejected`, `RateLimited` and `Server` is recorded as status 0 with an empty file. The manifest wording becomes "0 when no HTTP status was obtained".
- Any 2xx reply is recorded as 200.
- `capture` uses the client's existing retries. The timing in architecture 6.3 is unchanged.

**Manifest and command**
- `MANIFEST.json` layout is pinned as built: pretty-printed, top-level keys `captured_on` and `entries`, entry keys `file`, `records`, `request` and `status`.
- `<today>` is pinned as the UTC date of the system clock, read once in `cmd_capture`.
- `dispatch` builds the client twice; this is left as it is and recorded under "Behaviours examined and left as they are".

**Structure of the revision**
- Landed `guardrails` and reviewed `skeleton` get no new step.
- Unbuilt steps G28, G29, G33, G34 and R68 are reworded to these pins and keep their IDs.
- New IDs start at R-626, D-62 and G35.

**Q10. Are `try_alert` and `reply_next` exempt from ST-13?** (2026-12-01, raised in the review of chains `ops-alerts` and `mock-faults`)
Answer: yes, both are exempt, as `redact` is (Q8). The architecture fixes both signatures, and each has two adjacent `&str` parameters:
- `Alerter::try_alert(.., code: &str, message: &str, ..)` copies the existing `alert`.
- `MockAlpaca::reply_next(method: &str, path: &str, status, body)` is a test helper.

Standards section 5.2 lists both. Neither signature changes.

## Revision 2026-12-01: close the wave-3 requirement gaps

Goal: close the requirement gaps logged in `.devteam/state/gaps/codebase-audit.md` by chains `mock-faults`, `redact`, `alpaca-timeout`, `gate-doors`, `store-atomic` and `ops-alerts` (15 lines). Answered by the owner on 2026-12-01.

**Q11. Does this revision fix the per-position overflow in `status_json`?**
Answer: fix `status_json` only.
- The problem: `crates/ops/src/report.rs` computes each position value with `Price::notional`, a plain `Decimal * Decimal`, which panics when the product exceeds `Decimal::MAX`.
- The fix: a position whose value overflows gets `value: null`, and `gross_exposure` is `null`. R-606 gains this clause. One new source step in an ops chain, plus a pin.
- Not changed: `Price::notional` and its four other call sites (`crates/engine/src/book.rs`, `simulate.rs`, `cost.rs`, `crates/shadow/src/daily.rs`). Whether real inputs can reach them has not been examined.

### Assumptions (stated by the architect, not challenged by the owner)

**Gaps already closed on the reviewed chains.** Each requirement cell is reworded to match the built test. No new step.
- D44 / R-596: no `order_events` accessor is added. The check reads `order_events` on a file-backed store through a second `rusqlite::Connection`, the existing pattern.
- Q19 / R-607: "blocked alerts" is the `block_alerts` trigger with `RAISE(ABORT, 'blocked')`, as `requirements.md` "Reading an acceptance check" defines it. The R-607 cell points to that definition.
- D45 / R-597:
  - `at` is stored truncated to the second (12:00:05.678 is stored as `2024-02-01T12:00:05Z`).
  - Empty equity with a NaN Sharpe gives `Err`, with no run row and no trial.
- E37 / R-572: the edge rows become
  - page token `xé` is sent as `page_token=x%C3%A9` through `daily_bars`;
  - `order_by_client_id("")` sends an empty `client_order_id=`.
  - `percent_encode` stays `pub(crate)`.
- F17 / R-578: `reply_next` matches "a path that starts with `path`", compared against the path without its query.
- F18 / R-579: the signature `reject_nth(&self, k: u32, status: u16)` is fixed by architecture 6.1.
- N21 / R-554: already-sent is checked before the id prefix, as built and tested. With `first_order_already_sent` set and a wrong-prefix id, the result is `FirstOrderAlreadySent`.

**Behaviour pinned as built by new tests-only steps.**
- Mock hook precedence:
  - One request is answered by the first of `fail_next`, `reject_nth`, `reject_next`, `reply_next`, the auth check, then the normal route.
  - A hook that loses is not used up, except the `reject_nth` countdown, which decrements on every request. When its firing request is also answered by `fail_next`, the `fail_next` status is sent and the `reject_nth` is spent.
- `reply_next` answers a request without the key headers, as `fail_next` and `reject_next` do.
- Every recorded request counts toward `k` for `reject_nth`, on any route, including unauthorised requests and requests answered by another hook.
- D45 trial hash: the run and the trial are each stored as given; the two hashes are not compared. The only production caller derives both from the same values.
- D45 NaN Sharpe gives `Err(StoreError::Sql(_))`. Only the variant is pinned, not the message text.
- Q20 missing bar: the position entry is kept with `symbol`, `qty` and `value: null`, and `gross_exposure` is `null`.
- Q20 sum overflow: `gross_exposure` is `null`.

**The N20 outside-scope line.**
- R-563 (step O86, chain `live-killswitch-intents`) covers it.
- `live-killswitch-intents` gains `gate-doors` in its After column.
- Until that chain lands, `submit_planned` fails closed at a `pt-flatten-` Intent row. This is accepted.

**Structure of the revision.**
- Landed and reviewed chains get no new step.
- New chains:
  - `mock-pins`: After `skeleton`, `mock-faults`.
  - `store-pins`: After `skeleton`, `store-atomic`.
  - `ops-overflow`: After `skeleton`, `ops-alerts`; one source step plus the pin.
- New IDs start at R-638, D-78, F21, D47 and Q21.

## Revision 2026-12-01 (second): close the gaps of chains risk-overflow to capture

Goal: close the 19 requirement gaps logged by the chains built after the first revision. The architect raised no question. Every candidate is settled by recorded decisions: pins G-01 to G-04, Q11 and D-65.

### Assumptions (stated by the architect, not challenged by the owner)

**AF-03 and the alert path**
- A held position outside the decision universe is not closed silently. `plan_orders` returns `MissingPrice`, so `rebalance` fails with `run_failed` and writes no decision and no order. This is pin G-03 / R-457, and it is not reopened.
- R-560 is reworded to "every symbol of the decision universe (configured, snapshotted, tradable) and the risk-free symbol". With several symbols missing, they are sorted, joined by `, `, and reported in one alert.
- O83 added a fifth `record_alert` call (`no adjusted close ...`).
  - R-561 gains that `data_not_ready` case.
  - R-561 gains a scan: no `.record_alert(` in `crates/live/src/rebalance.rs` or `settle.rs`.
  - Unbuilt steps O84 and O85 are reworded to assert both. Their IDs are kept.
- New tests-only chain `live-rebalance-pins` (After `skeleton`, `live-rebalance`):
  - O97: a held, untradable symbol gives an error that is not `DataNotReady`, with no decision row, no order row and no `data_not_ready` alert.
  - O98: when the raw bar and the adjusted bar are both missing, the raw-bar alert comes alone.

**R-552 and the W11 scan**
- R-552's check splits into two clauses under the same ID:
  - (a) Per crate, `src/lib.rs` has no `#![allow(clippy::` and CHECK_T0 passes. Steps C19, G30, H19, J08, K32 and O90 prove this.
  - (b) The workspace-wide scan, which W11 proves.
- W11's Files stay as they are. W11's Uses gains the six crate `src/lib.rs` paths.
- The scan walks every `.rs` file under `crates/<crate>/src` recursively and matches with whitespace removed.
- Item-level `#[allow]` attributes stay outside the scan.
- F19 and F20 must not widen the mock's exemption.

**Gaps closed by rewording only**
- K30: architecture 6.1 gains `Book::apply` as built. Only the `Invalid` variant is pinned, not the message text.
- C18:
  - R-594 names the pre-design hash `b16b7b1f...35365`.
  - A negative limit gives an error that is not `ConfigError::Invalid`.
- J08: R-599's gross-sum cell takes the inputs as built.
- G33: R-585's "ten other entries" equal those of a capture of the same mock without the fault. The UTF-8 row cites the R-634 format.
- G34:
  - The rename itself is not directly observable; the checks are "no `.tmp` left" and the two `clock.json` faults.
  - No claim is made on the first capture's cash.
- G39 is marked tests-only as built.
- The G29 14-day and 1-day date floors are unreachable once the 30-day floor passes.

**Gaps pinned by new tests-only steps**
- K33 in `engine-close`, ahead of K32: a zero-quantity fill leaves no position entry for an unheld symbol and leaves a held quantity unchanged.
- G42 in `capture-pins`: an empty universe, or a `today` within 30 days of `NaiveDate::MIN`, gives `DataError::Invalid`. In both cases no request is made and `out_dir` is not created.
- G43 in `capture-pins`: with the scrub string `"`, `capture` returns `Ok`, and `MANIFEST.json` contains no `"` and does not parse. The guarantees of R-631 and R-635 hold only when no scrub string occurs in the manifest's layout text, keys or numbers.

**Not reopened**
- Pin G-03 / R-457.
- Q11: `Price::notional` stays unchecked.
- R-146 and R-448: an ineligible symbol closes with its reason recorded and no alert.

**IDs**
- New IDs start at R-647, D-90, G42, K33 and O97. O96 is taken: re-plan 1 of chain `live-hygiene` (2026-12-01) gave it to the step "Pin that a rejected `-r6` of an edited approval is retried as `-r7`".
- Reviewed chains get no new step.

**Gap lines logged after this section was written** (two lines of step J08 as rebuilt, 21 lines in all)
- A zero-quantity order in `check_orders` is pinned as built: it is not reducing, so it gets the `WeightCap` and `Gross` checks. The R-599 edge row states the built test. No new step.
- `OrderIntent` keeps its public fields. No library or binary code builds one except through `OrderIntent::new`. `standards.md` gains ST-31 with review enforcement and precedence row 10. No new step. Private fields with accessors were not chosen: `standards.md` precedence row 1 leaves existing boundary types as they are.

## Revision 2026-12-01 (third): close the gaps of chains live-alerts, live-killswitch-intents and shadow-fixes

Goal: close the 10 requirement gaps logged by steps O84, O87, O88, P22 and P23 after the second revision. Q12 answered by the owner on 2026-12-01. Code state: `chain/codebase-audit/live-alerts` at `15c3dd2`, `chain/codebase-audit/live-killswitch-intents` at `11c9c7b`, `chain/codebase-audit/shadow-fixes` at `f6b2e70`. Each of the three chains has every step committed; none is reviewed or landed.

### Question

**Q12. Does a store failure inside a replay count as a replay mismatch, or does `fidelity` return it?** (raised by step P23; answered by the owner on 2026-12-01, relayed by the coordinator)
Answer: `fidelity` returns it (option B).
- The problem: as built at `f6b2e70`, `fidelity` counts every `Err` of `replay_decision` as one replay mismatch. That includes `ShadowError::Store(_)` and `ShadowError::Data(DataError::Store(_))` from a failed store read inside the replay. No command calls `replay_decision` on its own, so the cause of such a mismatch is reported nowhere. The "Finding rule" above lists a swallowed error as a defect.
- The fix: `fidelity` returns `ShadowError::Store(_)` and `ShadowError::Data(DataError::Store(_))` of a replay, as it does for its own store reads. Every other replay error stays one mismatch.
- D-48 is narrowed to the errors that are not a store failure. R-605 gains the clause.
- One source step, P24, in the new chain `shadow-replay-store`: After `skeleton`, `shadow-fixes`.
- Not chosen: keeping every replay error as a mismatch (option A).

### Assumptions (stated by the architect, not challenged by the owner)

**Gaps the built tests already close.** Each requirement cell is reworded to the built test. No new step.
- P22 / R-604: on Unix the built test sees the rename: a hard link to the first `signoff.md` still holds the first verdict after the second write. The failed-rename row is built with a directory named `signoff.md` in the output directory.
- P23 / R-605: "the risk-free bars deleted from a copy of the store" becomes "a store built without a bar of the risk-free symbol". `bars` is append-only (ST-06).
- O87 / R-570, status 429: built. `reject_next("POST", "/v2/orders", 10, 429)` outlasts the four retries of the loopback client, which never waits. The edge row states it.
- O88 / R-564: the scan for `mark_off_ledger` is built, in `crates/live/tests/flatten_off_ledger_atomic.rs`. R-564 keeps its text.

**The cancel of an order the broker no longer holds** (two lines of step O87)
- `pt-alpaca` gains `AlpacaError::is_not_cancelable`, true exactly for `Rejected` with status 422.
- `cancel_matching` skips a cancel answered 404 and a cancel for which `is_not_cancelable` is true. It compares no status by order.
- Behaviour stays as built by step O87: 404 and 422 are skipped and not counted; 403, 429 and 500 fail the call.
- R-570 keeps its scan, with no carve-out. `is_order_reject` does not change.
- Two new chains, one per component:
  - `alpaca-not-cancelable`: After `skeleton`.
  - `live-cancel-predicate`: After `skeleton`, `live-killswitch-intents`, `alpaca-not-cancelable`.
- `contract-fixtures` gains `alpaca-not-cancelable` in its After column: its step E40 owns every file under `crates/alpaca/tests/`.

**The warnings of `settle` and `rebalance`** (three lines of step O84)
- A warning that cannot be stored fails the call with `LiveError::Store(_)`. Pinned as built, the variant only. `LiveError` gains no variant.
- `OpsError::Io` maps to `LiveError::Invalid("alert <code>: <text>")`, as built. `try_alert` returns no `OpsError::Io` at `15c3dd2`, so the arm has no test.
- The two private `warn` helpers of `rebalance.rs` and `settle.rs` become one `pub(crate) fn warn` in `crates/live/src/context.rs`. No `From<OpsError> for LiveError` is added.
- The five message texts that no test pins are pinned as built: `late_rebalance_skipped`, `asset_missing`, `not_tradable`, `incomplete_fill`, `order_abandoned` for a leg 2. The gap line names the first two; the other three have the same gap.
- New chain `live-warn`: After `skeleton`, `live-alerts`. Three tests-only steps, then the source step.

**Structure of the revision.**
- The landed chains and the six chains in flight (`ops-overflow`, `live-rebalance-pins`, `validate-fixes`, `shadow-fixes`, `live-alerts`, `live-killswitch-intents`) get no new step and no changed step row.
- Source changes: `crates/alpaca/src/error.rs` (E41), `crates/live/src/killswitch.rs` (O100), `crates/live/src/context.rs`, `rebalance.rs` and `settle.rs` (O104), `crates/shadow/src/fidelity.rs` (P24). One observable behaviour changes, that of Q12; E41, O100 and O104 change none.
- New IDs start at R-652, D-101, E41, O100 and P24. Every ID from `O01` to `O99` is a commit subject on `main` or a step of the plan, and a step is done when `[<ID>]` is in the history, so the steps of `pt-live` go on with three digits.

## Revision 2026-12-01 (fourth): close the gaps of chains properties-money, engine-close, capture-pins and cli-wiring

Goal: close the 10 requirement gaps logged by steps V19, V20, V21, K32, K33, G41 and R72 after the third revision. Q13 answered by the owner on 2026-12-01. Code state: `main` at `d875c5d`, `chain/codebase-audit/properties-money` at `bbeab1c` (steps V19 and V20 committed; V21 and V22 not built), `chain/codebase-audit/engine-close` at `17d2720`, `chain/codebase-audit/capture-pins` at `730eb50`, `chain/codebase-audit/cli-wiring` at `a125b69`.

### Question

**Q13. Does `target_weights` keep the order of paper-trader architecture 5.10.3, where the rounding comes after the clamp?** (raised by step V21; answered by the owner on 2026-12-01, relayed by the coordinator)
Answer: keep the order (option A).
- The problem: R-613 asked `|w| <= max_weight` for every weight. `target_weights` clamps each weight to `[-max_weight, +max_weight]`, scales all weights to `max_gross`, then rounds each to 6 places with midpoints away from zero (5.10.3 steps 5 to 7). A weight at the cap can round up: `max_weight = 0.1234567` gives a weight of 0.123457.
- The ruling: the order of 5.10.3 stays (clamp, gross scale, `round6`). The cap clause of R-613 becomes "every weight has `|w| <= round6(max_weight)`", compared exactly as decimals, with no float tolerance.
- No source file changes. `crates/portfolio/src/weights.rs` stays as built.
- Not chosen: any change to the order of 5.10.3.

### Assumptions (stated by the architect, not challenged by the owner)

**The inputs of the sizing property** (the R-613 line of step V21)
- Signals and volatilities are each a finite value or one of NaN, `+inf` and `-inf`. Ranges of the finite values: signals in [-3, 3], volatilities in [0.001, 1].
- The covariance has a finite entry for every ordered pair, is symmetric and has a positive diagonal. It is not forced positive semi-definite: when `u' C u` is not finite and positive, `target_weights` returns every weight 0, and every clause holds.
- "A symbol with a non-finite input" is a symbol whose signal or volatility is not finite. A non-finite covariance entry is outside the property and is not tested.
- `target_vol`, `max_weight` and `max_gross` are each an `f64` in (0, 1], the range `pt-config` accepts for the two caps. `risk.ineligible` is empty.
- `round6(max_weight)` is `round6` of the decimal that `max_weight` prints as in shortest round-trip form. A text that `Decimal::from_scientific` refuses is a value below 10^-12 and counts as 0, as in `target_weights`.
- The row of step V21 keeps its text. V21 is not built.

**Gaps the built tests already close.** Each requirement cell is reworded to the built test. No new step.
- V19 / R-611, decimals: a `Decimal` holds a 96-bit mantissa, so a value with 12 places cannot reach 10^18. The generator takes a mantissa below the smaller of 10^(18 + places) and 2^96 - 1, in magnitude. Up to 10 places the magnitude stays below 10^18; at 11 places below about 7.9 * 10^17; at 12 places below about 7.9 * 10^16.
- V19 / R-611, errors: a finite `x <= 0`, `-0.0` included, gives `CoreError::NonPositivePrice`. NaN, `-NaN`, `+inf` and `-inf` give `CoreError::NotFinite`. The doc comment of `Price::from_f64_shortest` states both.
- V19 / R-618: "failure persistence is off" is `runner().config().failure_persistence.is_none()`. The case count is `runner().config().cases == 256`, and one run calls its body 256 times. The fixed seed is checked inside one test process: two runners draw the same `u64`. No test compares two processes; the seed is a constant of `crates/validate/tests/common/prop.rs`.
- V20 / R-612, dates: a first date 0 to 2999 days after 2010-01-01, then 1 to 399 gaps of 1 to 45 days each.
- V20 / R-612, "another calendar month": the `trade_date` has a year and month that differ from those of the `signal_date`.
- K33 / R-647 edge rows: the two rows state the costs and the starting book of the built test (cost 2 from an entry of 0; costs 3 and 2 on +10 A).
- G41 / R-637: after five 500 replies the `clock.json` entry has status 500 and `records == None`. That is R-585, built by step G33 in `crates/data/tests/capture_failed.rs`. R-637 asserts the request counts of that case and nothing else.
- K32 / R-601: "unchanged" means the existing tests pass with no edit and no new test: `crates/engine/tests/simulate_zero_cost.rs` and `simulate_costed.rs` for old 199 and old 200, `crates/shadow/tests/shadow_trade_day.rs`, `shadow_quiet_day.rs` and `shadow_states.rs` for old 333, old 334 and old 520. The Uses entry `crates/shadow/src/daily.rs` of step K32 names a file its scan reads; that file has called `Book::apply` since step P20. The row of K32 is committed and keeps its text.

**The store of the read-only commands** (the outside-scope line of step R72)
- `backtest crosscheck`, `validate dsr`, `validate pbo` and `validate benchmark` open the store with `Store::open` and create no directory. With a `run.db_path` whose parent directory is missing, each exits 1 with `opening store <db_path>: ...` on standard error, and the directory is not created.
- This stays as built. Q2 allows no change to a command, and `wiring::open_store` would create the directory and an empty database in it. D-59 removed the copy of `open_store` in `backtest run` only.
- `gates` opens the store only when its file exists. It is unchanged and not part of the pin.
- R-592 is narrowed to the config load and to the commands that create the store's directory. R-658 pins the four commands and counts the `Store::open(` calls of `crates/cli/src` per file.
- New chain `cli-store-pins`: After `skeleton`, `cli-wiring`. One tests-only step, R75.

**Structure of the revision.**
- The landed chains and the seven chains in flight (`properties-money`, `cli-wiring`, `capture-pins`, `engine-close`, `shadow-replay-store`, `live-killswitch-intents`, `alpaca-not-cancelable`) get no new step and no changed step row.
- Source changes: none.
- New IDs start at R-658, D-106 and R75.

## Revision 2026-12-02: the listing order of `rejected` in `check_orders`

Goal: build the owner's answers to Q14 and Q15 and close the two wording gaps of R-614 that step V22 logged. Branch `design/codebase-audit-revise-6`. Code state: `main` at `7eb7f46`, `chain/codebase-audit/properties-money` at `0227d38` (steps V19, V20 and V21 committed; V22 not built).

### Questions

**Q14. Does `check_orders` keep `rejected` in input order?** (raised by step V22; answered by the owner on 2026-12-01, relayed by the coordinator)
Answer: yes, input order (option B).
- The problem: as built at `7eb7f46`, `check_orders` pushes the per-order rejections (`NoEquity`, `OrderNotional`, `WeightCap`) while it walks the input and appends the `Gross` rejections afterwards. `rejected` is not a subsequence of the input when a per-order rejection follows an order that is later rejected `Gross`. R-614 asks that approved and rejected each keep their input order.
- The counterexample of step V22: orders [sell 1 BBB, sell 73208556547 BBB], both with reference price 0.01, no `prices` entry, positions {AAA: -1}, equity 0.02, `max_order_notional` 0.01, `max_weight` 0.5, `max_gross` 0.0001. As built, `rejected` is [(sell 73208556547 BBB, `OrderNotional`), (sell 1 BBB, `Gross`)].
- The ruling: `rejected` lists the rejected orders in input order, each with its reason. Which orders are approved, which are rejected and the reason of each do not change. `approved` does not change.
- `rejected` is copied in order into the decision (`Decision.rejected`, set in `finish` of `crates/engine/src/decision.rs`) and into the simulation result (`SimResult.rejected`, extended in `trade` of `crates/engine/src/simulate.rs`). The listing order of both changes for a batch that mixes a `Gross` rejection with a per-order rejection after it.
- One source step, J09, in the new chain `risk-rejected-order`: After `skeleton`, `risk-overflow`. `properties-money` gains `risk-rejected-order` in its After column, so step V22 runs on the fixed order.
- Not chosen: keeping the listing order as built.

**Q15. Does `check_orders` stop approving an order that is reducing only against an order rejected `Gross`?** (raised by the architect in this revision, from the draft test of step V22; answered by the owner on 2026-12-02, relayed by the coordinator)
Answer: yes, fix it (option A). In a batch over the gross cap, an order is approved only if it is reducing against the position left by the approved orders before it.
- The problem: `check_orders` tests an order as reducing against the position left by every earlier order that passed the first three checks. That position includes an order that the batch check then rejects `Gross`. The later order is approved as reducing, and applied without the rejected order it enlarges the position.
- A case, run at `7eb7f46`: held -8 A and +1000 B, both priced 1, equity 100, `max_order_notional` 1000, `max_weight` 0.1, `max_gross` 1, orders [buy 18 A, sell 9 A]. The buy is rejected `Gross` and the sell is approved. The approved order takes A from -8 to -17, a value of 17 against a weight cap of 10, in a batch whose gross exposure is over the cap.
- Old 5.10.4 says an order that increases the absolute position is rejected past either cap. Old 181 says each order is examined against the position left by the approved orders before it.
- Reach: neither caller of `check_orders` builds such a batch. `plan_orders` gives one symbol at most two orders, and the first of the two closes the position to zero, so no reducing order follows a non-reducing order of its symbol. Only a hand-built batch reaches it.
- Q14 ruled that which orders are approved does not change. The "Finding rule" above lists a hole in order safety as a defect that is fixed. Step J08 fixed overflows that only a hand-built batch reaches. The two rulings disagreed on this case, so the architect did not decide it.
- The ruling: the ruling of Q14 on approvals holds for step J09. Step J10 changes approvals in a batch over the gross cap, and nowhere else.
- One more source step, J10, in chain `risk-rejected-order`, after J09. The requirement is R-660. Clause (f) of R-614 loses its exclusion and R-614 gains clause (g).
- Not chosen: pinning the behaviour as built (option B).

### Assumptions (stated by the architect, not challenged by the owner)

**The fix of Q14** (step J09)
- `check_orders` keeps its signature, `GateOutcome`, `Rejection` and the order of its checks. `approved` stays in input order.
- The requirement is R-659, with literal batches: the batch of Q14, a batch with all three reasons that mix (`Gross`, `WeightCap`, `OrderNotional`), the same batch with an approved reducing order inside it, two equal orders with different reasons, and an overflow rejection between two `Gross` rejections. `NoEquity` never mixes: with equity at most 0 every order has it.
- No existing test asserts the order of a list that mixes a `Gross` rejection with a per-order rejection after it. On a trial of step J09 (15 lines added and 14 removed in `pretrade.rs`, not committed) every test of `pt-risk`, `pt-engine`, `pt-validate` and `pt-shadow` passed with no edit: 323 passed, none failed. The tests of `pt-live` and `pt-cli` were not run on the trial; CHECK_T1 at the chain tip runs them.
- No file of `pt-engine`, `pt-validate` or `pt-shadow` changes. Their copy of the list is not tested again.

**What changes downstream of `rejected`**
- The `rejected` array of a stored decision (`outputs_json`) and `SimResult.rejected` list a mixed batch in input order. The JSON layout, its keys and the text of each entry do not change. No stored backtest record holds the list.
- `trader backtest crosscheck` prints the `NotComparable` message on standard output and exits 1. The message names the first entry of `SimResult.rejected`. For a run whose first rejecting trade date has a mixed batch, the order named can differ. The count in the message, the date and the exit code do not change.
- A decision stored before step J09 whose batch has a per-order rejection after an order rejected `Gross` replays with one diff line, `rejected: stored ... but replayed ...`. `fidelity` counts it as one replay mismatch, and `signoff.max_replay_mismatches` defaults to 0. `replay_decision` is not changed: it reports that the code no longer gives the stored output, which is true. Whether the owner's store holds such a decision was not examined: no agent reads `var/`.
- A decision whose batch has no such pair replays as before.

**The inputs and the clauses of R-614** (the two notes of step V22)
- The inputs are those of the draft test of step V22: four symbols; one reference price per symbol; 0 to 12 orders; quantities 1 to `u64::MAX`; positions over the whole `i64` range; prices 0.01 to 10^12; equity -10^9 to 10^12; `max_order_notional` in (0, 10^15]; `max_weight` and `max_gross` in (0, 1] in steps of 0.0001. `pt-config` gives `max_order_notional` no upper bound; 10^15 is 1000 times the largest equity drawn. A quantity of 0 is outside the property: R-599 pins it (D-99).
- "The price" of an order is the `prices` entry of its symbol, else its reference price, as in `check_orders`.
- "Reducing" is the test of `check_orders`: the position after the order is 0 or on the side of the position before it, and smaller in absolute size.
- Clause (f) is the weight clause. The draft applied the approved orders alone to the input positions, for every symbol. That clause fails for `check_orders` as built: the case of Q15, and 1162 of 675122 checked symbols in 3,000,000 generated batches (quantities to 60, positions to 40, prices to 5.00). The 256 fixed cases of the draft did not draw one.
- Before Q15 was answered, clause (f) left out a symbol with an order rejected `Gross`. For every other symbol the approved orders are the orders that passed the first three checks, so the position `check_orders` tested is the position the clause computes. It failed for none of the 675122 checked symbols.
- On a trial of step J09 alone, 2,000,000 more generated batches, half of them over the ranges of R-614: clauses (b) to (e) held for every batch, clause (f) with the exclusion failed for none of 639289 checked symbols, and the clause of the draft failed for 2446.
- With Q15 answered, clause (f) is the one of the draft, over every symbol: the exclusion is dropped. It holds once step J10 is built. Clause (g) is new: when an order of the batch is rejected `Gross`, every approved order is reducing against the position left by the approved orders of its symbol before it.
- Step V22 keeps its row. It asserts R-614 as reworded.

**The fix of Q15** (step J10)
- The first walk stays as built: the first three checks, each order against the position left by the earlier orders that passed them, and the gross exposure projected over all orders that passed. A batch that cannot be valued is still rejected whole.
- In a batch over the gross cap that can be valued, a second walk goes over the orders that passed, in input order, with the position left by the approved orders before each. An order is approved when the first walk found it reducing and it is reducing against that position too. Every other order that passed is rejected `Gross`.
- The fix only takes approvals away. An order rejected before step J10 is rejected after it, with the same reason. An order that the first walk did not find reducing stays rejected `Gross`, also when it would reduce the position left by the approved orders. R-660 pins this with [sell 15 A, sell 3 A] on +10 A.
- Not chosen: approving every order that is reducing against the position left by the approved orders. It would approve orders that are rejected today, and the owner's answer names a condition for approval, not a new ground for it.
- Not chosen: a gross exposure recomputed over the approved orders alone. Old 5.10.4 projects the gross exposure over all orders.
- A batch within the gross cap, a batch that cannot be valued and a batch of `plan_orders` keep their outcome. In a batch of `plan_orders` the first order of a symbol sees the input position in both walks, and a second order follows a first that closes to zero, which is never rejected `Gross` in a batch that can be valued.
- No stored decision changes through step J10, and no decision stored before it replays differently because of it: both callers pass a batch of `plan_orders`.
- The position of the second walk uses checked `i64` arithmetic. A position that cannot be held is not reducing (R-599).
- On a trial of steps J09 and J10 (42 lines added and 14 removed in `pretrade.rs`, not committed): every existing test of `pt-risk` passed with no edit, and so did the cases of R-659 and R-660. Over 2,000,000 generated batches, half of them over the ranges of R-614, the approved list of the trial was a subsequence of the approved list as built, the per-order rejections were equal, and clauses (b) to (g) of R-614 held: clause (f) for 474094 checked symbols, clause (g) for 332101 approved orders. 145514 of the generated batches lost an approval.
- On the same trial, over 1,000,000 batches built by `plan_orders` from generated current and target positions (462681 of them with a `Gross` rejection): `approved` was equal to `approved` as built in every batch, and `rejected` held the same orders with the same reasons. In 221396 of them the listing order of `rejected` differed, which is the change of Q14.
- On the same trial every test of `pt-engine`, `pt-validate` and `pt-shadow` passed with no edit: 273 passed, none failed. The tests of `pt-live` and `pt-cli` were not run on a trial; CHECK_T1 at the chain tip runs them.

**Structure of the revision.**
- The landed chains and the chains in flight get no new step and no changed step row. Steps V19, V20 and V21 are committed and keep their rows; the row of V22 keeps its text.
- Source changes: `crates/risk/src/pretrade.rs` (J09, J10). Two observable behaviours change: that of Q14 (`architecture.md` 6.4 row 21) and that of Q15 (6.4 row 22).
- `standards.md` and `guardrails.md` do not change: the revision adds no rule with `lint` or `archtest` enforcement, no non-functional requirement and no `CLAUDE.md` invariant.
- New IDs start at R-659, D-110, AF-32 and J09. The answer to Q15 adds R-660, D-113 and J10.
- Not part of this revision: the gap line of step R69 (`cli-wiring`) logged in `.devteam/state/gaps/codebase-audit.md`.

## Re-plan 2026-12-02: chain live-faults, step O95

Goal: fix the defect that the locked test of step O95 found. Branch `design/codebase-audit-replan-live-faults-1`. Code state: `main` at `b8c3273`; `chain/codebase-audit/live-faults` at `bea1ed0` (steps O91 to O94 committed; O95 not committed). No question was put to the owner.

### Assumptions (stated by the architect, not challenged by the owner)

**The defect** (Arch AF-34)
- Step O95 is tests only. Of the 16 cases of R-569, 15 pass. With the body `{` on `GET /v2/orders` the run is `Failed`, with one critical alert and no POST, and the paper ledger goes from 0 to 1 entry.
- The cause: on the first run `reconcile` (`crates/live/src/reconcile.rs`) appends the opening balance after its third broker request and makes up to three more afterwards (`/v2/orders`, `/v2/positions`, `/v2/account`). A failure of one of the three returns an error after the write.
- Measured at `b8c3273`: `reject_nth(k, 400)` before a first `reconcile`, for `k` from 1 to 6, leaves 0, 0, 0, 1, 1 and 1 paper ledger entries.
- The entry of a failed run holds the true account cash, and the next run goes on from it. No wrong money results. The defect is a store write by a run that failed.

**Why the owner was not asked**
- R-569 already states the result: a failed run leaves the number of ledger entries it had before.
- The "Finding rule" lists a non-atomic write as a defect that is fixed.
- No requirement, pin or decision of the three designs states that a failed first run keeps the opening balance. Old 295 to old 299 hold before and after.
- No command, flag, config key, output or exit code changes (Q2). No formula, client order id or run phase changes.
- `CLAUDE.md`: the code is fixed, the check is not weakened. R-569 keeps its text.

**The fix** (step O106, D-114)
- `reconcile` makes every broker request of a call before the first store write of that call. On the first run the opening-balance entry is built from the reads and appended after the last request of the path.
- Changed: a first `reconcile` that fails on its fourth, fifth or sixth request writes no opening balance. The next call writes it, with the cash and the date of its own reads.
- Unchanged: the requests of each path and their order; the return value, the halt, the alert and the ledger of every call that returns `Ok`.
- A first run that halts `foreign_order`, `reconciliation_position` or `reconciliation_cash` still writes the opening balance, before the halt. `account_not_flat` writes no ledger entry (old 296).
- Not chosen: narrowing R-569 to leave out the opening balance.
- Not chosen: moving only the order read before the write. The second `/v2/positions` and `/v2/account` requests would still follow it.
- Not chosen: one read of the positions and one of the account per first run. It changes the requests of a run and the `n` of R-567.
- Not chosen: a store transaction around the call. It needs a new `Store` interface in a second component.
- Not chosen: no opening balance on a first run that halts. It is outside the defect.

**The pin** (step O105, D-115)
- No test asserts the requests of a path of `reconcile`, and step O106 rewrites its body. A tests-only step pins them first, as built at `b8c3273`.
- First call, empty paper ledger, with `P` `GET /v2/positions`, `A` `GET /v2/account`, `C` `GET /v2/clock`, `O` `GET /v2/orders`: clean P, A, C, O, P, A; `account_not_flat` P; `foreign_order` P, A, C, O; `reconciliation_position` P, A, C, O, P; `reconciliation_cash` P, A, C, O, P, A.
- Later call: clean and `reconciliation_cash` O, P, A; `reconciliation_position` O, P; `foreign_order` O.

**Trials** (in the re-plan worktree at `b8c3273`, not committed, removed afterwards)
- The cases of R-661 and R-662 were run as written against `reconcile` as built: every case of R-661 held, and R-662 failed first at `k` 4, with the entries stated above.
- The same cases were run on the trial of the fix: every case of R-661 and of R-662 held, and the six existing `reconcile_*.rs` test files passed with no edit.
- The fix was tried with 43 lines added and 28 removed in `reconcile.rs`, with the test files of steps O91 to O94 from `bea1ed0` and the uncommitted test file of step O95 (253 lines) from the chain worktree. Every test of `pt-live` passed with no edit: 380 passed, none failed, among them the 16 cases of O95, the sweep of O93 and 7 trial cases. The sweep left 0 entries for every `k`.
- `cargo clippy -p pt-live --all-targets --locked -- -D warnings` reported nothing on the trial. The strict Clippy pass and the tests of `pt-cli` were not run on the trial; CHECK_T1 at the chain tip runs them.

**Structure of the re-plan.**
- Chain `live-faults` gains steps O105 (tests only) and O106 before O95. The rows of O91 to O94 are committed and keep their text; the row of O95 keeps its text. No new chain; no After column changes.
- Source change: `crates/live/src/reconcile.rs` (O106). One observable behaviour changes (`architecture.md` 6.4 row 23).
- `standards.md` and `guardrails.md` do not change: the re-plan adds no rule with `lint` or `archtest` enforcement, no non-functional requirement and no `CLAUDE.md` invariant. `reconcile.rs` is not a file of the mutation rule of R-620.
- New IDs: R-661, R-662, D-114, D-115, AF-34, O105, O106.

## Re-plan 2026-12-02: chain deps-yanked (owner decision)

Goal: make the CI `audit` job pass again. Branch `design/codebase-audit-replan-deps-1`. Code state: `main` at `e70027d`; `integration/codebase-audit` at `0b7378b`, with the same `Cargo.lock`.

### Question

**Q16. How is the yanked `pin-project-lite` 0.2.18 handled, which fails the CI `audit` job?** (raised by the `audit` job on `main` and on `integration/codebase-audit`; answered by the owner on 2026-12-02, relayed by the coordinator)
Answer: fix it as one small chain.
- The problem: `pin-project-lite` 0.2.18 was yanked upstream. `deny.toml` sets `yanked = "deny"`, so `cargo deny check -W unmaintained licenses advisories bans sources` reports `error[yanked]` for it and `advisories FAILED`. With `CI_GATE=1` no chain lands while the job fails.
- The ruling: one new chain with one step, whose Files are `Cargo.lock` only. The step moves `pin-project-lite` past 0.2.18.
- The `unmaintained` warnings for chrono and chrono-tz stay warnings (Q6). They are not touched.
- `deny.toml`, the `audit` job and `.devteam/config` are not edited.

### Assumptions (stated by the architect, not challenged by the owner)

**The fix** (step W13, D-116)
- `cargo update -p pin-project-lite --precise 0.2.19`. The entry gets `version = "0.2.19"` and a new `checksum`. No other entry of `Cargo.lock` changes. No `Cargo.toml` changes.
- 0.2.19 is the highest compatible version on 2026-12-02: a dry run without `--precise` gives the same move.
- `pin-project-lite` is reached through `futures-util`, which only `js-sys` needs, which only `chrono` and `iana-time-zone` need, for a wasm target. It is not compiled for the host. cargo-deny reads every target (`deny.toml` sets no `targets`).
- No observable behaviour changes: `architecture.md` 6.4 gets no row.
- Not chosen: `yanked = "warn"` or an ignore entry in `deny.toml`. `CLAUDE.md`: the code is fixed, the check is not weakened.
- Not chosen: a `targets` list in `deny.toml` that leaves out wasm. It narrows the audit.
- Not chosen: a full `cargo update`. 20 other packages are behind their latest version; moving them is outside the decision.
- Not chosen: waiting for chains `properties-money` and `properties-system`, which own `Cargo.lock`. Neither can land while the job fails.

**Order of the chains**
- Chain `deps-yanked` is After `skeleton` and starts from `main`.
- `properties-money` gains `deps-yanked` in its After column: both change `Cargo.lock`, and step V22 is not built. `properties-system` follows through `properties-money`.
- Steps V19, V20 and V21 are committed and keep their rows. The row of V22 keeps its text.

**Trials** (in the re-plan worktree at `e70027d`, not committed, `Cargo.lock` restored afterwards; cargo-deny 0.22.2)
- Before the update: the audit command exits 1 with one error, `error[yanked]` for `pin-project-lite 0.2.18`, and the line `advisories FAILED, bans ok, licenses ok, sources ok`.
- After the update: the audit command exits 0 with `advisories ok, bans ok, licenses ok, sources ok`. The four warnings stay: `unmaintained` for chrono and chrono-tz, `duplicate` for `syn` and `windows-sys`.
- The text diff of `Cargo.lock` is two lines of the `pin-project-lite` entry: `version` and `checksum`.
- `cargo tree --workspace --locked -e all` prints the same 730 lines before and after.
- `cargo metadata` gives the licence of 0.2.19 as `Apache-2.0 OR MIT`; `cargo test -p pt-archtest --test licences --locked` passed, 4 tests.
- A second run of the update command leaves `Cargo.lock` byte-equal.
- `git merge-file` of the updated lock with the `Cargo.lock` of `chain/codebase-audit/properties-money` at `0227d38`, over the lock of `main`, reports no conflict; the result holds 0.2.19 and `proptest`.
- 0.2.19 was not in the local cargo cache before the trial. The workspace build, Clippy and the full test run were not run on the trial; CHECK_T0 for a change of `Cargo.lock` runs them over the whole workspace.

**Structure of the re-plan.**
- New chain `deps-yanked` with one step, W13. One changed After column, that of `properties-money`. No other chain and no committed step row changes.
- No source file changes. `standards.md` and `guardrails.md` do not change: GR-18 exists, and the re-plan adds no rule with `lint` or `archtest` enforcement, no non-functional requirement and no `CLAUDE.md` invariant.
- New IDs: Q16, R-663, D-116, W13.

## Revision 2026-12-02 (second): close the gaps of chains cli-wiring, risk-rejected-order, properties-money and properties-system

Goal: close the 11 gap lines logged by steps R69, R73, J10, V19, V22, V23, V24 and V25 after the 2026-12-02 revision. No question was put to the owner. Branch `design/codebase-audit-revise-7`. Code state: `main` at `3179fda`; every chain is landed except `owner-capture`, `contract-fixtures` and `contract-mock`, which are not built.

### Assumptions (stated by the architect, not challenged by the owner)

**The endpoint overrides of a command with a minimum stage** (the R69 line)
- Before step R69, `dispatch` built a client for every command with a minimum stage (`calendar sync`, `data ingest`, `universe verify`, `doctor`, `capture`, `run`). The order was: stage, keys, `PT_ALPACA_TRADING_URL` and `PT_ALPACA_DATA_URL`, then the command module with its config and its store.
- Step R69 replaced that client by a key load. The overrides are now checked inside `build_client`, which each command module calls after its config load and, in four modules, after its store.
- As built at `3179fda`, with one override naming a host that is not loopback: `calendar sync`, `data ingest` and `universe verify` create the directory and the database of the store, then exit 1 with `endpoint not allowed: <url>`. `run` takes the run lock and opens the store first. `doctor` and `capture` report it after the config load. A config file that does not exist is reported, not the override.
- The order before step R69 is restored: stage, keys, overrides, command module. No row of `architecture.md` 6.4 allowed the move, and Q2 allows no change to a command.
- One new function `wiring::endpoints()` holds the two variable reads and the call of `Endpoints::with_overrides`. `dispatch` calls it after `load_keys`; `build_client` calls it in place of its own copy. `main.rs` still holds no `build_client` and no `load_config`: the test of step R69 passes unedited.
- `cancel-open`, `flatten` and `backtest run` with the account capital have no minimum stage. They built their client after their own setup before step R69 and do so now. They are unchanged and not part of the fix.
- An override that is not UTF-8 is read as unset, as built. It is not tested and not changed.
- Not chosen: pinning the order as built. Not chosen: moving `build_client` above `open_store` in each command function; four call sites, and the config would still come first.
- New chain `cli-endpoint-order`: After `skeleton`, `cli-wiring`. One step, R76.

**The cron example** (the two R73 lines)
- The schedule line becomes `cd /home/you/paper-trader && mkdir -p var && /usr/local/bin/trader run --if-due >> var/run.log 2>&1`. The log path is relative to the directory the line changes into.
- As built, the shell opens `/home/you/paper-trader/var/run.log` before it starts `trader`. When `var/` is missing the open fails and `trader` is not started.
- The header names where `trader` reads the keys and the webhook: the keys from the file that `PT_SECRETS_FILE` names, which `trader` reads itself; the webhook from the owner file. The sentence "a file you source yourself" goes.
- The launchd example redirects to no path under `var/` and holds no such sentence. It is unchanged.
- The tests of R-593 and of old 400 in `crates/cli/tests/deploy_files.rs` pass unedited. The new tests are in a new file.
- The test of the schedule line runs the command with `/bin/sh -c` in a scratch directory, with `echo` in place of `trader`. It is Unix only.
- New chain `cli-deploy-cron`: After `skeleton`, `cli-wiring`. Two steps, R77 and R78.

**The comments of `check_orders`** (the two J10 lines)
- `crates/risk/src/pretrade.rs:79`: the comment says every quantity is at least 1. An order of quantity 0 reaches `step` (`crates/risk/tests/overflow.rs`, `zero_quantity_order_on_an_overweight_long_is_not_reducing`). The comparison becomes `after.unsigned_abs() < before.unsigned_abs()` and the comment states that a quantity of 0 leaves the size equal and is not reducing.
- With `<=` in place of `<`, that test fails: the order of quantity 0 on +1500 A is found reducing and is approved. Read from the code, not run.
- `crates/risk/src/pretrade.rs:36`: the doc comment says each order sees the position left by the approved orders. The first walk uses the position left by every earlier order that passed the first three checks, an order later rejected `Gross` included (AF-33). The doc comment takes that wording.
- No behaviour changes. Every test under `crates/risk/tests` and `crates/validate/tests/prop_risk.rs` pass unedited.
- Neither step has a test file. The Proof holds text checks of the file and `cargo test -p pt-risk`, as for step W13.
- New chain `risk-comments`: After `skeleton`, `risk-rejected-order`. Two steps, J11 and J12.

**The comment of the decimal generator** (the V19 line)
- `crates/validate/tests/prop_core.rs:12` says the 96-bit cap applies at 12 places. It applies at 11 and 12 places: 10^29 and 10^30 both exceed 2^96 - 1, about 7.9 * 10^28. R-611 already states both bounds.
- Only the doc comment changes. The generator and every test of the file are not edited.
- New chain `properties-comment`: After `skeleton`, `properties-money`. One step, V27, with no test file.

**Gaps the built tests already close.** Each requirement cell is reworded to the built test. No new step.
- V22 / R-614 clause (f): a final position beyond the 96-bit mantissa of a `Decimal` fails the clause, as a product that overflows does.
- V23 / R-615, inputs: 61 weekday sessions from 2024-01-01, of which `simulate` runs the last 60; initial capital 100000; `max_order_notional` 10^15, `max_weight` 1, `max_gross` 10, `daily_loss_limit` 1, `max_drawdown` 1; volume 1,000,000; `high` the larger and `low` the smaller of open and close.
- V23 / R-615, trade dates: two different sessions among the 60 simulated ones. The vector calculator does not trade on its first date. A case with a rejected order is skipped and not counted. At least one of the 256 cases is compared.
- V24 / R-616: an equity series has 1 to 100 values in [0.01, 1e6]. An `Err` of `pbo_cscv`, whatever its variant, passes. At least one of the 256 cases is `Ok`.
- V25 / R-617: 300 weekday sessions from 2023-01-02, numbered from 0; `asof` is the session numbered 281 to 299; closes in [50, 150); `lookback_months` [1, 3]; `com_days` 60, `annualization` 261, `min_obs` 20, `max_obs` 250. "Equal" is the same keys and bit-equal values.

**Structure of the revision.**
- No landed chain gets a new step or a changed step row. `owner-capture`, `contract-fixtures` and `contract-mock` keep their rows and their After columns.
- Source changes: `crates/cli/src/wiring.rs` and `crates/cli/src/main.rs` (R76); `crates/risk/src/pretrade.rs` (J11, J12; no behaviour changes); `deploy/cron.example` (R77, R78); one doc comment of `crates/validate/tests/prop_core.rs` (V27).
- Observable changes: `architecture.md` 6.4 row 24 (the cron example). Step R76 restores the order of before step R69 and adds no row.
- `standards.md` and `guardrails.md` do not change: the revision adds no rule with `lint` or `archtest` enforcement, no non-functional requirement and no `CLAUDE.md` invariant. `wiring::endpoints` takes no parameter (ST-13) and has two callers (ST-15).
- New IDs: R-664 to R-669, D-117 to D-121, AF-35 to AF-38, R76, R77, R78, J11, J12, V27.

**Seen while reading, outside the 11 lines, not changed**
- `trader run` with a `run.db_path` whose directory is missing exits 1 with `invalid live input: cannot open run lock: No such file or directory`: the run lock is taken before `open_store` creates the directory. With the schedule line of step R77, `var/` exists before `trader` starts.

**Trials** (the binary `target/debug/trader` of `main`, built after the last source change; fake keys, a scratch directory, `PT_ALPACA_TRADING_URL=http://127.0.0.1.invalid:9`; no request was sent)
- `calendar sync`, `data ingest`, `universe verify`: exit 1, `endpoint not allowed: http://127.0.0.1.invalid:9`, and the missing directory of `run.db_path` exists afterwards.
- `doctor`, `capture --out cap`: exit 1 with the same message; nothing created.
- `run`, `run --if-due` with the missing directory: exit 1 with `invalid live input: cannot open run lock: No such file or directory (os error 2)`.
- `PT_ALPACA_TRADING_URL` set to the empty string, `doctor`: exit 1, `endpoint not allowed: ` with nothing after the space.
- No keys: exit 1, the message starts `API keys are missing`. Stage `backtest`: exit 4. A config file that does not exist: exit 1, the message starts `config `, not `endpoint`.
- The fix of step R76, the `<=` variant of step J11 and the schedule line of step R77 were not run.
