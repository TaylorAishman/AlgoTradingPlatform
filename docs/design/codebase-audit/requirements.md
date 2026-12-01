# codebase-audit: requirements

Stage 4 of the design. Built from `architecture.md` ("Arch") and the reference digest. IDs start at R-552. One table per component. A requirement of an earlier design is written `old NNN` (old 303 is requirement 303 of `docs/design/paper-trader/requirements.md` or, from 403 on, of `docs/design/paper-trader-fixes/requirements.md`).

Reading an acceptance check:

- "The live fixture" is `LiveFixture` in `crates/live/tests/common/mod.rs`. "The mock" is `pt_mock_alpaca::server::MockAlpaca`. "The setup of old 303" and "the late setup of old 305" are those requirements' setups.
- "The hook" is an `Alerter` whose webhook is `<mock url>/hook`; the mock records the POST and answers 404, so the stored alert has `delivered == false`.
- "Blocked alerts" is a store after `execute_raw("CREATE TRIGGER block_alerts BEFORE INSERT ON alerts BEGIN SELECT RAISE(ABORT, 'blocked'); END")`.
- Decimal results are compared exactly. Floating-point results are compared within the stated tolerance, or 1e-9.
- A scan reads source text below the workspace root found from `CARGO_MANIFEST_DIR`.
- No test sleeps, asserts on elapsed time or reaches a host other than loopback, except the tests of R-622.

## W. Workspace and policy (`pt-archtest`)

| ID | Requirement | Source | Acceptance check |
| --- | --- | --- | --- |
| R-552 | Library and binary code must pass the strict lints of ST-10 and ST-12 with no crate-level exemption outside `pt-mock-alpaca`. | D-55; AF-25, AF-26 | A scan finds the text `#![allow(clippy::` in exactly one file under `crates/*/src`: `crates/mock-alpaca/src/lib.rs`, and there it names `expect_used` only. The scan's self-test accepts that one file and rejects a sample with the attribute in `crates/risk/src/lib.rs`. CHECK passes. |
| R-574 | Every HTTP agent built in library or binary code must set a total timeout. | ST-29; D-35 | A scan finds, for every `Agent::config_builder()` under `crates/*/src`, the text `.timeout_global(Some(` before the next `.build()`. It finds two builders: `crates/alpaca/src/http.rs` and `crates/ops/src/alert.rs`. Its self-test rejects a builder sample without the call. |

## C. `pt-config`

| ID | Requirement | Source | Acceptance check |
| --- | --- | --- | --- |
| R-594 | Config validation must refuse a request limit below 1. | D-45; S2-C27 | `parse` of a valid config with `[data] max_requests_per_minute = 0` returns `ConfigError::Invalid` whose text contains `data.max_requests_per_minute`. With 1, 180, 200 and 10000 it returns `Ok`. A config without the key has the value 180 and the `config_hash` it had before this design. |

## D. `pt-store`

| ID | Requirement | Source | Acceptance check |
| --- | --- | --- | --- |
| R-595 | `insert_order_off_ledger` must change nothing when the client order id is already stored. | D-38 | After `insert_order(&row)`, `insert_order_off_ledger(&row)` returns `StoreError::Duplicate`; `is_off_ledger(id)` is false; the order has one creation event. |
| R-596 | `insert_order_off_ledger` must store the order, its creation event and the off-ledger flag in one transaction. | D-38; S1-R47 | On an in-memory store, `insert_order_off_ledger(&row)` for an `Intent` row returns `Ok`; `order(id)` equals `row`; `is_off_ledger(id)` is true; `order_events` holds one row for the id with a NULL `from_state`. With a trigger that aborts every insert into `order_events`, the call returns `Err` and `order(id)` is `None`. |
| R-597 | `save_backtest_and_register` must store the run, its equity curve and its trial registration, or nothing. | D-46 | With family `tsmom-v1`, hash `h`, capital 50000, source `flag`, three equity points and a trial with Sharpe 0.1 and 2 observations: it returns an id; `backtest_equity(id)` equals the three points; `backtest_capital(id)` is `(50000, "flag")`; `backtest_family(id)` is `tsmom-v1`; `trials("tsmom-v1")` has one row with `runs == 1`. A second call with Sharpe 0.2 returns a new id and the trial has `runs == 2` and Sharpe 0.2. A call whose trial Sharpe is `f64::NAN` returns `Err`; `backtest_family(id + 2)` is `NotFound`, and the trial still has `runs == 2`. |
| R-598 | Migration 0006 must make `order_events` append-only and keep every existing row. | D-49; S1-R47, S1-X13, S1-R65 | A database built from migration files 0001 to 0005 holding one order with two events opens with `schema_version() == 6` and the same order and events. `execute_raw("UPDATE order_events SET to_state = 'x'")` and `execute_raw("DELETE FROM order_events")` return `Err`. `insert_order` and `set_order_state` still succeed and add one event each. A new database has version 6. |

## E. `pt-alpaca`

| ID | Requirement | Source | Acceptance check |
| --- | --- | --- | --- |
| R-572 | The crate must hold one definition of `percent_encode`. | D-59; AF-22 | A scan finds `fn percent_encode` in exactly one file under `crates/alpaca/src`: `orders_read.rs`. `crates/alpaca/tests/bars_pagination.rs` still passes: a page token `a b/c` is sent as `a%20b%2Fc`. |
| R-573 | A request that gets no complete response within the client's timeout must fail with a transport error. | D-35; S1-R78 | With a loopback listener that accepts a connection and never answers, and a client from `HttpClient::with_timeout(.., Duration::from_millis(200))`: `get_trading("/v2/clock")` returns `Err(AlpacaError::Transport(_))`; `cancel_order(http, "x")` returns `Err(AlpacaError::Transport(_))`; the listener saw one connection for each call (no retry). `REQUEST_TIMEOUT == Duration::from_secs(30)`. |
| R-575 | Each parser must accept the captured response of its endpoint. | D-52; S2-R01, S2-I02, S2-I04 | For each file in `crates/alpaca/tests/fixtures/captured/` whose `MANIFEST.json` status is 200, served by a loopback listener: `account` returns `Ok` with `cash` equal to the decimal of the captured `cash` string; `clock` returns `Ok`; `calendar` returns a non-empty, strictly ascending list; `asset` returns `Some` with the captured `symbol`; `positions`, `orders_since` and `fill_activities` return `Ok` with as many records as the manifest's `records`; `daily_bars` returns as many bars as the manifest's `records` for each bars file. |
| R-576 | A captured file with at least one record must replace the hand-written fixture of its endpoint. | D-52; `decisions.md` Q4 | For each endpoint among account, clock, calendar, asset, bars, orders, positions, activities whose manifest `records` is at least 1: no test under `crates/alpaca/tests` includes the hand-written file of that endpoint, the hand-written file is deleted, and the tests that included it include the captured file. An endpoint whose `records` is 0 keeps its hand-written file, and a test asserts that its captured body parses to an empty list. |
| R-577 | The captured bars responses must settle how each feed answers. | `decisions.md` Q5; S2-R16, S2-R17, S2-C23, S2-I03, S2-R30, S1-R66, S1-C31, S2-C22 | For each of the four bars files: with status 200, every bar's time passes the midnight-New-York rule of old 91 and `check_bar` semantics hold (`low <= open, close <= high`, all above 0); with status 403, `daily_bars` against a listener that replays the file with 403 returns `FeedNotPermitted` whose message equals the captured body's `message`. A test fails when no bars file has status 200. |

