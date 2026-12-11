# frontier-research: standards

Stage 2 of the design. Built from the reference digest (S1 to S169), the standards registry, the code on `main` at `bb699fa`, and `decisions.md`. Carries over `docs/design/codebase-audit/standards.md` (ST-01 to ST-32) unchanged, as `decisions.md` "Assumptions" states; this file lists what is added or widened.

Revision 2 (2026-12-06, `decisions.md` "Revision 2"): ST-44 names `pt_core::loopback::is_loopback` as the one definition (Q-R2); its enforcement is unchanged. Section 5.1 names `bocpd` as built; section 5.2 gains the ST-35 row of `crates/core/src/loopback.rs`. No other rule changes.

Revision 3 (2026-12-07, `decisions.md` "Revision 3"): section 4 gains row 20 and section 5.2 gains the ST-13 row of `ModelClient::new` (Q-R5). Section 5.1 names the inputs and the build profile of the two measurements that exist (Q-R4). No rule and no enforcement changes.

Revision 4 (2026-12-08, `decisions.md` "Revision 4"): ST-47 is new, with `archtest` enforcement (Q-R8); section 2 gains its sources; section 4 gains rows 21 to 23; section 5.2 gains the ST-13 rows of `Store::last_fetch_ok` and `Store::features_known`. Code read for the revision: `main` at `f7f499a`, `chain/frontier-research/skeleton-store-pit` at `56bf3da`, `config-hash` at `88902cd`, `config-agent` at `0a9e14f`, `skeleton-store-agent` at `bd74d9b`; `ureq` 3.5.2 and `ureq-proto` 0.7.1 of `Cargo.lock`. No other rule and no other enforcement changes.

Revision 5 (2026-12-09, `decisions.md` "Revision 5"): section 4 gains rows 24 and 25; section 5.1 gains the row of `sestm_score`. Code read for the revision: `main` at `e8e3ee8`, `chain/frontier-research/text-sestm` at `028aad9` (T08, T09, T10), `chain/frontier-research/strategy-trend-a` at `0cfbaa2` (H22, H23). No rule and no enforcement changes.

Revision 6 (2026-12-09, `decisions.md` "Revision 6"): section 4 gains rows 26 to 28 (Q-R11; the private `close_on` copies; the ST-13 conflict of `pair_position`); section 5.1 restates the row of `erc_weights` for the update as built; section 5.2 gains the ST-13 row of `pair_position`. Code read for the revision: `main` at `bbec655` (holds `strategy-trend-a`), `chain/frontier-research/strategy-trend-b` at `c515d74` (H24, H25), `strategy-erc` at `2ebb112` (H26, H27), `strategy-pairs` at `79ae9aa` (H28, H29, H30). No rule and no enforcement changes.
Revision 7 (2026-12-11, `decisions.md` "Revision 7"): section 4 gains rows 29 and 30 (Q-R12: the report `lazy-prices-v1` reads; the alpha operators and `Alpha` without an input guard). Section 5 is unchanged: chains `strategy-alphas` and `strategy-features` add no loop that the ST-14 trigger names (`sestm_signal.rs` sorts one local list; the repeated lookup of step H48 is no map, filter or fold), and no public function with a `bool` parameter or two adjacent `u64`, `i64`, `f64`, `&str` or `String` parameters (`correlation(x: &[f64], y: &[f64], d: usize)` is symmetric in its two series; `Alpha::new(id: &str, ctx: &ToolContext)`). Code read for the revision: `main` at `69ace80` (holds `strategy-trend-a`, `strategy-trend-b`, `strategy-erc`), `integration/frontier-research` at `86278d1` (holds `strategy-pairs` and `strategy-features`: H34, H35, H47, H36 at `9e66b9e`), `chain/frontier-research/strategy-alphas` at `f132434` (H31, H32, H33; in review). No rule and no enforcement changes.


## 1. Languages and domain

| Item | Value |
| --- | --- |
| Languages | Rust 2021 on toolchain 1.100.0; SQL (SQLite dialect) in `crates/store/migrations/`; TOML for config; JSON for the context bundle, the model wire format and stored payload fields |
| Domains | Financial calculation and trading (paper venue only); data pipeline (scheduled ingest of filings, fundamentals, macro series, events, headlines); numerical and scientific (statistics, text statistics); security-sensitive service (untrusted text, outbound HTTP, a local model endpoint) |
| Not in scope | Python, shell scripts, any live endpoint, model training, any async runtime |

