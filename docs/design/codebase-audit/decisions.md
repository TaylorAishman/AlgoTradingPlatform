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