## F. `pt-mock-alpaca`

| ID | Requirement | Source | Acceptance check |
| --- | --- | --- | --- |
| R-578 | `reply_next` must answer one matching request with the given status and body and change nothing else. | D-51; S1-R76 | After `seed_account("100000")` and `reply_next("GET", "/v2/account", 200, "{")`: the first `GET /v2/account` has status 200 and body `{`; the second has the seeded account; both are in `requests()`. A `GET /v2/clock` between them is answered normally and does not use up the hook. |
| R-579 | `reject_nth` must answer exactly the `k`th request from now with the given status. | S1-R76 | After `reject_nth(3, 400)`: requests 1, 2 and 4 are answered normally, request 3 has status 400 and a JSON body with a `message`. A rejected `POST /v2/orders` leaves the mock without that order. `reject_nth(0, 400)` rejects nothing. |
| R-580 | The mock's account, clock, calendar, asset and bars responses must use only keys and types the real responses have. | D-53; `decisions.md` Q4 | For each of these endpoints with captured status 200: every key of the mock's response object (for calendar and bars, of its first element) exists in the captured object with the same JSON type (string, number, boolean, null, array or object). The test fails when the captured file of account, clock or asset is missing or not 200. |
| R-581 | The mock's order, position and fill responses must use only keys and types the real responses have, wherever a real record was captured. | D-53; D-52 | For orders, positions and activities with captured `records` at least 1: the same key and type check against the first captured record. With `records` 0 the check for that endpoint asserts only that the captured body is `[]`. |

## G. `pt-data`

| ID | Requirement | Source | Acceptance check |
| --- | --- | --- | --- |
| R-582 | `capture` must store the account response and a manifest. | D-51; `decisions.md` Q4; S2-I02, S2-I09 | With the mock seeded with cash 100000 and a temporary directory `d`: `capture(http, cfg, d, &[], 2024-03-01)` returns an entry (`account.json`, `/v2/account`, 200, `Some(1)`); `d/account.json` parses as JSON with `cash == "100000"`; `d/MANIFEST.json` has `captured_on == "2024-03-01"` and an entry with those four values. |
| R-583 | `redact` must remove the account identifiers and every scrub string. | D-51; S1-X15, S2-X07 | `redact("account.json", r#"{"id":"abc","account_number":"PA123","cash":"1"}"#, &[])` parses to `id == "REDACTED"`, `account_number == "REDACTED"`, `cash == "1"`. `redact("orders.json", r#"[{"id":"o1","account_id":"abc","nested":{"account_number":"PA1"}}]"#, &[])` keeps `id == "o1"` and has both other values `"REDACTED"`. `redact("clock.json", "key FAKEKEY and FAKESECRET", &["FAKEKEY".into(), "FAKESECRET".into()])` is `key *** and ***`. No file written by `capture` with scrub strings `FAKEKEY` and `FAKESECRET` contains either. |
| R-584 | `capture` must store every endpoint of Arch 6.2 with both feeds and both adjustments. | D-51; S2-I04, S2-I05, S2-I06, S2-R16, S2-I03, S2-R30 | With the mock seeded with sessions, the asset SPY, a position, one order, one fill, and raw and `all` bars for feed `sip`, and `deny_feed("iex")`: `capture` returns eleven entries in the order of Arch 6.2; the mock recorded exactly those eleven requests with the paths and queries of Arch 6.2 for `today == 2024-03-01` and first universe symbol SPY; `bars_sip_raw.json` and `bars_sip_all.json` have status 200 and `records` equal to the seeded bar count; `bars_iex_raw.json` and `bars_iex_all.json` have status 403 and `records == None`; `orders.json`, `positions.json` and `activities.json` have `records == Some(1)`. `MANIFEST.json` lists the eleven entries. |
| R-585 | A failed request must be recorded and must not stop the capture. | D-51 | With `reply_next("GET", "/v2/clock", 500, "{\"message\":\"x\"}")` repeated five times: the `clock.json` entry has status 500 and `records == None`, and the ten other files are written. With the mock stopped before the call, every entry has status 0 and every file is empty. |
| R-586 | `capture` must send only GET requests. | `decisions.md` Q4; S2-I05 | After the capture of R-584 every `Recorded.method` of the mock is `GET`. |
| R-587 | `capture` must replace earlier files atomically. | D-51 | After two captures into one directory with different seeded cash, the directory holds exactly the eleven files and `MANIFEST.json` (no temporary file), and `account.json` has the second cash. An `out_dir` that does not exist is created. An `out_dir` that is a file returns `DataError::Invalid` and writes nothing. |

## J. `pt-risk`

| ID | Requirement | Source | Acceptance check |
| --- | --- | --- | --- |
| R-599 | `check_orders` must reject, never wrap or panic, where its arithmetic overflows. | D-41; S1-R45, S1-X10 | With equity 100000 and `max_order_notional` 10^27: an order of 9223372036854775808 shares at price 0.0001 is rejected `WeightCap`. With a held position of `i64::MAX` shares and a buy of 1 at price 0.0001 it is rejected `WeightCap`. An order of 2 shares at price `Decimal::MAX` is rejected `OrderNotional`. With held positions of 2 symbols each valued above half of `Decimal::MAX` and one reducing order, every order that passed the first three checks is rejected `Gross`. No call panics. Every existing test under `crates/risk/tests` passes unchanged. |

## K. `pt-engine`

| ID | Requirement | Source | Acceptance check |
| --- | --- | --- | --- |
| R-600 | `Book::apply` must apply a fill or leave the book unchanged and return an error. | D-42; S1-X10 | From cash 10000: a buy of 10 at 100 with cost 1 gives cash 8999 and position +10; a sell of 10 at 110 with cost 1 gives cash 10098 and no position entry. A fill of 9223372036854775808 shares returns `EngineError::Invalid` and the book equals its value before. With a position of `i64::MAX` a buy of 1 returns `EngineError::Invalid` and the book is unchanged. With cash `Decimal::MIN` a buy of 1 at 1 returns `EngineError::Invalid` and the book is unchanged. |
| R-601 | `Book::apply_fill` must not exist, and the simulations must use `Book::apply`. | D-42, D-59; AF-11 | A scan finds no `apply_fill` under `crates/`. The worked example of old 199 and old 200 (equity 100000, 101000, 101802 at zero cost; 100000, 100922.60, 101628.2602 with costs) and the shadow tests of old 333, old 334 and old 520 are unchanged. |
| R-610 | Decimal rounding in the engine must name its mode. | ST-02; AF-28 | A scan finds no `.round_dp(` under `crates/engine/src`. The cost values of old 190 and old 460 are unchanged. |