## 2. Standards selected

| Standard | Source | Used for |
| --- | --- | --- |
| ST-01 to ST-32 | `docs/design/codebase-audit/standards.md` | Every rule stays in force with its enforcement; ST-06 and ST-08, ST-09 are widened by ST-33 and section 3 |
| Digest items S1-X13, S1-R65, S1-R30, S65-X01, S65-X02, S65-X03, S157-X09, S157-X10, S157-X11 | `docs/reference/digest/cards/data-storage.md`, `cards/backtest-methodology.md`, `cards/research-llm.md`, `cards/research-llm-agents-eval.md` | Append-only receipt of data, point-in-time reads, strict publication-time rule, date-bounded data interface |
| Digest items S154-X27, S156-I25, S9-X20, S9-D108, S2-R27 | `cards/research-llm-agents-eval.md`, `cards/research-llm.md`, `cards/owner-scope.md` | Model output overridable by independent modules, gating of a proposed action, no implicit execution, untrusted claims, owner approval |
| Digest items S1-X07, S24-X003, S154-X06, S154-X11, S65-R49, S65-F03, S1-C22, S2-C18, S155-D06 | `cards/ml-llm.md`, `cards/research-llm.md`, `cards/research-llm-agents-eval.md` | Post-cutoff evidence, replay check, seeds, trial ledger |
| Digest items S2-R02, S2-R05, S2-X03, S1-R57, S1-R56, S1-X15 | `cards/owner-scope.md`, `cards/architecture.md`, `cards/paper-validation.md` | Rust only, SQLite, no live path, synchronous core, injected clock, credentials outside the repository |
| "Financial calculation and trading" | registry, domain table | Carried by ST-01 to ST-06 |
| "Data pipelines": idempotent, restartable stages; schema validated at boundaries; no silent row loss | registry, domain table | ST-33, ST-36, ST-41, ST-42 |
| "Numerical and scientific": stated tolerances; reproducible seeds | registry, domain table | ST-27, ST-28 carried over; model seeds are config values |
| "Security-sensitive services": OWASP ASVS 5.0 V1 (encoding and sanitisation), V2 (validation and business logic); CWE-20, CWE-74, CWE-918 | registry, domain table; research, owasp.org and cwe.mitre.org | ST-35, ST-37, ST-38, ST-39, ST-40 |
| OWASP Top 10 for LLM Applications 2025: LLM01 prompt injection, LLM05 improper output handling, LLM06 excessive agency | research, genai.owasp.org | ST-38, ST-39, ST-40 |
| OWASP Top 10 2021 A10 (server-side request forgery: "disable HTTP redirections"); CWE-918; CWE-522 (insufficiently protected credentials) | research, owasp.org and cwe.mitre.org; `decisions.md` Q-R8 | ST-47 |
| Rust API Guidelines; Rust Style Guide; Clippy subsets of ST-10 and ST-12 | registry, row Rust | Carried by ST-10, ST-12, ST-19, ST-20, ST-22 |
| "SQL: migrations forward-only" | registry, row SQL | ST-07 carried over; migrations 0007 and later are additive |
| `CLAUDE.md` conventions | repository | Toolchain pin, `rustfmt`, Clippy, no `unsafe`, decimals, one error enum per crate, no secrets file read |
| Default style rules | registry, "Default style" | ST-08 to ST-17 carried over; section 3 lists the pure modules added |

## 3. Rules

Pure modules (ST-08, ST-09), added to the carried-over list: every file under `crates/text/src`; `crates/agent/src/bundle.rs`, `crates/agent/src/proposal.rs`, `crates/agent/src/toolspec.rs`, `crates/agent/src/blend.rs`, `crates/agent/src/agent_id.rs`, `crates/agent/src/prompt.rs`; `crates/sources/src/extract.rs`, `crates/sources/src/template.rs`. Every new file under `crates/core/src`, `crates/calendar/src`, `crates/strategy/src`, `crates/stats/src` is pure by the carried-over directory rule.

