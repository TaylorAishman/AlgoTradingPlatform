# codebase-audit: architecture

Stage 3 of the design. Extends `docs/design/paper-trader/` ("old") and `docs/design/paper-trader-fixes/` ("fixes"). Anything not listed here is unchanged. Code state: `main` at `0708e82`.

## 1. Scope

Every confirmed finding of the source audit (section 4) is fixed or pinned in the crate that owns it. One read-only command, `trader capture`, stores the real Alpaca paper responses so that parsers and `pt-mock-alpaca` are tested against them. Property tests, fault injection, strict lints and T2 and T3 guardrails are added.

## 2. Sources

### 2.1 Digest items used

| Item | Determines |
| --- | --- |
| S1-R46 | Idempotent submission by client order id and recovery after a restart: AF-01, AF-05, R-567, R-568 |
| S1-R45 | The risk gate runs before any order leaves: AF-05, AF-06, AF-10 |
| S1-R47 | Append-only records as the only source of P&L: AF-07, AF-18 |
| S1-X13, S1-R65 | Stored data is never overwritten: ST-06 |
| S1-X10, S1-R55 | Decimal money and newtypes: ST-01, AF-10, AF-11 |
| S1-R56, S1-R57 | Injected clock, repeatable runs: ST-08, ST-09, ST-26, ST-27 |
| S1-X08, S1-X12 | Strategy code holds no broker or storage code: ST-08 |
| S1-R73 | Signals and orders must match exactly; a mismatch is a bug: AF-17 |
| S1-R75, S1-R04 | Paper against shadow daily returns is the pass condition: AF-09 |
| S1-R76 | Failure drills leave ledger and broker in agreement: R-567, R-569 |
| S1-R77 | Heartbeat with alerting: AF-04 |
| S1-R78 | A kill switch that flattens: AF-02, AF-05, AF-07 |
| S1-X15, S2-X07 | Credentials stay out of the repository: capture redaction (R-583), ST-25 |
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
| Not read | `config/.secrets.toml`, any `.env`, `var/` |

## 3. Constraints

- Store: one new migration, `0006`. A database at version 5 must open and keep every row.
- Unchanged: every formula of old 5.10; the decision JSON layout; client order id formats; the order of run phases; exit codes 0, 1, 2, 3, 4; `config_hash`; every registered trial hash; every existing command, flag, config key and output line except the rows of section 6.4.
- The twenty workspace packages stay (R-001).
- Dependencies: no crate new to the workspace at run time; `pt-data` gains the workspace dependency `serde_json` (step G26). One new dev-dependency, `proptest` 1 with `default-features = false, features = ["std"]` (MIT OR Apache-2.0), in `pt-validate` only, which also gains the dev-dependencies `pt-portfolio`, `pt-risk` and `pt-gate`. `proptest` is not in the local cargo cache: step V19 needs crates.io once.
- `Cargo.lock` changes only in step G26 and in the chains `properties-money` and `properties-system`, which come after it.
- Tests use fake keys, `pt-mock-alpaca` and loopback. No agent reads a secrets file, a `.env` file or `var/`.
- Pins of `decisions.md` stay: G-01 to G-04, G-26, G-27, G-50 to G-52, G-57 to G-59, G-61 to G-63, G-90, G-91, G-93.
- `docs/reference/`, `REVIEW.md`, earlier design documents: not edited. `.devteam/config` and `.github/workflows/`: edited only by the `guardrails` chain.

## 4. Findings

Order: order safety, money correctness, data integrity, broker contract, hygiene. "Fix" names the requirement.