## M. `pt-stats`

| ID | Requirement | Source | Acceptance check |
| --- | --- | --- | --- |
| R-602 | `pbo_cscv` must refuse more than 1,000,000 combinations before it allocates. | D-50 | `pbo_cscv(m, 24)` for a 48 by 2 matrix of finite values returns `StatsError::OutOfDomain` whose text contains `2704156`. `pbo_cscv(m, 64)` for a 128 by 2 matrix returns `OutOfDomain`. The 12 by 4 matrix of old 240 with 4 partitions and the 16-partition count 12870 of old 244 are unchanged. |

## N. `pt-gate`

| ID | Requirement | Source | Acceptance check |
| --- | --- | --- | --- |
| R-553 | `Gate::authorize` must refuse a kill-switch order id in every stage. | D-33; S1-R45, S1-R78 | Stage `Paper`, flat confirmed, strategy allowlisted: an order with id `pt-flatten-20240301-SPY`, sell 10, returns `Err(GateError::KillSwitchOnly)`, also with `halted` and `risk_reducing` both true. Stage `FirstOrder` with an approval equal to the order's symbol, side, quantity and day and `is_first_order` true: the same id returns `KillSwitchOnly`. Stage `DryRun`: `StageForbids` (the stage check stays first). Stage `Paper` without flat confirmation: `FlatNotConfirmed`. Id `pt-tsmom-v1-20240229-SPY-1` in stage `Paper`: `Ok`. `authorize_kill_switch` for the `pt-flatten-` id and a position of +10: `Ok` (unchanged). |
| R-554 | First-order authorisation must require a first-order id. | D-34; S1-R45 | Stage `FirstOrder`, flat confirmed, approval SPY buy 1 valid on 2024-03-01, context today 2024-03-01, `is_first_order` true: id `pt-tsmom-v1-20240229-SPY-1` returns `Err(FirstOrderMismatch)`; ids `pt-first-20240301-SPY` and `pt-first-20240301-SPY-r1` return `Ok`; id `PT-FIRST-20240301-SPY` returns `FirstOrderMismatch`. |
| R-555 | For any input, the gate must issue a permit only inside its rules. | D-61; S1-R45 | Property, 256 cases over stage, owner file, order and context: (a) in `Backtest`, `Ingest` and `DryRun`, `authorize` is `Err`; (b) `authorize` is `Err` whenever `account_flat_confirmed_on` is `None`; (c) `authorize` is `Err` for every id that starts with `pt-flatten-`; (d) when `authorize_kill_switch(order, pos)` is `Ok`, the id starts with `pt-flatten-`, `1 <= qty <= |pos|`, and the side is `sell` for `pos > 0` and `buy` for `pos < 0`; (e) a permit matches the order it was issued for and no order that differs in one field. |

## O. `pt-live`