Money files (ST-01): unchanged. No new file holds money or a price as a decimal; allocations are `Decimal` fractions in `crates/agent/src/proposal.rs`, which is added to the list.

Point-in-time tables (ST-33): every table created by migration `0007` or later.

| ID | Rule | From | Enforcement |
| --- | --- | --- | --- |
| ST-33 | A table created by migration `0007` or later is append-only. | S1-X13, S1-R65; registry data pipelines | archtest: for every `CREATE TABLE <t>` in a file `crates/store/migrations/00NN_*.sql` with NN >= 07, the migrations hold `CREATE TRIGGER <t>_no_update` and `CREATE TRIGGER <t>_no_delete` |
| ST-34 | The files listed as pure in this section satisfy ST-08 and ST-09. | default style; S1-X08, S1-R56 | archtest: the pure-file scan of `crates/archtest/tests/purity.rs` covers `text/src/` and the eight named files of `agent/src` and `sources/src` |
| ST-35 | No source file of `pt-sources`, `pt-model`, `pt-agent` or `pt-text` names a network host; hosts come from config. | CWE-918; `decisions.md` "Assumptions" (host allowlist) | archtest: no file under `crates/sources/src`, `crates/model/src`, `crates/agent/src`, `crates/text/src` contains `http://` or `https://` |
| ST-36 | A point-in-time read compares `available_at` to the cut with strict `<`. | S65-X02; `decisions.md` Q4 | review: a diff adds `available_at <=`, `available_at >=` or `available_at =` under `crates/store/src`, `crates/data/src` or `crates/agent/src` |
| ST-37 | No dependency on a machine-learning runtime, a Python bridge, an async runtime or a columnar engine. | S2-R02, S2-R05, S1-R57; `decisions.md` Q2, Q5 | lint: `cargo deny check bans` with `ort`, `tch`, `candle-core`, `burn`, `pyo3`, `tokio`, `async-std`, `polars`, `arrow`, `parquet` in `[bans] deny` |
| ST-38 | Model output becomes an allocation only through `pt_agent::proposal::parse`. | OWASP LLM05; S154-X27; `decisions.md` Q6 | archtest: the text `Allocation {` occurs under `crates/*/src` only in `crates/agent/src/proposal.rs` |
| ST-39 | Ingested text enters a model request only through `pt_agent::prompt::data_block`. | OWASP LLM01; S9-D108; CWE-74 | archtest: the text `"role"` occurs under `crates/agent/src` only in `prompt.rs`; under `crates/model/src` only in `wire.rs` |
| ST-40 | Code reachable from a model tool call changes no order, no config and no file. | OWASP LLM06; S154-X27, S9-X20; `decisions.md` Q6 | archtest: no file under `crates/agent/src` or `crates/model/src` contains `submit_order`, `set_order_state`, `insert_order`, `cancel_order`, `std::fs::write`, `File::create`, `std::process` or `pt_live` |
| ST-41 | A fetch is stored with its receive time before its body is parsed. | S1-X13; registry data pipelines | review: a diff adds a call of `extract` under `crates/sources/src` or `crates/cli/src` that is not preceded in the same function by `put_payload` |
| ST-42 | A record that fails extraction or validation is counted and reported, never dropped. | registry data pipelines (no silent row loss) | review: a diff adds `filter_map`, `.ok()?` or `continue` inside a loop over extracted rows under `crates/sources/src` or `crates/data/src` |
| ST-43 | A model request carries the configured seed and temperature; no source file sets either from a literal. | S2-C18, S1-C22; registry numerical (reproducible seeds) | review: a diff adds a numeric literal next to `seed` or `temperature` under `crates/agent/src` or `crates/model/src` |
| ST-44 | The model endpoint is refused unless `pt_core::loopback::is_loopback` accepts it; that function is the one definition of the rule, and `pt_alpaca::endpoints::is_loopback` is a re-export of it. | CWE-918; `decisions.md` Q5, Q-R2 | archtest: `crates/model/src/client.rs` contains `is_loopback(`, and no other file under `crates/model/src` contains `Agent::config_builder` |
| ST-45 | No file with extension `.py`, `.ipynb`, `.onnx`, `.gguf` or `.safetensors` is tracked. | S2-R02; `decisions.md` Q5 (no weights committed) | archtest: `git ls-files` lists no path ending in one of the five extensions |
| ST-46 | A test fixture of a source response is synthetic and carries the key `"synthetic": true` or the first line `# synthetic`. | `decisions.md` Q3 (no licensed text) | archtest: every file under `crates/*/tests/fixtures/sources/` contains `synthetic` in its first 200 bytes |
| ST-47 | Every HTTP agent connects directly and follows no redirect: it ignores the proxy environment variables, and a 3xx reply is returned to the caller. | `decisions.md` Q-R8; OWASP Top 10 2021 A10; CWE-918, CWE-522 | archtest: every `Agent::config_builder()` under `crates/*/src` is followed, before `.build()`, by `.proxy(None)` and by `.max_redirects(0)`; the builders that lack a call are asserted as an exact list of (file, call) pairs, three pairs when the test is written and none once the two landed builders are changed (architecture D-196) |