| ID | Class | Where | What the code does | Consequence | Fix |
| --- | --- | --- | --- | --- | --- |
| AF-01 | order safety | `crates/live/src/rebalance.rs` `PlannedOrder`, `order_rows`, `stored_orders` | Drops `OrderIntent.leg`; every row gets leg 1 and id suffix `-1` | A position that changes sign plans two rows with one id; `insert_decision_with_orders` returns `Duplicate`; every run fails; no position can ever flip | R-557, R-558, R-559 |
| AF-02 | order safety | `crates/alpaca/src/http.rs` `HttpClient::new` | Builds the `ureq` agent with no timeout | A stalled connection blocks `trader run` for ever with the run lock held; later runs exit 3; `flatten` can block the same way | R-573, R-574 |
| AF-03 | order safety | `crates/live/src/rebalance.rs` readiness check | Checks the raw bar on the reference date only | A universe symbol with no adjusted close on the signal date becomes ineligible, gets weight 0 and a held position in it is closed without a warning (carried finding) | R-560 |
| AF-04 | order safety | `crates/live/src/rebalance.rs` (4 calls), `crates/live/src/settle.rs` (2 calls) | Writes `data_not_ready`, `late_rebalance_skipped`, `asset_missing`, `not_tradable`, `incomplete_fill`, `order_abandoned` with `Store::record_alert` | These six warnings are never logged, scrubbed or posted to the webhook | R-561, R-562, R-607 |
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
| A held symbol outside the universe fails with `MissingPrice` | Pin G-03 |
| Reconciliation can halt while the broker's activity feed lags its positions | Fails closed; the owner clears the halt (old D-21) |
| A cleared `daily_loss` or `drawdown` halt is set again by the next run while the breach persists | Unspecified; pinned by R-565 |
| `estimate_risk` makes a symbol with a shorter history than the shared window ineligible (`gap`) | Conservative; R-146 and R-448 unchanged |
| `orders_since` loses an order on an exact `submitted_at` tie at a page boundary | Accepted in fixes F-25 |
| The kill-switch commands take no run lock; SQLite waits 5 s for a writer | By design: the kill switch must work while a run is stuck |
| `trial_hash` writes `asset_class` with `Debug` | Registered hashes must stay valid |

## 5. Components

Letters are those of the old design. `Z` is guardrails.

| Prefix | Component | Kind | Change | Owned files touched |
| --- | --- | --- | --- | --- |
| W | Workspace, `pt-archtest` | effectful (reads the tree) | Policy scans that close the lint and timeout rules | `crates/archtest/tests/` |
| A | `pt-core` | pure | None; property tests only (in V) | none |
| B | `pt-calendar` | pure | None; property tests only (in V) | none |
| C | `pt-config` | pure, except `load` and `secrets` | Rate-limit bound; no `expect` | `crates/config/src/config.rs`, `crates/config/tests/` |
| D | `pt-store` | effectful | Migration 0006; two atomic writes | `crates/store/migrations/0006_order_events.sql`, `crates/store/src/{db,trading,ops}.rs`, `crates/store/tests/` |
| E | `pt-alpaca` | effectful | Timeout; one `percent_encode`; captured fixtures | `crates/alpaca/src/{http,data}.rs`, `crates/alpaca/tests/` |
| F | `pt-mock-alpaca` | effectful (test double) | Two fault hooks; conformance to captured responses | `crates/mock-alpaca/src/{server,state,routes}.rs`, `crates/mock-alpaca/tests/` |
| G | `pt-data` | effectful | `capture`; no `expect` | `crates/data/src/{capture,lib,quality}.rs`, `crates/data/Cargo.toml`, `Cargo.lock`, `crates/data/tests/` |
| H | `pt-strategy` | pure | One cast | `crates/strategy/src/vol.rs` |
| I | `pt-portfolio` | pure | None; property tests only (in V) | none |
| J | `pt-risk` | pure | Checked arithmetic | `crates/risk/src/pretrade.rs`, `crates/risk/tests/` |
| K | `pt-engine` | pure | `Book::apply`; explicit rounding | `crates/engine/src/{book,simulate,cost}.rs`, `crates/engine/tests/` |
| L | `pt-vector` | pure | None; property tests only (in V) | none |
| M | `pt-stats` | pure | Combination limit | `crates/stats/src/pbo.rs`, `crates/stats/tests/` |
| N | `pt-gate` | pure, except `load_owner_file` | Two id-prefix rules | `crates/gate/src/{gate,error}.rs`, `crates/gate/tests/` |
| O | `pt-live` | effectful | Legs; readiness; alerts; kill-switch intents; atomic flatten row; casts; dead variant | `crates/live/src/{rebalance,settle,submit,killswitch,first_order,cycle,error}.rs`, `crates/live/tests/` |
| P | `pt-shadow` | effectful | Off-ledger orders; atomic sign-off; replay errors | `crates/shadow/src/{daily,signoff,fidelity}.rs`, `crates/shadow/tests/` |
| Q | `pt-ops` | effectful | Gross exposure; `try_alert` | `crates/ops/src/{report,alert}.rs`, `crates/ops/tests/` |
| V | `pt-validate` | effectful | Periods per year; atomic record; all property tests | `crates/validate/src/runner.rs`, `crates/validate/Cargo.toml`, `crates/validate/tests/`, `Cargo.toml`, `Cargo.lock` |
| R | `pt-cli`, `deploy/` | effectful | `capture` command; wiring; strategy id check; clean-up; deploy examples | `crates/cli/src/`, `crates/cli/tests/`, `deploy/` |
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
    pub fn reply_next(&self, method: &str, path: &str, status: u16, body: &str);
    /// The `k`th request from now (counting from 1) is answered with `status` and a
    /// JSON message. It is recorded and changes no state. Other requests are normal.
    pub fn reject_nth(&self, k: u32, status: u16);
}