| ID | Requirement | Source | Acceptance check |
| --- | --- | --- | --- |
| R-556 | A position that changes sign must be traded as close, then open, through a whole run. | D-32; S1-R46 | In the setup of R-557 with the mock holding +5 TLT: `submit_planned` posts `pt-tsmom-v1-20240229-TLT-1` and not `-2`; after `mock.fill` of leg 1 in full and `settle` (`legs_released == 1`), `submit_planned` posts `pt-tsmom-v1-20240229-TLT-2`; the mock holds each id once. |
| R-557 | `rebalance` must store each planned order with its leg. | D-32; AF-01 | In the setup of old 303 with the paper ledger also holding +5 TLT (a fill dated 2024-02-28) and a paper snapshot for 2024-02-29: `rebalance` returns `Recorded`; the store has `Intent` rows `pt-tsmom-v1-20240229-TLT-1` (sell 5, leg 1) and `pt-tsmom-v1-20240229-TLT-2` (sell, leg 2, quantity equal to the absolute `target` of TLT in `outputs_json`), both with the decision's id; the SPY row is `pt-tsmom-v1-20240229-SPY-1` with leg 1. A second `rebalance` returns `NotDue` and adds no row. |
| R-558 | A dry-run rebalance must store each planned order with its leg. | D-32; pin G-51 | Stage `DryRun`, same ledger as R-557: the rows are `dry-pt-tsmom-v1-20240229-TLT-1` (leg 1) and `dry-pt-tsmom-v1-20240229-TLT-2` (leg 2), both in state `DryRun`. |
| R-559 | Completing the orders of a stored decision must reproduce their legs. | D-32; S1-R46 | With the decision of R-557 stored and only its `-1` rows present, `rebalance` returns `NotDue` and the `-2` row exists with leg 2. With a stored decision whose `outputs_json` order has no `leg`, `rebalance` returns `LiveError::Invalid` and writes no order. |
| R-560 | No rebalance may be decided when an adjusted close of the signal date is missing. | D-36; `decisions.md` "Known carried findings" | In the setup of old 303 with TLT's `all` bar for 2024-02-29 absent and its raw bar present: `rebalance` returns `DataNotReady`; one alert `data_not_ready` whose message is `no adjusted close for TLT on 2024-02-29`; no decision and no order. The same with BIL's `all` bar absent (message names BIL). In the late setup of old 305 with TLT's `all` bar for 2024-02-29 absent: `DataNotReady`, no `skipped_late` row. With every bar present the outcomes of old 303, old 304 and old 512 are unchanged. |
| R-561 | Every warning of `settle` and `rebalance` must be logged, stored and posted. | D-37; S1-R77 | With the hook, each of these cases records exactly one `POST /hook` whose body has `level == "warn"` and the code, and one stored alert with that code: `data_not_ready` (old 304), `late_rebalance_skipped` (old 305), `asset_missing` (old 507), `not_tradable` (old 308), `incomplete_fill` (old 480), `order_abandoned` for a leg 2 (old 293). Without a webhook each case stores the same alert with `delivered == false` (unchanged). The repeat rules of old 480 and old 507 hold: no second POST on a second call. |
| R-562 | A warning that cannot be stored must stop the state change it announces. | D-37; pin G-79 | With blocked alerts and a `Submitted` order to buy 10 SPY, after `mock.fill` of 4 and `mock.expire`: `settle` returns `Err` and the order row is still `Submitted` with `filled_qty` as before the call. With blocked alerts in the late setup of old 305: `rebalance` returns `Err` and no decision row exists. |
| R-563 | The daily cycle must never send a kill-switch order. | D-33; S1-R78 | Live fixture, stage `Paper`, clock before the open of 2024-03-01, `Intent` rows `pt-flatten-20240301-SPY` (sell 10, trade date 2024-03-01) and `pt-tsmom-v1-20240229-TLT-1` (sell 10): `submit_planned` returns `abandoned == 1` and `submitted == 1`; the flatten row is `Abandoned`; one `order_abandoned` warning names it; the mock recorded one POST, for the TLT id. The same flatten row in stage `FirstOrder` with an approval for SPY sell 10 on 2024-03-01 is `Abandoned` and no POST is recorded. `flatten` itself still sends a `pt-flatten-` `Intent` row it finds (old 489 unchanged). |
| R-564 | A flatten order stored while the paper ledger is empty must be off-ledger from the moment its row exists. | D-38; AF-07 | A scan finds no `mark_off_ledger` in `crates/live/src/killswitch.rs`. With an empty ledger and a mock position of +10 SPY, after `flatten` the row `pt-flatten-<yyyymmdd>-SPY` has `is_off_ledger == true` (old 490 unchanged); with a non-empty ledger it is false. |
| R-565 | A cleared equity halt must be set again while the breach persists. | D-58 | With paper snapshots 100000 then 96900: `check_halts` sets `daily_loss`; after `clear_halt` of it, `check_halts` returns `Some(DailyLoss)` again, the store has one active `daily_loss` halt and two `halt_set` alerts. After a further snapshot of 96900, `check_halts` returns `None`. |
| R-566 | A second run with nothing new must change nothing. | S1-R46; old D-02 | Live fixture, stage `Paper`, the rebalance day of old 303: the first `run_cycle` is `Ok` and the mock holds two orders. A second `run_cycle` is `Ok`; the mock recorded no further POST; the numbers of decisions, orders, fills, paper ledger entries and alerts are those after the first run. |
| R-567 | A run that fails at any request must be completed by the next run without a duplicate order. | S1-R76, S1-R46; S2-C20, S2-R18 | Let `n` be the number of requests a clean `run_cycle` makes in the setup of R-566. For every `k` from 1 to `n`: on a fresh fixture, `reject_nth(k, 400)`, one `run_cycle`, then a second `run_cycle`. After the second run: the order rows (id, state, quantity) equal those of a clean single run; `orders_since(http, epoch)` at the mock returns each client order id once and two orders in total; the paper ledger equals that of the clean run. For every `k` at which the first run left an order at the mock, the case is repeated with `mock.fill` of 4 shares of that order between the two runs; after the second run the paper ledger holds exactly one fill entry of 4 shares for it and the mock still holds each client order id once. |
| R-568 | An order the broker kept while answering with an error must be adopted, not sent again. | S1-R46, S1-R76 | In the setup of R-566 with `reject_but_keep_next_order(500)`: the first `run_cycle` is `Failed` and the row of the first order is `Intent`; the second `run_cycle` is `Ok`, that row is `Submitted` with the mock's order id, and the mock holds that client order id once. |
| R-569 | A malformed or hostile broker response must fail the run without an order or a ledger entry. | S1-R76; `decisions.md` "Adversarial method" | In the setup of R-566, for each case one `reply_next` with status 200 before `run_cycle`: body `{` on each of `/v2/clock`, `/v2/calendar`, `/v2/stocks/bars`, `/v2/assets/`, `/v2/positions`, `/v2/orders`, `/v2/account`; account `cash` of `"NaN"`, `"1e400"` and `""`; a position `qty` of `"1.5"` and of `"9223372036854775808"`; a bar close of `-1` and a bar volume of `1e30`. And, with one `Submitted` order: a fill `price` of `"NaN"` and a fill `qty` of `"-1"` on `/v2/account/activities/FILL`. Each run has status `Failed`, one critical alert, no POST after the reply, and the numbers of fills and ledger entries it had before. |
| R-570 | `pt-live` must classify a broker reject only through `AlpacaError::is_order_reject`. | D-59; fixes F-05 | A scan finds no `403` and no `422` under `crates/live/src` except in comments, and finds `is_order_reject` in `submit.rs` and `killswitch.rs`. old 286 and old 489 are unchanged: a 422 marks the order `Rejected`; a 401 fails the call and leaves the row `Intent`. |
| R-571 | `LiveError::FirstOrderExhausted` must not exist. | D-59; AF-23 | A scan finds no `FirstOrderExhausted` under `crates/`. old 497 is unchanged: after six rejected attempts the run is `Failed` with one `first_order_exhausted` alert. |

## P. `pt-shadow`

| ID | Requirement | Source | Acceptance check |
| --- | --- | --- | --- |
| R-603 | The shadow comparison must leave out off-ledger orders. | D-40; S1-R75, S1-R04 | With an opening balance of 100000 dated 2024-02-29, paper snapshots of 100000 for 2024-02-29 and 2024-03-01, raw SPY bars for both dates (open 141, close 143 on 2024-03-01) and an off-ledger order `pt-flatten-20240301-SPY` (sell 10, `Filled`, trade date 2024-03-01): `shadow_day(2024-03-01)` has `shadow_return == 0` and `diff == 0`. With the same order stored on-ledger, `shadow_return` is not 0. |
| R-604 | The sign-off report must replace the earlier one atomically. | D-47 | After two `write_signoff` calls with different verdicts the directory holds exactly `signoff.md`, with the second verdict. A directory that does not exist returns `ShadowError::Io` (unchanged). |
| R-605 | A decision that cannot be replayed must count as a replay mismatch. | D-48; S1-R73 | With one `planned` paper decision whose `inputs_json` is `{}`: `fidelity` returns `Ok` with `replay_mismatches == 1` and `late_rebalances == 0`. With one decision whose replay returns `MissingRiskFree` (the risk-free bars deleted from a copy of the store): `replay_mismatches == 1`. With both: 2. A store with only replayable decisions gives the counts it gave before. |

## Q. `pt-ops`

| ID | Requirement | Source | Acceptance check |
| --- | --- | --- | --- |
| R-606 | `gross_exposure` must be the sum of absolute position values over equity. | D-39; pin G-50 | For a store with +10 SPY at close 143 and -5 TLT at close 90 and a snapshot with positions value 980 and equity 100980: `gross_exposure` is 1880 / 100980 within 1e-9. For the long-only store of old 357 it is 1430 / 100020. With a held symbol that has no stored raw bar it is `null`. With equity 0 it is `null`. With no snapshot it is `null`. |
| R-607 | `Alerter::try_alert` must report a failed store write after logging and posting. | D-37; S1-R77 | With a loopback listener as the webhook and blocked alerts: `try_alert(.., Level::Warn, "x", "m", None, t)` returns `Err(OpsError::Store(_))` and the listener received one POST. Without a webhook on a normal store it returns `Ok(false)` and the alert is stored. `alert` with blocked alerts returns false and does not panic (old 352 unchanged). A message containing a scrub string is stored and posted with `***` (old 353). |

## V. `pt-validate`