## 4. Precedence

Order: digest and `decisions.md`, then domain standard, then language standard, then default style. Rows 1 to 10 of `docs/design/codebase-audit/standards.md` section 4 stay.

| # | Conflict | Rule that won |
| --- | --- | --- |
| 11 | ST-06 (five named tables) against the new tables | ST-33: the rule is stated by migration number, so no table list is edited per table |
| 12 | Default style "Illegal states unrepresentable" against `HistoryView`, whose new methods take `&str` feature names | ST-13 applies to new `pub fn` items: `feature` takes `FeatureName`, a newtype in `crates/core/src/view.rs` |
| 13 | Default style "Rule of Three" against the one generic JSON extractor of `pt-sources` | Kept: four configured sources call it (macro series, filing index, fundamentals, headlines); `decisions.md` Q3 "one adapter per source behind one interface" |
| 14 | ST-08 (pure core) against `pt-agent`, which calls the model and reads the store | The crate is split by file: the six files of section 3 are pure; `run.rs`, `tools.rs` and `store_view.rs` are effectful |
| 15 | Registry "Financial calculation: decimal arithmetic" against signals, features and text statistics held as `f64` | `CLAUDE.md` and `decisions.md` "Assumptions": floats only for statistics; an allocation fraction is `Decimal` |
| 16 | OWASP ASVS V1 (output encoding, Unicode normalisation) against "no new dependency without need" | Domain standard wins in scope: sanitising removes control characters and markup and caps length; Unicode normal-form conversion is not done (architecture D-136), because the text reaches no interpreter other than the model, behind ST-39 |
| 17 | ST-10 (no panicking call) against `pt-mock-model`, a test double | Row 3 applies: the crate root carries `#![allow(clippy::expect_used)]`; the scan of GR-17 lists `crates/mock-model/src/lib.rs` as the second exempt file |
| 18 | S1-R57 "async only for I/O" against `decisions.md` Q2 "no async runtime" | `decisions.md`: blocking `ureq` with a total timeout (ST-29) |
| 19 | ST-14 (iterator chains) against the changepoint recursion and the equal-risk iteration | Section 5.1 exceptions |
| 20 | ST-13 against `pt_model::client::ModelClient::new(endpoint: &str, path: &str, timeout: Duration)`, built and reviewed in chain `skeleton-model` with two adjacent `&str` parameters | `decisions.md` Q-R5: the signature stays; section 5.2 lists the exception |
| 21 | ST-13 against `pt_store::db::Store::last_fetch_ok(source: &str, request_key: &str)`, built in chain `skeleton-store-pit` (D51), and the unbuilt `Store::features_known(entity: &str, name: &str, ..)` of architecture 6.3, each with two adjacent `&str` parameters | `decisions.md` "Revision 4": both signatures stay; section 5.2 lists the exceptions |
| 22 | ST-47 (direct only) against a host that reaches the internet only through a proxy named in `HTTP_PROXY`, `HTTPS_PROXY` or `ALL_PROXY` | `decisions.md` Q-R8: direct only, everywhere; such a host cannot run `trader`. A proxy would receive the Alpaca key headers, a source key or the alert text |
| 23 | Default style "Rule of Three" (25 test agent builders of `crates/mock-alpaca/tests` would justify one helper) against `decisions.md` "Revision 4" (no shared helper in `src`) | `decisions.md`: each test file keeps its own builder and gains `.proxy(None)`; a helper under `src` would put test code in the double's public interface |
| 24 | Default style "Rule of Three" (ST-15: `average_ranks` of `crates/strategy/src/rank.rs` gains a second caller in `pt_text::sestm::sestm_fit`, which would justify one shared helper) against architecture section 5 and R-681 (`pt-text` depends on no workspace crate; GR-48) | `decisions.md` "Revision 5": the boundary wins; `crates/text/src/sestm.rs` keeps a private copy that follows the rule of architecture 6.5 `average_ranks`, as built by T08. The owner may overturn |
| 25 | Default style "Errors as values" (a close that is not finite or not positive is reported with the reason `non_finite`, as the new tools do) against the landed `tsmom-v1`, which scores a NaN close as sign 0 and a zero or infinite close as +1 or -1 | `decisions.md` Q8 rule 2 and "Revision 5": the landed code is not changed; architecture 6.8 records "closes finite and positive" as its precondition, which `StoreView` guarantees (a stored close is a `Price`). The owner may overturn |
| 26 | Digest item S147-F106 (the printed update `x_i = beta_i(x)^-1 / sum_j beta_j(x)^-1` from `1/n`) against digest items S147-D13, S147-F105 and R-810 (a diagonal covariance gives the inverse-volatility weights with `converged == true`): the printed update has period 2 on every diagonal covariance of unequal variances | `decisions.md` Q-R11: the damped update `x_i <- sqrt(x_i / beta_i(x))`, normalised to sum 1, as built by H26; its fixed points are those of S147-F106 (`x_i beta_i(x)` equal for all i, S147-F105). `conflicts.md` K1561: S147 defers the algorithm to a source outside the digest. Architecture D-146 |
| 27 | Default style "Rule of Three" (ST-15: the private `close_on` of `crates/strategy/src/tsmom.rs` has four more copies, in `combo.rs`, `trend_ema.rs`, `xsmom.rs` and `pairs.rs`, which would justify one shared helper) against `decisions.md` "Revision 6" (no committed step is edited; the landed `tsmom.rs` is not changed, Q8 rule 2) | `decisions.md` "Revision 6": the five private copies stay. ST-15 permits a shared helper at two callers and does not require one; its review trigger (a diff adds a `pub(crate) fn`) does not fire on a private copy. The owner may overturn |
| 28 | ST-13 against `pt_strategy::pairs::pair_position(spreads: &[f64], mu: f64, sd: f64, entry: f64)`, built in chain `strategy-pairs` (H29) with three adjacent `f64` parameters | `decisions.md` "Revision 6": the signature stays as architecture 6.5 and R-813 fix it; section 5.2 lists the exception. The owner may overturn |
| 29 | Digest items S165-X04 ("Stocks enter the portfolio in the month after the public release of one of their reports") and S165-X05 ("firms are held in the portfolio for 3 months. Portfolios are rebalanced monthly") against `lazy-prices-v1` as built by H35 (`crates/strategy/src/lazy.rs` at `9e66b9e`), which reads only the newest `sim_cosine` point before the cut: a report released inside the trade month makes the stock `not_in_window` from its release to the end of that month, also when an older report lies in the three months before it | `decisions.md` Q-R12 (owner, option A): the digest wins. The report read is the newest one released before the trade month, so the signal of a stock is constant within a trade month; step H48 changes `lazy.rs` in the new chain `strategy-lazy-month`. Architecture D-224, R-933 |
| 30 | Default style "Errors as values" (a bar field or a series value that is not finite is reported with the reason `non_finite`, by a guard on every field read) against the alpha operators and `Alpha` as built by H31 and H33: the operators hold no guard (`ts_min` and `ts_max` skip a NaN, `sum` and `delta` return it, `returns` over a previous close of 0 is infinite or NaN), and `Alpha` tests only the value of the formula | `decisions.md` "Revision 7": the code stays as built. Architecture 6.8 records "bar fields finite, previous close greater than 0" as the precondition, which `StoreView` guarantees (precedent row 25, architecture D-211); a value that is not finite is still reported as `non_finite`. Architecture D-225, D-227. The owner may overturn (alternative: a guard on every field read) |