// pt-data, capture.rs (new module, `pub mod capture;` in lib.rs)
pub struct CaptureEntry { pub file: String, pub request: String, pub status: u16, pub records: Option<usize> }
pub fn redact(file: &str, body: &str, scrub: &[String]) -> String;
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
    /// Replaces `apply_fill`. On any error the book is unchanged.
    pub fn apply(&mut self, fill: &Fill) -> Result<(), EngineError>;
}

// pt-live, error.rs: `LiveError::FirstOrderExhausted` is removed.

// pt-validate, tests/common/prop.rs (test support, not library code)
pub fn runner() -> proptest::test_runner::TestRunner;   // 256 cases, fixed seed, no persistence
```

### 6.2 `trader capture`

| Item | Value |
| --- | --- |
| Command | `trader capture --out <dir>` |
| Minimum stage | `ingest`; below it exit 4 and no request |
| Needs | API keys, config |
| Requests | GET only, in this order: `/v2/account`, `/v2/clock`, `/v2/calendar?start=<today-30d>&end=<today>`, `/v2/assets/<first universe symbol>`, `/v2/positions`, `/v2/orders?status=all&direction=desc&limit=50`, `/v2/account/activities/FILL?direction=desc&page_size=50`, then on the data host `/v2/stocks/bars?symbols=<symbol>&timeframe=1Day&start=<today-14d>&end=<today-1d>&adjustment=<a>&feed=<f>&limit=10000&sort=asc` for (`sip`, `raw`), (`sip`, `all`), (`iex`, `raw`), (`iex`, `all`) |
| Files | `account.json`, `clock.json`, `calendar.json`, `asset.json`, `positions.json`, `orders.json`, `activities.json`, `bars_sip_raw.json`, `bars_sip_all.json`, `bars_iex_raw.json`, `bars_iex_all.json`, `MANIFEST.json` |
| File content | The response body after `redact`, for any status; empty for a transport failure |
| `MANIFEST.json` | `{"captured_on": "<today>", "entries": [{"file", "request", "status", "records"}]}`; `request` is path and query; `status` is the HTTP status, 0 for a transport failure; `records` is the array length, the bar count, 1 for an object, `null` when the status is not 200 |
| Redaction | In `account.json` the values of `id` and `account_number`; in every file the values of `account_id` and `account_number` at any depth; each becomes `"REDACTED"`. Every occurrence of a non-empty scrub string becomes `***`. |
| Write | Each file through a temporary file and a rename; `<dir>` is created |
| Standard output | One line per entry: `<file> <status> <records or ->` |
| Exit | 0 when the seven trading-host requests answered 200; otherwise 1. A bars status does not change the exit code. |

### 6.3 Behaviour of existing interfaces that callers can observe

| Interface | Observable today | Stays |
| --- | --- | --- |
| `trader` commands of old 5.8 and fixes 5.14 | Names, flags, standard output lines and their order, exit codes 0 to 4, JSON lines on standard error for `run` | Yes, except 6.4 |
| Client order ids | `pt-<strategy>-<yyyymmdd>-<symbol>-<leg>`, `dry-` prefix in dry-run mode, `pt-first-<yyyymmdd>-<symbol>[-rN]`, `pt-flatten-<yyyymmdd>-<symbol>[-rN]` | Yes |
| `status.json` | The sixteen top-level keys and nested keys of fixes 5.12 | Yes; one value changes (6.4 row 4) |
| Alerts | Codes and levels of fixes 5.10; one stored row per alert; webhook JSON keys `ts`, `level`, `code`, `message`, `run_id` | Yes; six codes gain delivery (6.4 row 3) |
| Halt reasons | Old 5.11 list | Yes |
| `Gate::authorize`, `authorize_kill_switch` | Error variants and the order of checks: stage, flat confirmation, first-order rules or allowlist, halt | Yes; one check is added in front (6.4 rows 9, 10) |
| `check_orders` | Order of checks `NoEquity`, `OrderNotional`, `WeightCap`, `Gross`; output order | Yes |
| Store schema | Versions 1 to 5; column names; text encodings | Yes; version becomes 6 |
| Timing | Rate-limit waits 15, 30, 45, 60 s; server-error waits 1, 2, 4, 8 s; first-order waits 1, 2, 4, 8, 16 s; webhook timeout 5 s | Yes |
| Defaults | Every config default of old 5.3 and fixes 5.2 | Yes |

### 6.4 Observable changes

Each row has a requirement sourced to the decision named.

| # | Change | Decision | Requirement |
| --- | --- | --- | --- |
| 1 | A sign-changing rebalance stores two rows, `-1` and `-2`, where it failed before | D-32 | R-557 |
| 2 | `rebalance` returns `DataNotReady` when a universe symbol or the risk-free symbol has no adjusted close on the signal date | D-36 | R-560 |
| 3 | Six warning codes are logged to standard error, scrubbed and posted to the webhook | D-37 | R-561 |
| 4 | `status.json` `gross_exposure` is the sum of absolute position values over equity | D-39 | R-606 |
| 5 | A request to Alpaca fails with `AlpacaError::Transport` after 30 s without a complete response | D-35 | R-573 |
| 6 | `run`, `report` and `signoff report` exit 1 when `strategy.id` is not `tsmom-v1` | D-44 | R-590 |
| 7 | Config load refuses `data.max_requests_per_minute = 0`; the client limits itself to the configured value | D-45 | R-589, R-594 |
| 8 | `pbo_cscv`, and so `trader validate pbo`, refuses more than 1,000,000 combinations | D-50 | R-602 |
| 9 | `Gate::authorize` returns `KillSwitchOnly` for a `pt-flatten-` id; `submit_planned` abandons such an intent | D-33 | R-553, R-563 |
| 10 | First-order authorisation returns `FirstOrderMismatch` for an id without the `pt-first-` prefix | D-34 | R-554 |
| 11 | A decision that cannot be replayed counts as one replay mismatch; the reports are written | D-48 | R-605 |
| 12 | The shadow comparison leaves out off-ledger orders | D-40 | R-603 |
| 13 | Backtest metrics annualise with `stats.periods_per_year` | D-43 | R-608 |
| 14 | `order_events` rejects `UPDATE` and `DELETE`; schema version 6 | D-49 | R-598 |
| 15 | `Book::apply_fill` is replaced by `Book::apply`; `LiveError::FirstOrderExhausted` is removed | D-42, D-59 | R-600, R-601, R-571 |
| 16 | `check_orders` rejects where it wrapped or panicked | D-41 | R-599 |
| 17 | The deploy examples set a working directory, `PT_CONFIG` and `PT_SECRETS_FILE` | D-60 | R-593 |
| 18 | New command `trader capture` | D-51 | R-588 |
| 19 | Six wall-clock tests run at T3, not in CHECK | D-56 | R-622 |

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
| D-48 | `fidelity` counts a replay error as a mismatch | Returning the error | A mismatch fails the sign-off; an error hides every report |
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

## 8. Testing

| Component | Level | Notes |
| --- | --- | --- |
| W, Z | Policy tests in `crates/archtest/tests` over the source tree | Each scan has a self-test with one passing and one failing sample |
| C, J, K, M, N | Integration tests on pure functions with literal inputs | `crates/<name>/tests/` |
| A, B, H, I, J, K, L, M, N | Property tests in `crates/validate/tests/prop_*.rs` through `common/prop.rs` | 256 cases, fixed seed |
| D | Integration tests on an in-memory store; the migration test builds a version-5 database from the first five files | `crates/store/tests/` |
| E | Integration tests against a loopback listener; captured-fixture tests after step E36 | `crates/alpaca/tests/` |
| F | Integration tests of the mock over loopback | `crates/mock-alpaca/tests/` |
| G | Integration tests with the mock and a temporary directory | `crates/data/tests/` |
| O | Integration tests with the live fixture (`crates/live/tests/common/mod.rs`): in-memory store, mock, fixed clock; fault sweeps with `reject_nth` and `reply_next` | `crates/live/tests/` |
| P, Q, V | Integration tests with an in-memory or temporary store; the alerter against a loopback listener | `crates/<name>/tests/` |
| R | End-to-end tests of the built `trader` binary with a scrubbed environment, a temporary store and the mock | `crates/cli/tests/` |

Full check:

| Tier | Runs |
| --- | --- |
| T0 | `cargo fmt --all --check`; Clippy on the changed crates; `cargo test -p <crate>` for each changed crate |
| T1 (CHECK) | `README.md` exists; no tracked PDF; `cargo fmt --all --check`; `cargo clippy --workspace --all-targets --locked -- -D warnings`; the strict Clippy pass on `--lib --bins`; `cargo test --workspace --locked`; `cargo build --workspace --locked` |
| T2 | T1; CHECK at every step commit; `cargo deny check`; `gitleaks detect`; `cargo llvm-cov` with the floor of R-619; `cargo mutants --in-diff` with the rule of R-620 |
| T3 | `cargo test --workspace --locked -- --ignored`; `cargo mutants --workspace` |