| ID | Requirement | Source | Acceptance check |
| --- | --- | --- | --- |
| R-608 | Backtest metrics must annualise with `stats.periods_per_year`. | D-43; AF-12 | For the data set of old 370, two runs that differ only in `periods_per_year` (252 and 126): `metrics.sharpe` and `metrics.vol` of the second are those of the first times `sqrt(0.5)` within 1e-9; `metrics.turnover` of the second is half that of the first within 1e-9; `metrics.cagr` of the second is `(1 + cagr_first)^0.5 - 1` within 1e-9; the trial hash and the stored trial Sharpe are equal. With 252 every metric equals its value before this design. |
| R-609 | `run_and_record_with` must store the run and register the trial in one transaction. | D-46; AF-15 | A scan finds neither `register_trial(` nor `save_backtest_with_capital(` in `crates/validate/src/runner.rs`. old 365, old 366, old 369 and old 526 are unchanged: one run row, its capital and source, one trial with `runs == 1`, and `runs == 2` after a repeat. |
| R-618 | Property tests must run the same 256 cases on every run and write no file. | D-61; ST-27; S1-R56 | Two runners from `common::prop::runner()` each draw one `u64` and the two values are equal; the runner's case count is 256; its failure persistence is off. After `cargo test -p pt-validate` no `proptest-regressions` directory exists under `crates/`. |

Property requirements proven in `crates/validate/tests` (each 256 cases through `common::prop::runner()`):

| ID | Requirement | Source | Acceptance check |
| --- | --- | --- | --- |
| R-611 | `round6` and `Price` must keep their arithmetic laws for any value. (`pt-core`) | S1-X10, S1-R55 | For decimals `d` with magnitude up to 10^18 and up to 12 places: `round6(round6(d)) == round6(d)`; `|round6(d) - d| <= 0.0000005`; `round6(-d) == -round6(d)`. For `f64` `x` in [0.000001, 1e9]: `Price::from_f64_shortest(x)` is `Ok` and its value printed and parsed as `f64` equals `x`. For `x <= 0`, NaN and infinities it is `Err`. |
| R-612 | The calendar and the monthly schedule must be consistent for any session list. (`pt-calendar`) | S1-R56 | For any strictly ascending list of 2 to 400 dates: `prev_session(next_session(s)) == s` for every session with a successor; every `Rebalance` of `monthly_schedule` over the whole list has a `signal_date` whose next session is `trade_date` and lies in another calendar month; signal dates are strictly ascending; no month has two. |
| R-613 | Sizing must respect its caps and plan exactly the difference. (`pt-portfolio`) | S1-R45, S1-X10 | For 1 to 6 symbols, finite and non-finite signals and volatilities, a symmetric positive-diagonal covariance, `max_weight` in (0, 1], `max_gross` in (0, 1]: every weight has `|w| <= max_weight`; the sum of `|w|` is at most `max_gross` plus 0.000001 per symbol; a symbol outside `shortable` has `w >= 0`; a symbol with a non-finite input has `w == 0`. For any current and target positions within 10^9 shares: applying the orders of `plan_orders` in order to the current positions gives the target; no partial sum of one symbol's orders passes through zero to the other sign; orders are sorted leg 1 sells, leg 1 buys, leg 2 sells, leg 2 buys. |
| R-614 | The pre-trade checks must never approve past a limit and never lose an order. (`pt-risk`) | S1-R45 | For any orders (quantity over the whole `u64` range), positions (whole `i64` range), prices up to 10^12, equity from -10^9 to 10^12 and limits in their config ranges: the call returns; approved plus rejected is the input as a multiset and each keeps its input order; with equity at most 0 every order is rejected `NoEquity`; every approved order has notional at most `max_order_notional`; after the approved orders, every position an approved non-reducing order touched has `|price * qty| <= max_weight * equity`. |
| R-615 | The engine and the vector calculator must agree on any weight schedule. (`pt-engine`, `pt-vector`) | S1-R75; old D-12 | For 3 symbols, 60 sessions, opens and closes in [1, 500] with 2 places, 2 trade dates and weights in [-0.3, 0.3] with 6 places: whenever `simulate` rejects no order, `vector_equity` equals its equity on every session exactly at zero cost, and within 0.01 with `spread_bps` 5, `fee_bps` 1, `borrow_bps_annual` 50 and `impact_coeff` 0. |
| R-616 | The statistics must stay inside their ranges. (`pt-stats`) | old 5.10.6, 5.10.7 | For finite `x` in [-8, 8]: `0 <= norm_cdf(x) <= 1`, `norm_cdf` is non-decreasing, and for `|x| <= 5`, `|norm_inv_cdf(norm_cdf(x)) - x| <= 1e-6`. For a matrix of 16 to 64 rows and 2 to 5 columns of finite values in [-0.1, 0.1] with 4 partitions: `pbo_cscv` is `Ok` with `0 <= pbo <= 1` and 6 logits, or `Err`. For positive equity series: `0 <= max_drawdown <= 1`. |
| R-617 | Signals and volatility weights must not depend on later data. (`pt-strategy`) | S1-R56; old 5.10.1 | For `n` in 1 to 600 and `com` in [1, 120]: `ewma_weights(n, com)` sums to 1 within 1e-12 and is non-increasing. For a 3-symbol, 300-session series and any `asof` after session 280: changing every close after `asof` leaves `Tsmom::signals` and `estimate_risk` at `asof` equal. |

## R. `pt-cli` and `deploy/`

| ID | Requirement | Source | Acceptance check |
| --- | --- | --- | --- |
| R-588 | `trader capture --out <dir>` must write the capture for an owner at stage `ingest` or later. | D-51; `decisions.md` Q4; S2-R22 | Binary with fake keys, the mock seeded as in R-584 and stage `ingest`: exit 0; standard output has eleven lines `<file> <status> <records or ->` in the order of Arch 6.2, among them `account.json 200 1` and `bars_iex_raw.json 403 -`; the directory holds the eleven files and `MANIFEST.json`; no file and no output line contains either fake key. Stage `backtest`: exit 4 and the mock recorded no request. Without keys: exit 1 and no request. With `reply_next("GET", "/v2/positions", 500, ..)` repeated five times: exit 1 and `positions.json 500 -` is printed. Without `--out`: clap's usage error, exit 2. |
| R-589 | The client must limit itself to `data.max_requests_per_minute`. | D-45; S2-C27 | A scan of `crates/cli/src/wiring.rs` finds `max_requests_per_minute` in the body of `build_client` or its caller and no `REQUESTS_PER_MINUTE`. `trader data ingest` with `max_requests_per_minute = 0` exits 1 with an error naming the key and the mock recorded no request. With the default config every end-to-end test of `crates/cli/tests` passes unchanged. |
| R-590 | `run`, `report` and `signoff report` must refuse a config whose `strategy.id` is not the running strategy's id. | D-44; AF-13 | With `[strategy] id = "other"`: `trader run` at stage `paper` exits 1, its last standard-error line is JSON whose message contains `strategy.id` and `tsmom-v1`, the mock recorded no request and the store has no run row; `trader report` and `trader signoff report` exit 1 and write no file. `trader config check` exits 0. `trader flatten --yes` with a flat mock account exits 0. With `id = "tsmom-v1"` nothing changes. |
| R-591 | `crates/cli/src/cli.rs` must carry no blanket lint exemption. | D-59; AF-24 | A scan finds no `#![allow(` in `crates/cli/src/cli.rs`. CHECK passes. |
| R-592 | A command must load the config once and open the store through `wiring::open_store`. | D-59; AF-27 | A scan finds no `wiring::load_config()?.run.db_path` under `crates/cli/src` and no `create_dir_all` in `crates/cli/src/cmd_backtest.rs`. Every test of `crates/cli/tests` passes unchanged. |
| R-593 | The deploy examples must name a working directory, a config path and a secrets path. | D-60; AF-29 | `deploy/cron.example` has one schedule line; it starts with `*/15 * * * *`, contains `cd `, and invokes `trader run --if-due`; the file has a line starting `PT_CONFIG=` and a line starting `PT_SECRETS_FILE=`, and no `CRON_TZ`. `deploy/launchd/com.paper-trader.run.plist.example` has the keys `WorkingDirectory` and `EnvironmentVariables`, and under the latter `PT_CONFIG` and `PT_SECRETS_FILE`; old 400's four `StartCalendarInterval` entries and arguments are unchanged. Neither file contains a value that `gitleaks` reports. |