## 5. Exceptions

### 5.1 Local mutation

Added to the carried-over list. Each is behind a pure function. A measurement is a bound in the release profile (`cargo test --release -- --ignored`; `decisions.md` Q-R4).

| Item | File | Measurement |
| --- | --- | --- |
| `bocpd`: the recursion loop with its run-length vectors and the per-run-length cache of the log-gamma terms | `crates/stats/src/changepoint.rs` | `crates/stats/tests/changepoint_speed.rs` (`#[ignore]`): 2,520 seeded returns uniform in about +-2%, `lambda = 250`, `a = 1`, `b = 0.0001`, `tail_mass = 1e-4`, in under 1 s. Measured at `9a8db18` on the development machine: 0.06 to 0.07 s in release, 0.25 to 0.30 s in debug; 0.97 to 1.32 s in debug before the cache |
| `erc_weights`: the update loop with its weight vector (revision 6: the damped update of architecture 6.8, as built by H26) | `crates/strategy/src/erc.rs` | None: at most 500 updates over at most 64 symbols, not optimised |
| `term_counts` | `crates/text/src/tf.rs` | `crates/text/tests/tf_speed.rs` (`#[ignore]`): 1,000,000 tokens (1,000 distinct words, each 1,000 times) in under 2 s |
| `sestm_score`: the bracket loop of the golden-section search | `crates/text/src/sestm.rs` | None: the bracket shrinks from 0.998 to `1e-6` in 29 steps per document, not optimised |
| `pair_position` | `crates/strategy/src/pairs.rs` | None: one pass per pair over at most 126 sessions |