## Z. Guardrails and non-functional requirements

| ID | Requirement | Source | Acceptance check |
| --- | --- | --- | --- |
| R-619 | Line coverage of the workspace must stay at or above 80%. | `decisions.md` "Guardrail tooling" | The T2 job runs `cargo llvm-cov --workspace --locked --fail-under-lines 80` and fails below 80.0. |
| R-620 | No mutant of a changed line in an order-path or money file may survive. | `decisions.md` "Guardrail tooling"; S1-R45 | The T2 job runs `cargo mutants --in-diff` against the default branch and fails when a missed mutant lies in `crates/gate/src`, `crates/risk/src`, `crates/portfolio/src`, `crates/core/src`, `crates/engine/src/book.rs`, `crates/engine/src/cost.rs` or `crates/live/src/{submit,settle,killswitch,rebalance,first_order}.rs`; missed mutants elsewhere are reported. The T3 job runs `cargo mutants --workspace` and uploads its report. |
| R-621 | Every dependency must pass the licence, advisory, ban and source audit, and the branch must hold no secret. | ST-24, ST-25; S1-X15, S2-X07 | The T2 job runs `cargo deny check -W unmaintained licenses advisories bans sources` (unmaintained notices warn; vulnerability and unsound advisories fail; no advisory ID is ignored; decisions Q6) with a `deny.toml` that allows only the licences the `Cargo.lock` packages declare today and no GPL, LGPL, AGPL or SSPL, and `gitleaks detect` over the branch history with a `.gitleaks.toml` that allowlists the fake keys of the test sources by path. Either tool failing fails the job. |
| R-622 | A test that asserts on elapsed time must run only in the scheduled job. | D-56; ST-26 | The six tests of AF-30 carry `#[ignore = "T3: wall clock"]`. A scan finds no test function under `crates/*/tests` that contains `.elapsed()` or `thread::sleep` without `#[ignore`; its self-test rejects a sample. The T3 job runs `cargo test --workspace --locked -- --ignored`. The budgets stay: 30 s for the ten-year backtest (old 210), 10 s for the 16-partition PBO (old 244), 15 s for the unresponsive webhook (`crates/ops/tests/alert_failure.rs`). |
| R-623 | The source tree must keep the structural rules ST-01, ST-04, ST-05, ST-08, ST-09 and ST-18. | ST-01, ST-04, ST-05, ST-08, ST-09, ST-18; S1-X10, S1-R46, S1-R47, S1-X08, S1-X12, S1-R57 | Six scans in `crates/archtest/tests` assert the Enforcement cell of each rule in `standards.md`. Each has a self-test with one accepted and one rejected sample. All pass on the tree at `0708e82`. |
| R-624 | CHECK must run the strict lints on library and binary targets. | D-55; ST-10, ST-12 | `CHECK` in `.devteam/config` runs `cargo clippy --workspace --lib --bins --locked -- -D warnings -D clippy::unwrap_used -D clippy::expect_used -D clippy::panic -D clippy::unreachable -D clippy::todo -D clippy::unimplemented -D clippy::cast_possible_wrap -D clippy::cast_possible_truncation -D clippy::cast_sign_loss` after the existing Clippy call. With a line `let _x = Some(1).unwrap();` added to `crates/core/src/money.rs` in a scratch copy, CHECK fails. |
| R-625 | A per-step check must exist that runs only what a step changed. | `decisions.md` "Guardrail tooling" | `.devteam/config` defines `CHECK_T0` (format check, both Clippy passes and `cargo test -p <crate>` for each crate named in `$DEVTEAM_CHANGED`), `CHECK_T1` equal to `CHECK`, `T0_BUDGET=120` and `T1_BUDGET=600`. For a change to `crates/risk/src/pretrade.rs`, `CHECK_T0` runs the tests of `pt-risk` and not those of `pt-cli`. |

## Edge cases

Classes: E empty and zero; I invalid and non-finite; B bounds and overflow; D duplicates and repeats; P partial failure; X encoding and escaping; T time zone and precision; M each operating mode. A cell names the requirement row that covers the class, states the expected result, or is `n/a`.

| ID | E | I | B | D | P | X | T | M |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| R-553 | Empty id: not a kill-switch id, existing rules apply | Id `pt-flatten-` alone: `KillSwitchOnly` | n/a | n/a | n/a | Prefix is case-sensitive: `PT-FLATTEN-x` is not refused by this rule | n/a | Every stage: row |
| R-554 | Empty id: `FirstOrderMismatch` | Row (wrong prefix) | n/a | `first_order_already_sent`: `FirstOrderAlreadySent` (unchanged) | n/a | Row (case) | `today != valid_on`: `FirstOrderMismatch` (unchanged) | Stage `Paper`: rule not applied |
| R-555 | Quantity 0 and position 0 are generated | Unknown side strings are generated | Quantity up to `u64::MAX`, position `i64::MIN` | n/a | n/a | n/a | n/a | All five stages generated |
| R-556 | n/a | n/a | n/a | Mock holds each id once: row | Leg 1 partial then expired: old 477 unchanged | n/a | n/a | Paper only |
| R-557 | No position change for a symbol: no row | n/a | Leg values 1 and 2 only | Second call: row | One transaction (old 426 unchanged) | n/a | n/a | Paper: row; dry run: R-558 |
| R-558 | as R-557 | n/a | n/a | Second call adds nothing | as R-557 | `dry-` prefix | n/a | Dry run only |
| R-559 | Stored decision with no orders: nothing written | Missing `leg`: row; `leg` 0 or 3: `LiveError::Invalid` | n/a | Rows already present count as written | Each missing row is its own write | n/a | n/a | Both modes |
| R-560 | Universe with every bar missing: all symbols named, sorted | n/a | n/a | Each call records one alert (as old 304) | Nothing written | n/a | Signal date, not reference date, in the message | Paper and dry run |
| R-561 | No webhook: stored, `delivered == false` | Webhook answers 404: stored, `delivered == false` | n/a | Row (no second POST) | R-562 | Message scrubbed as old 353 | n/a | Paper and dry run for the rebalance codes |
| R-562 | n/a | n/a | n/a | A rerun after the block is removed records the alert once and changes the state | Row | n/a | n/a | Paper |
| R-563 | No flatten intent: counts unchanged | n/a | n/a | Second call: the row is `Abandoned`, nothing more happens | The abandon and its alert: alert first (as old 285) | n/a | Any trade date, also the current session | `Paper` and `FirstOrder`: row |
| R-564 | Flat account: no row | n/a | n/a | Second `flatten` the same day adopts or reuses the row (old 488) | Row creation is one transaction (R-596) | n/a | n/a | Every stage (fixes G-53) |
| R-565 | Fewer than two snapshots: `None` | n/a | n/a | Row | n/a | n/a | n/a | Paper and first-order stages |
| R-566 | n/a | n/a | n/a | Row | n/a | n/a | Same clock instant in both runs | Paper |
| R-567 | `k` past the last request: equals a clean run | n/a | `k == 1` and `k == n` are in the sweep | Row | Row | n/a | n/a | Paper; first-order stage: old 494 to old 499 unchanged |
| R-568 | n/a | n/a | n/a | Row | Row | n/a | n/a | Paper |
| R-569 | Body `""` on account `cash`: row | Row | Row (`1e400`, `9223372036854775808`, `1e30`) | n/a | No fill or ledger row: row | Body `{` is not valid JSON: row | n/a | Paper |
| R-570 | n/a | Status 401, 429, 500: not a reject (unchanged) | n/a | n/a | n/a | n/a | n/a | Submit and flatten |
| R-572 | Empty string encodes to empty | Non-ASCII bytes are percent-encoded per byte | n/a | n/a | n/a | Row | n/a | n/a |
| R-573 | n/a | Listener closes at once: `Transport` | Timeout 0: not constructed by any caller | No retry: row | A POST that timed out leaves the row `Intent` (R-568 path) | n/a | Timeout is total per request | GET and DELETE: row; POST shares the agent |
| R-575 | `records == 0`: empty list | Status not 200: file not parsed | n/a | n/a | n/a | n/a | Bar times: R-577 | Each endpoint |
| R-576 | `records == 0`: hand-written file stays | n/a | n/a | n/a | n/a | n/a | n/a | Each endpoint |
| R-577 | No bars file with 200: test fails | Status other than 200 and 403: reported, not parsed | n/a | n/a | n/a | n/a | Midnight New York: row | Four feed and adjustment pairs |
| R-578 | Empty body: sent as given | Status 599: sent as given | n/a | Two hooks for one path are used in order | n/a | Body is sent byte for byte | n/a | Any method and path |
| R-579 | `k == 0`: row | n/a | `k` past the last request: never fires | A second `reject_nth` replaces the first | n/a | n/a | n/a | GET, POST, DELETE |
| R-580 | Missing captured file for account, clock, asset: test fails | n/a | n/a | n/a | n/a | n/a | n/a | Five endpoints |
| R-581 | `records == 0`: row | n/a | n/a | n/a | n/a | n/a | n/a | Three endpoints |
| R-582 | Empty scrub list: row | Account status 401: entry status 401, body written redacted | n/a | R-587 | R-585 | UTF-8 written as received | `captured_on` is the `today` argument | Stage checked by the CLI (R-588) |
| R-583 | Empty body: empty result | Body that is not JSON: scrub strings replaced, nothing else | n/a | Idempotent: `redact(redact(x)) == redact(x)` | n/a | A scrub string inside a JSON string is replaced without breaking the JSON | n/a | Every file name |
| R-584 | Empty universe: refused by config validation | n/a | 14-day and 30-day windows across a year end | R-587 | R-585 | First universe symbol is percent-encoded in the asset path | Dates are the `today` argument minus whole days | Both feeds, both adjustments |
| R-585 | n/a | Row | n/a | n/a | Row | n/a | n/a | n/a |
| R-587 | n/a | Row (`out_dir` is a file) | n/a | Row | A file that cannot be written: `DataError::Invalid`, earlier files stay | n/a | n/a | n/a |
| R-588 | Without `--out`: row | Row (stage, keys) | n/a | A second run replaces the files | Row (positions 500) | Row (no key in output) | n/a | Stages `backtest`, `ingest`: row; later stages as `ingest` |
| R-589 | Row (0) | Non-numeric value: TOML type error (unchanged) | `u32::MAX`: accepted | n/a | n/a | n/a | n/a | Every command that builds the client |
| R-590 | `id = ""`: refused | Row | n/a | n/a | No run row, no file: row | n/a | n/a | Commands: row |
| R-593 | n/a | n/a | n/a | n/a | n/a | Plist stays well-formed XML | No `CRON_TZ`: row | cron and launchd |
| R-594 | Row | Negative value: TOML type error (unchanged) | Row (`10000`) | n/a | n/a | n/a | n/a | n/a |
| R-595 | n/a | n/a | n/a | Row | Row | n/a | n/a | n/a |
| R-596 | Quantity 0: stored (schema allows it, unchanged) | n/a | Quantity above `i64::MAX`: `Codec` (unchanged) | R-595 | Row (event insert fails) | n/a | Creation event at 00:00 UTC of the trade date (pin G-01) | n/a |
| R-597 | Empty equity: run stored with no equity rows | Row (NaN Sharpe) | n/a | Row (second call) | Row | n/a | `at` stored to the second | n/a |
| R-598 | Empty version-5 database: opens at 6 | Version 7: `SchemaTooNew` (unchanged) | n/a | Opening twice: no change | A failing migration leaves version 5 (unchanged rule of `db.rs`) | n/a | n/a | File and in-memory |
| R-599 | Empty order list: empty outcome; equity 0: `NoEquity` | n/a | Row | Two orders for one symbol see the running position (unchanged) | n/a | n/a | n/a | n/a |
| R-600 | Quantity 0: cash moves by the cost only | n/a | Row | n/a | Row (book unchanged on error) | n/a | n/a | n/a |
| R-602 | 0 or odd partitions: `InvalidPartition` (unchanged) | Non-finite value: `OutOfDomain` (unchanged) | Row; 22 partitions (705,432) is allowed | n/a | n/a | n/a | n/a | n/a |
| R-603 | No order that day: both returns from marks only | n/a | n/a | n/a | n/a | n/a | n/a | n/a |
| R-604 | n/a | Row (missing directory) | n/a | Row | A failed rename removes the temporary file | n/a | n/a | n/a |
| R-605 | No decisions: 0 | Row | n/a | n/a | n/a | n/a | n/a | Paper decisions only (unchanged) |
| R-606 | Row (no snapshot, equity 0) | Row (missing bar) | n/a | n/a | n/a | n/a | n/a | n/a |
| R-607 | Empty code and message: stored as given | n/a | n/a | n/a | Row | Row (scrub) | `ts` to the second (unchanged) | With and without a webhook |
| R-608 | n/a | `periods_per_year = 0`: refused by config validation (unchanged) | n/a | Row (hash equal) | n/a | n/a | n/a | n/a |
| R-611 to R-617 | Generated | Generated | Generated | n/a | n/a | n/a | n/a | n/a |
| R-552, R-571, R-574, R-576, R-586, R-591, R-592, R-601, R-609, R-610, R-618 to R-625 | n/a | n/a | n/a | n/a | n/a | n/a | n/a | n/a |