### 5.2 Rule exceptions

Added to the carried-over list.

| Rule | Item | File | Decision |
| --- | --- | --- | --- |
| ST-13 | `pt_mock_model::MockModel::reply_next(status: u16, body: &str)` and `script(bodies: &[&str])` | `crates/mock-model/src/server.rs` | Test helper, same shape as `MockAlpaca::reply_next` |
| ST-13 | `HistoryView::feature(&self, symbol: &Symbol, name: &FeatureName, before: DateTime<Utc>)` | `crates/core/src/view.rs` | Three parameters of three distinct types; listed because the instant is a bare `DateTime<Utc>`, as in `StoreView::load` |
| ST-13 | `pt_model::client::ModelClient::new(endpoint: &str, path: &str, timeout: Duration)` | `crates/model/src/client.rs` | `decisions.md` Q-R5: the signature stays as built and reviewed (architecture 6.7, R-836). Swapped arguments are refused: `new` returns `EndpointNotAllowed` for a `path` that is not empty and does not start with `/`, and for a joined URL that `is_loopback` refuses |
| ST-13 | `pt_store::db::Store::last_fetch_ok(&self, source: &str, request_key: &str)` | `crates/store/src/pit.rs` | `decisions.md` "Revision 4": the signature stays as built by D51 (architecture 6.3, R-714). The two texts are the two key columns of `fetches`, in column order, as in `NewPayload` and `FetchLog` |
| ST-13 | `pt_store::db::Store::features_known(&self, entity: &str, name: &str, known_by: Option<DateTime<Utc>>)` | `crates/store/src/pit.rs` | `decisions.md` "Revision 4": the signature of architecture 6.3 stays (unbuilt, step D57). The two texts are the first two key columns of `features`, in column order |
| ST-13 | `pt_strategy::pairs::pair_position(spreads: &[f64], mu: f64, sd: f64, entry: f64)` | `crates/strategy/src/pairs.rs` | `decisions.md` "Revision 6": the signature stays as built by H29 (architecture 6.5, R-813). The three numbers are the formation mean, the formation standard deviation and the entry multiple, in the order of the rule `abs(S - mu) > entry * sd`. Swapped arguments are not refused; the one caller is `PairsGgr::signals` in the same file. The owner may overturn |
| ST-35 | `crates/alpaca/src/endpoints.rs` | `crates/alpaca/src/endpoints.rs` | Outside the scanned crates; ST-23 already governs it |
| ST-35 | `pt_core::loopback::is_loopback` | `crates/core/src/loopback.rs` | Outside the scanned crates; holds the two scheme prefixes with the two loopback host names it compares against, no remote host |