## Out of scope

Requirements of the earlier designs not restated here are unchanged. Not built, by decision: a busy-timeout change for the kill switch, a change to `estimate_risk`'s shared window, a change to the old 285 one-session rule, any change to a pin.

Digest items not used by a requirement of this design:

| Reason | Items |
| --- | --- |
| Owner decisions and scope limits, built by the earlier designs; no requirement here changes them | S1-R50, S1-X17, S2-D01, S2-D02, S2-D06, S2-D07, S2-D08, S2-I50, S2-I51, S2-R02, S2-R03, S2-R04, S2-R05, S2-R06, S2-R07, S2-R08, S2-R09, S2-R20, S2-R21, S2-R23, S2-R24, S2-R25, S2-R26, S2-R27, S2-R28, S2-R29, S2-R31, S2-R32, S2-R33, S2-R34, S2-R35, S2-R36, S2-X01, S2-X02, S2-X03, S2-X08 |
| Venue facts that no requirement of this design exercises; the trade_updates stream stays deferred | S1-C32, S1-D52, S1-R69, S1-R70, S1-X02, S2-C21, S2-D05, S2-I07, S2-I08, S2-I10, S2-I36, S2-I38, S2-I39, S2-I40, S2-I41, S2-R11, S2-R12, S2-R13, S2-R14, S2-R15, S2-R19, S2-X06 |
| Validation protocol and owner steps, built by the earlier designs and unchanged | S1-F05, S1-R68, S1-R71, S1-R72, S1-R74, S1-R79, S1-X14, S2-X05 |
| Storage and data-plan choices, settled (SQLite, Alpaca data) and unchanged | S1-D51, S1-I06, S1-I20, S1-I21, S1-R30, S1-R67, S2-C24, S2-C25, S2-C26, S2-C28, S2-I37 |
| Architecture guidance already applied by the old design; crate layout unchanged | S1-I02, S1-I11, S1-I12, S1-I13, S1-I14, S1-I15, S1-I16, S1-I17, S1-I18, S1-I19, S1-R41, S1-R42, S1-R43, S1-R44, S1-R48, S1-R54, S1-R58, S1-R90, S1-R91, S1-X11 |
| Engine choice, settled by K04; no engine is adopted or replaced | S1-C25, S1-C26, S1-C27, S1-D45, S1-D46, S1-D47, S1-D48, S1-D49, S1-D50, S1-R49, S1-R51, S1-R52, S1-R59, S1-R60, S1-R61, S1-R62, S1-R63, S1-R64, S1-X09, S1-X18, S1-X19, S2-I15, S2-I16, S2-I17 |
| Crate choices, settled; the only new crate is the dev-dependency proptest | S1-C28, S1-C29, S1-C30, S1-I03, S1-I04, S1-I05, S1-I07, S1-I08, S1-I09, S1-I10, S1-R53, S2-I11, S2-I12, S2-I13, S2-I14, S2-I18, S2-I42, S2-I43, S2-I44, S2-I45, S2-I46, S2-I47, S2-I48, S2-I49 |
| Strategy formulas and parameters; no formula changes (Arch 3) | S1-C04, S1-C06, S1-C08, S1-D25, S1-I01, S1-R10, S1-R12, S1-R36, S2-C01, S2-C02, S2-C03, S2-C04, S2-C05, S2-C06, S2-C07, S2-C08, S2-C09, S2-C10, S2-C29, S2-F01, S2-F02, S2-F03, S2-F04, S2-I01, S2-I19, S2-I20, S2-I21, S2-I22, S2-I23, S2-I24, S2-I25, S2-I26, S2-R10, S2-X04 |
| No new strategy (decisions.md, "No new features") | S1-C02, S1-C03, S1-C05, S1-C07, S1-C09, S1-D01, S1-D02, S1-D03, S1-D04, S1-D05, S1-D06, S1-D07, S1-D54, S1-R01, S1-R02, S1-R03, S1-R06, S1-R07, S1-R08, S1-R09, S1-R11, S1-X01 |
| Cost model unchanged | S1-C17, S1-D08, S1-D09, S1-D10, S1-D11, S1-D12, S1-F01, S1-F02, S1-R13, S1-R14, S1-R15, S1-R31, S2-C11, S2-C12, S2-C13, S2-F05, S2-I34, S2-I35 |
| Sizing rules and risk limits unchanged; no new estimator | S1-C10, S1-D13, S1-D19, S1-D55, S1-R16, S1-R17, S1-R18, S1-R19, S1-R20, S1-R21, S1-R25, S1-R89, S1-X03, S2-C16, S2-I33 |
| No volatility-forecast or options work | S1-C11, S1-C12, S1-D14, S1-D15, S1-D16, S1-D17, S1-D18, S1-D20, S1-D21, S1-F03, S1-F04, S1-R22, S1-R23, S1-R24, S1-R26, S1-X04 |
| Validation statistics unchanged apart from AF-12, AF-15 and AF-19 | S1-C13, S1-C14, S1-C15, S1-C16, S1-C19, S1-D22, S1-R27, S1-R28, S1-R29, S1-R32, S1-R33, S1-R38, S1-X05, S2-C14, S2-C15, S2-C19, S2-D03, S2-D04, S2-F06, S2-I27, S2-I29, S2-I30, S2-I31, S2-I32 |
| No machine-learning or LLM work | S1-C18, S1-C20, S1-C21, S1-C22, S1-D23, S1-D24, S1-D26, S1-D27, S1-D28, S1-D29, S1-D30, S1-D31, S1-D32, S1-D33, S1-R34, S1-R35, S1-R37, S1-R39, S1-R40, S1-X06, S1-X07, S1-X16, S2-C17, S2-C18, S2-I28 |
| Reading list and source notes | S1-C01, S1-C23, S1-C24, S1-D34, S1-D35, S1-D36, S1-D37, S1-D38, S1-D39, S1-D40, S1-D41, S1-D42, S1-D43, S1-D44, S1-D53, S1-R05 |
| Roadmap phases, delivered by the old design | S1-C33, S1-R80, S1-R81, S1-R82, S1-R83, S1-R84, S1-R85, S1-R86, S1-R87, S1-R88 |
