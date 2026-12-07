# frontier-research: architecture

Stage 3 of the design. Extends `docs/design/paper-trader/`, `docs/design/paper-trader-fixes/` and `docs/design/codebase-audit/`. Anything not listed here is unchanged. Code state: `main` at `bb699fa`. Inputs: the digest (S1 to S169, K01 to K1778), `standards.md`, `decisions.md` (Q1 to Q8 and "Assumptions").

Revision 1 (2026-12-06, `decisions.md` "Revision 1"): closes the 44 logged requirement gaps of chains `skeleton`, `skeleton-text`, `skeleton-config`, `skeleton-store-schema`, `skeleton-model`, `core-view`, `text-terms` and one plan defect of steps X02 and S03. Changed: 3 (budget), 6.1 to 6.4, 6.6, 6.7, 6.8 (`clean`, `novelty`), 6.9 (`data_block`), 6.13 and 6.14 (new), D-136, D-167 to D-176 (new), 8.3. Code state of the built chains: branches `chain/frontier-research/<chain>` at 2026-12-06.

Revision 2 (2026-12-06, `decisions.md` "Revision 2", with the M23 defect of R-831 against R-832 added by the coordinator during the revision): resolves the defects that stopped steps X02, C22, C25 and M23. Changed: 5 (rows A, E; the dependency table), 6.1 (`loopback`), 6.2 (`tools.bocpd_lambda`; the validation functions), 6.5 (derives of the changepoint types), 6.8 (`regime`), 6.11, 6.15 (new), D-152, D-159, D-177 to D-180 (new), 11 (Q-R3, answered by the owner: option A), 5, 6.6, 6.9, 6.10 (the view loader, D-185). It also closes the 23 lines of `.devteam/state/gaps/frontier-research.md` logged after revision 1 (steps D50, C22, C25, M23, X02, H21): 6.2 (source key rules, error text, `model.endpoint`, `model.path`), 6.3 (`bundles.body`), 6.5 (`quintile`, `demean_unit_gross`), D-181 to D-184 (new). Code state: `chain/frontier-research/skeleton-model` at `94b7427`, `chain/frontier-research/config-sources` at `11c357d`.

## 1. Scope

A scheduled ingest phase stores filings, fundamentals, macro series, events and headlines with their receive time, and derives sanitised documents and point-in-time features from them. Sixteen strategy tools (two landed, fourteen new) and eight read-only query tools are offered to a local model, whose only output is one validated allocation over owner-allowlisted strategy IDs plus cash, recorded once per session and traded only through the landed decision path. A forward-only evaluation scores the recorded allocations against deterministic baselines.

## 2. Sources

### 2.1 Digest items used

| Items | Determine |
| --- | --- |
| S1-X13, S1-R65, S1-R30, S65-X01, S65-X02, S65-X03 | Append-only receipt, corrections as new rows, the strict publication-time rule, late-not-early timestamp defaults |
| S157-X09, S157-X10, S157-X11, S157-F02 | The date-bounded data interface of the tools; one access rule for research and assessment |
| S154-X27, S156-I25, S9-X20, S9-D108, S2-R27 | The model proposes; independent modules decide; owner approval before paper |
| S1-X07, S24-X003, S154-X06, S154-X11, S65-R49, S65-F03, S155-R18 | Forward-only evidence after the training cutoff; the randomised-future replay check |
| S1-C22, S2-C18, S65-R72, S155-D06, S157-X12, S154-X08 | Seeds, alpha against baselines, trial registration, token count and latency |
| S155-X08, S155-X09, S154-X12, S144-X06 | T+1 execution, point-in-time universe |
| S5-F02, S5-D01 | `tsmom-combo-v1` |
| S13-F03, S13-F04 | `sma10-v1` |
| S132-F01, S132-D06, S132-D07, S132-X02, S132-R22, S132-C04, S132-I02 | `trend-ema-v1` |
| S134-D009, S134-R037, S134-F04 | `xsmom-v1` |
| S147-D12, S147-D13, S147-F101, S147-F103, S147-F106 | `erc-v1` |
| S169-F02, S169-C063 to S169-C068, S169-R084 | `pairs-ggr-v1` |
| S143-D03, S143-X01, S143-F03, S143-F04, S143-F06, S143-F13 to S143-F23, S143-C01, S143-C05, S143-R25 | The `regime` tool |
| S149-F023, S149-F026, S149-F029, S149-F040, S149-F118, S149-D10, S149-D17, S149-D19, S149-D20, S149-D22, S149-D23, S149-D28, S149-D29, S149-D35, S149-I02, S149-I03, S149-I06, S149-C11 | The five `alpha101-*` tools |
| S163-D11, S163-F11, S163-X05, S163-D08, S163-R051, S163-X09, S163-X10 | `gpa-v1` |
| S165-F01, S165-F02, S165-X03, S165-X04, S165-X05, S165-D11, S165-R34, S165-C013, S165-R40, S165-I03 | `lazy-prices-v1` and the filing sanitiser |
| S167-F05, S167-F06, S167-D09, S167-F10, S167-F23, S167-F24, S167-X23, S167-F25, S167-R054, S167-X01, S167-X04, S167-X06, S167-X09, S167-X11, S167-X15, S167-X16, S167-F13, S167-C033, S167-C012 | `sestm-v1`, article novelty |
| S122-F02, S122-C19, S139-F02, S82-F24, S82-F05 | The `vol_state` tool; no new sizing rule (D-141) |
| S1-D51, S2-R23, S2-R24, S2-R33 | Free official sources; owner-only steps |
| S2-R02, S2-R05, S2-X03, S1-R57, S1-R56, S1-X15, S1-X08, S1-X16, S2-R07, S2-R08 | Fixed owner decisions carried over |
| S160-F01, S158-D13, S24-F007 | Section 12 only (later phase) |

### 2.2 Conflicts

Every `conflicts.md` entry whose Items column names an item of 2.1, with the `decisions.md` Q8 rule applied. "Rule n" is the n-th line of Q8. No entry is unresolved.

| Conflict | Rule | Resolution |
| --- | --- | --- |
| K05, K12 | Rule 1 | Landed decisions stand (D-162) |
| K13 | Rule 5 | The referent of a reported number is not used (D-154) |
| K23, K24, K25, K27, K28, K30, K31, K33, K967, K1398, K1480 | Rule 2 | The landed EWMA kernel, lag and 10% portfolio target stay; no second sizing rule (D-141) |
| K32, K35, K1441 | Rule 3, rule 6 | `trend-ema-v1` (D-144) |
| K34, K1450 | Rule 4, rule 6 | `xsmom-v1` (D-145) |
| K195 | Rule 6 | `sma10-v1` (D-143) |
| K49, K391, K1625 | Rule 3 | Evidence only strictly after the later of cutoff and deployment (D-153) |
| K794 | Rule 3 | The replay check randomises every record at or after the cut (D-153) |
| K1503, K1504, K1505, K1506, K1507, K1508, K1509 | Rule 4, rule 6 | `regime` tool (D-152) |
| K1531, K1602, K1604, K1605 | Rule 5 | Contradictions inside reported harnesses are not used (D-161) |
| K1547, K1551, K1552, K1576 | Rule 3, rule 4, rule 6 | Alpha subset (D-148) |
| K1561, K1566 | Rule 4, rule 6 | `erc-v1` (D-146) |
| K1626 | Rule 1 | One trial per agent configuration, deflated by the landed DSR (D-154) |
| K1686, K1687 | Rule 1 (Q4a), rule 5 | `gpa-v1` (D-149) |
| K1727, K1728, K1729, K1730, K1744 | Rule 1 (Q4), rule 4 | `lazy-prices-v1` (D-150) |
| K1745, K1746, K1749, K1750, K1752, K1761 | Rule 1 (Q4), rule 3, rule 4, rule 6 | `sestm-v1` and novelty (D-151) |
| K1774 | Rule 6 | `pairs-ggr-v1` (D-147) |
| K206, K375, K1413, K1511, K1590, K1190, K1661, K47, K1478, K1708, K1762, K1773, K73, K1587, K1606 | Rule 1 | Resolved in `decisions.md` Q4, Q4a, Q8 and "Assumptions"; they name no item of 2.1 |

### 2.3 Gaps

| Gap | Handling |
| --- | --- |
| The digest holds no wire format of SEC EDGAR, FRED, an FOMC calendar or Alpaca news | D-130: no format is built in; each source is a config entry with a request template and a field mapping; `trader ingest probe` prints a response's shape; the owner writes the mappings (section 9) |
| The digest names no inference server product and no wire format | D-131: section 6.7 defines the wire format; `trader agent doctor` tests a server against it (section 9) |
| S167 pre-processing uses lexical databases that are not in the digest | D-136 |

## 3. Constraints

| Constraint | Source |
| --- | --- |
| Rust only; no Python; no ML runtime; no async runtime; SQLite only; no Parquet | S2-R02, S2-R05, S1-R57; `decisions.md` Q2, Q5; ST-37 |
| Alpaca paper only; whole shares; gross at most 1.0; the five stages and the first-order flow unchanged | S2-X03; `decisions.md` "Assumptions" |
| No source file of `pt-live`, `pt-gate`, `pt-risk`, `pt-portfolio`, `pt-engine`, `pt-vector`, `pt-shadow`, `pt-ops` or `pt-mock-alpaca` changes | D-126 |
| The run tick stays `trader run --if-due` every fifteen minutes; no daemon | `decisions.md` Q2 |
| With `[ingest] enabled = false` and `[agent] enabled = false` (the defaults) every landed command sends the same requests, writes the same rows and prints the same text as at `bb699fa` | `decisions.md` "Assumptions" |
| A config file without the new sections keeps its `config_hash` | D-137 |
| Model endpoint on loopback only; every HTTP client has a total timeout; every outbound host is in config | `decisions.md` Q5; ST-29, ST-35, ST-44 |
| No licensed text, no model weights and no real key in the repository; fixtures synthetic | `decisions.md` Q3, Q5; ST-45, ST-46 |
| New dependencies: none outside the workspace. `pt-calendar` gains `chrono-tz`, already in the lock file | `Cargo.toml` |
| Budgets: `T0_BUDGET=180` s, `T1_BUDGET=600` s; step target 150 lines, maximum 400 | `.devteam/config` |
| Performance: section 8.3 | D-156 |

## 4. Later phase

Not built by this design; sections 6 to 8 do not cover it. Section 12 records the specification.

## 5. Components

Letters of landed components stay. New letters: S, T, U, X, Y. `Z` is guardrails.

| Prefix | Component | Kind | Change | Owned files touched |
| --- | --- | --- | --- | --- |
| W | Workspace, `pt-archtest` | effectful (reads the tree) | Five crates added to the member list; boundary rules for them; the second lint exemption | `Cargo.toml`, `Cargo.lock`, `crates/archtest/tests/{members,boundaries,lint_exemptions}.rs` |
| A | `pt-core` | pure | `FeatureName`, `AdjBar`, `FeaturePoint`; two default methods on `HistoryView`; `MemoryView` setters; `loopback::is_loopback` (revision 2) | `crates/core/src/{view,error,loopback,lib}.rs`, `crates/core/tests/` |
| B | `pt-calendar` | pure | `session_cut`, `counting_session`, `decision_session` | `crates/calendar/src/{cut,lib}.rs`, `crates/calendar/Cargo.toml`, `crates/calendar/tests/` |
| C | `pt-config` | pure, except `load` and `secrets` | Sections `[ingest]`, `[[sources]]`, `[model]`, `[agent]`, `[tools]`, `[[stocks]]`; hash rule; source secrets | `crates/config/src/{config,hash,secrets,sources,agent}.rs`, `crates/config/src/lib.rs`, `crates/config/tests/`, `config/` |
| D | `pt-store` | effectful | Migrations 0007 and 0008; modules `pit` and `agent` | `crates/store/migrations/`, `crates/store/src/{db,pit,agent,lib}.rs`, `crates/store/tests/` |
| E | `pt-alpaca` | effectful | `is_loopback` made public (E42); from revision 2 it is a re-export of `pt_core::loopback::is_loopback` (E43) | `crates/alpaca/src/endpoints.rs`, `crates/alpaca/Cargo.toml`, `crates/alpaca/tests/` |
| G | `pt-data` | effectful | `derive`, `sestm_fit`, `universe_snapshot`; `StoreView` serves adjusted bars and features | `crates/data/src/{derive,sestm_fit,snapshot,view,lib}.rs`, `crates/data/Cargo.toml`, `crates/data/tests/` |
| H | `pt-strategy` | pure | Fourteen strategies, shared rank and alpha operators, the registry | `crates/strategy/src/` (new files and `lib.rs`), `crates/strategy/tests/` |
| M | `pt-stats` | pure | `changepoint` | `crates/stats/src/{changepoint,lib}.rs`, `crates/stats/tests/` |
| V | `pt-validate` | effectful | Registry lookup in `Setup::build`; the biased label; `agent_eval` | `crates/validate/src/{runner,agent_eval,lib}.rs`, `crates/validate/Cargo.toml`, `crates/validate/tests/` |
| R | `pt-cli`, `deploy/` | effectful | Commands `ingest`, `agent`, `tools`; the three new steps of `run`; strategy selection | `crates/cli/src/`, `crates/cli/Cargo.toml`, `crates/cli/tests/`, `deploy/` |
| S | `pt-sources` (`crates/sources`), new | effectful, except `extract.rs`, `template.rs` | Transports, request templates, the extractor, the tick, the probe | `crates/sources/` |
| T | `pt-text` (`crates/text`), new | pure | Cleaning, markup removal, tokens, term frequency, cosine, novelty, SESTM | `crates/text/` |
| U | `pt-agent` (`crates/agent`), new | pure files of `standards.md` section 3; `context.rs` pure; `run.rs`, `tools.rs`, `store_view.rs`, `stored.rs` effectful | Agent ID, bundle, prompt, tool specifications and handlers, proposal parser, blend strategy, the propose loop, bundle verification | `crates/agent/` |
| X | `pt-model` (`crates/model`), new | effectful | Wire types, the loopback client | `crates/model/` |
| Y | `pt-mock-model` (`crates/mock-model`), new | effectful (test double) | Scripted model server | `crates/mock-model/` |
| Z | Guardrails | effectful | Archtests of ST-33 to ST-35, ST-38 to ST-40, ST-44 to ST-46; `deny.toml` bans; mutation file list | `crates/archtest/tests/`, `deny.toml`, `.cargo/mutants.toml` |
| F, I, J, K, L, N, O, P, Q | `pt-mock-alpaca`, `pt-portfolio`, `pt-risk`, `pt-engine`, `pt-vector`, `pt-gate`, `pt-live`, `pt-shadow`, `pt-ops` | as landed | None | none |

Dependencies of the new crates (normal edges):

| Crate | Workspace crates | External crates |
| --- | --- | --- |
| `pt-sources` | `pt-core`, `pt-config`, `pt-store`, `pt-alpaca` | `ureq`, `serde_json`, `sha2`, `chrono`, `chrono-tz`, `csv`, `thiserror`; dev: `tiny_http`, `tempfile`, `pt-mock-alpaca` |
| `pt-text` | none | `thiserror` |
| `pt-model` | `pt-core` (`loopback::is_loopback` only; D-177) | `ureq`, `serde_json`, `rust_decimal`, `thiserror`; dev: `pt-mock-model` |
| `pt-mock-model` | none | `tiny_http`, `serde_json` |
| `pt-agent` | `pt-core`, `pt-calendar`, `pt-config`, `pt-store`, `pt-text`, `pt-strategy`, `pt-stats`, `pt-model`. Not `pt-data` (D-185) | `serde_json`, `sha2`, `rust_decimal`, `chrono`, `thiserror`; dev: `pt-mock-model`, `pt-data` (from step U21, under `[dev-dependencies]` only) |

Added edges of landed crates: `pt-alpaca` to `pt-core` (revision 2, E43); `pt-data` to `pt-text`, `pt-calendar`; `pt-store` to `sha2`, `serde_json`; `pt-validate` to `pt-agent`, `serde_json`; `pt-cli` to `pt-sources`, `pt-agent`, `pt-model`; `pt-calendar` to `chrono-tz`. Tested boundaries (`crates/archtest/tests/boundaries.rs`): `pt-text` depends on no workspace crate; `pt-agent` and `pt-model` cannot reach `pt-live` or `pt-gate`; `pt-strategy` keeps its landed rule; `pt-sources` cannot reach `pt-agent`, `pt-model`, `pt-strategy`.

Reach of `pt-gate` among the dependencies of the new crates at `94b7427` (`cargo metadata`, normal edges): `pt-alpaca` depends on `pt-gate`, and `pt-data` on `pt-alpaca`; `pt-core`, `pt-calendar`, `pt-config`, `pt-store`, `pt-strategy`, `pt-stats` do not reach `pt-gate`. `pt-sources` may reach it (no rule). `pt-model` must not (D-177). `pt-agent` must not: it has no normal edge to `pt-data` or `pt-alpaca`; the caller supplies the market view (D-185). A dev-dependency is not in the closure R-681 tests.

## 6. Interfaces

Visibility is `pub` unless stated. `Result<T>` in a module means `Result<T, <Crate>Error>`.

### 6.1 `pt-core`, `pt-calendar`

```rust
// crates/core/src/view.rs
pub struct FeatureName(String);            // 1 to 40 characters of a-z, 0-9 and '_'
impl FeatureName { pub fn new(s: &str) -> Result<Self, CoreError>; pub fn as_str(&self) -> &str; }
pub struct AdjBar { pub date: NaiveDate, pub open: f64, pub high: f64, pub low: f64, pub close: f64, pub volume: f64 }
pub struct FeaturePoint { pub value: f64, pub period: String, pub available_at: DateTime<Utc> }
pub trait HistoryView {
    fn adj_closes(&self, symbol: &Symbol, asof: NaiveDate, max: usize) -> Vec<(NaiveDate, f64)>;   // unchanged
    /// Fully adjusted bars on or before `asof`, oldest first, at most `max`. Default: empty.
    fn adj_bars(&self, symbol: &Symbol, asof: NaiveDate, max: usize) -> Vec<AdjBar> { Vec::new() }
    /// The feature point with the greatest `available_at` strictly before `before`. Default: None.
    fn feature(&self, symbol: &Symbol, name: &FeatureName, before: DateTime<Utc>) -> Option<FeaturePoint> { None }
}
impl MemoryView { pub fn push_adj_bar(&mut self, symbol: &Symbol, bar: AdjBar); pub fn push_feature(&mut self, symbol: &Symbol, name: &FeatureName, point: FeaturePoint); }
// crates/core/src/error.rs: new variant CoreError::InvalidFeatureName(String), text "invalid feature name: {0}"

// crates/calendar/src/cut.rs
/// 16:00 America/New_York on `date`, in UTC. None when the local time does not exist.
pub fn session_cut(date: NaiveDate) -> Option<DateTime<Utc>>;
/// The first session s of `cal` with `available_at < session_cut(s)`.
pub fn counting_session(cal: &TradingCalendar, available_at: DateTime<Utc>) -> Option<NaiveDate>;
/// The last session s of `cal` with `session_cut(s) <= now`.
pub fn decision_session(cal: &TradingCalendar, now: DateTime<Utc>) -> Option<NaiveDate>;
/// The America/New_York calendar date of `at`.
pub fn new_york_date(at: DateTime<Utc>) -> NaiveDate;

// crates/core/src/loopback.rs (pure; step A16; D-177). `crates/core/src/lib.rs` gains `pub mod loopback;` in the same step.
/// True when `url` is `http://` or `https://`, then exactly the host `127.0.0.1` or `localhost`,
/// then an optional `:` with one or more ASCII digits, then the end of the text or one of `/`, `?`, `#`.
pub fn is_loopback(url: &str) -> bool;
// crates/alpaca/src/endpoints.rs (step E43): the function is removed; the line `pub use pt_core::loopback::is_loopback;` takes its place.
```

`pt-core` does not depend on `pt-calendar`: a caller passes `session_cut(asof)` as `before`. A point with `available_at == before` is not returned.

| Item | Fixed by revision 1 |
| --- | --- |
| `FeatureName` | Derives `Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash` |
| `AdjBar`, `FeaturePoint` | Derive `Debug, Clone, PartialEq`; the numeric fields stay `f64` (D-174) |
| `session_cut` | A date whose 16:00 New York time cannot be represented returns `None`; no input panics |
| `counting_session`, `decision_session` | A session whose `session_cut` is `None` is skipped: it is never returned |

| Item | Fixed by revision 2 |
| --- | --- |
| `pt_core::loopback::is_loopback` | The body of `pt_alpaca::endpoints::is_loopback` at `96ec41e`, moved unchanged. Scheme and host are compared as written (no case folding). The authority is the text up to the first `/`, `?` or `#`; an authority holding `@` is refused. The host is the authority up to its first `:`; the rest is the port: an empty port or one holding a character that is not an ASCII digit is refused; the port is not range-checked. No other host is accepted (`127.0.0.2`, `[::1]`, `localhost.example`) |
| The one definition | `fn is_loopback` occurs in `crates/core/src/loopback.rs` and in no other file under `crates/*/src`. `pt_alpaca::endpoints::is_loopback` is the same function under its landed path; `Endpoints::with_overrides` calls it as before |
| Callers | `pt-model` (`client.rs`, X02) and `pt-sources` (`transport.rs`, S03) call `pt_core::loopback::is_loopback`; code of `pt-alpaca` and its tests keep the `pt_alpaca::endpoints` path |
| Purity | `loopback.rs` reads its argument only: no I/O, no name resolution, no `std::net` item (ST-08 by the directory rule of `crates/core/src`) |

### 6.2 `pt-config`

New keys. Every section is optional; `deny_unknown_fields` stays on every table.

| Key | Type | Default | Rule |
| --- | --- | --- | --- |
| `ingest.enabled` | bool | `false` | |
| `ingest.user_agent` | string | `""` | Required non-empty when a source has `transport = "http"` |
| `ingest.timeout_secs` | integer | `30` | 1 to 300 |
| `ingest.max_body_bytes` | integer | `20000000` | At least 1 |
| `ingest.time_zone_default` | string | `"America/New_York"` | Only this value is accepted (S65-X03) |
| `sources[].name` | string | none | 1 to 32 characters of a-z, 0-9, `_`; unique |
| `sources[].transport` | `"http"`, `"alpaca"`, `"file"` | none | |
| `sources[].host` | string | `""` | Required for `http`: scheme `https`, a host, no path; forbidden otherwise |
| `sources[].request` | string | none | Path and query for `http` and `alpaca`: starts with `/`. A file path for `file`: not empty. Placeholders: `{symbol}`, `{cik}`, `{series}`, `{from}`, `{to}`; any of the five may occur in any source, more than once; a `{` that does not open one of the five names closed by `}` is refused (D-182) |
| `sources[].for_each` | `"once"`, `"symbol"`, `"stock"`, `"series"`, `"record"` | `"once"` | `record` fetches one body per stored record of `sources[].of` that has none |
| `sources[].of` | string | `""` | Required for `for_each = "record"`: the name of another source of the file, earlier or later, not the source itself; its field `document_url` gives the request |
| `sources[].series` | list of strings | `[]` | Required non-empty for `for_each = "series"` |
| `sources[].format` | `"json_rows"`, `"json_columns"`, `"csv"`, `"document"` | none | |
| `sources[].record_kind` | `"observation"`, `"filing"`, `"fundamental"`, `"headline"`, `"event"`, `"document"` | none | `document` only with `format = "document"` |
| `sources[].rows` | string | `""` | JSON pointer (RFC 6901) to the row array (`json_rows`) or to the object of parallel arrays (`json_columns`): empty (the whole body) or starting with `/`, for every format |
| `sources[].fields` | table of string to string | `{}` | Normalised field name to JSON pointer relative to a row, or to a CSV column name. `external_id` and `published_at` are required for every format except `document` |
| `sources[].min_interval_minutes` | integer | `60` | At least 15 |
| `sources[].max_requests_per_minute` | integer | `60` | At least 1 |
| `sources[].auth_header`, `sources[].secret` | string | `""` | Both or neither: the error names the missing one; `secret` names a key of `[sources]` in the secrets file |
| `sources[].lookback_days` | integer | `7` | Fills `{from}`; `{to}` is the tick's New York date |
| `stocks[].symbol`, `stocks[].cik`, `stocks[].sic` | string, string, integer | none | `symbol` must be in `[[universe]]`; `cik` 1 to 10 digits; unique symbols |
| `model.endpoint` | string | `""` | Required (not empty) when `agent.enabled`. `parse` does not check the host: `ModelClient::new` refuses an endpoint that is not loopback (R-836, D-181) |
| `model.path` | string | `"/v1/chat/completions"` | Starts with `/`, so the empty text is refused |
| `model.name`, `model.weights_sha256` | string | `""` | Required when `agent.enabled`; the hash is 64 hex characters |
| `model.training_cutoff` | string `"YYYY-MM-DD"` | none | Required when `agent.enabled`; an unquoted TOML date or a text that is not a calendar date is `ConfigError::Parse` (D-169) |
| `model.temperature` | decimal | `0` | 0 to 2 |
| `model.seeds` | list of integers | `[1, 2, 3]` | 1 to 8 distinct values, each from 0 to 9223372036854775807; the first is the primary seed (D-169) |
| `model.max_tokens` | integer | `1024` | 1 to 8192 |
| `model.timeout_secs` | integer | `120` | 1 to 600 |
| `agent.enabled` | bool | `false` | |
| `agent.tools` | list of strings | `[]` | Each a registry ID (6.5); non-empty when enabled |
| `agent.max_tool_calls` | integer | `8` | 0 to 32 |
| `agent.max_bundle_bytes` | integer | `60000` | 1000 to 1000000 |
| `agent.max_text_chars` | integer | `400` | 50 to 4000; cap of one headline in the bundle |
| `agent.price_sessions` | integer | `21` | 1 to 252 |
| `agent.signoff_min_sessions` | integer | `63` | At least 1 |
| `agent.signoff_max_invalid_fraction` | decimal | `0.05` | 0 to 1 |
| `tools.trend_ema_alpha` | decimal | `0.2` | In (0, 1) |
| `tools.trend_ema_months` | integer | `36` | 12 to 120 |
| `tools.pairs_count` | integer | `20` | 1 to 100 |
| `tools.pairs_entry_sigmas` | decimal | `2` | Greater than 0 |
| `tools.sestm_words_per_side` | integer | `50` | 1 to 500 |
| `tools.sestm_kappa_quantile` | decimal | `0.90` | In [0, 1) |
| `tools.sestm_lambda` | decimal | `5` | Greater than 0 |
| `tools.sestm_min_articles` | integer | `2000` | At least 10 |
| `tools.sestm_long_short` | integer | `50` | At least 1 |
| `tools.bocpd_lambda` | decimal | `250` | At least 1 (D-179) |
| `tools.bocpd_a`, `tools.bocpd_b` | decimal | `1`, `0.0001` | Each greater than 0 |
| `tools.doc_max_chars` | integer | `2000000` | At least 1000; cap of one sanitised document |

```rust
// crates/config/src/sources.rs: IngestCfg, SourceCfg, StockCfg and their enums; crates/config/src/agent.rs: ModelCfg, AgentCfg, ToolsCfg
// crates/config/src/config.rs: Config gains pub ingest, sources, stocks, model, agent, tools
// crates/config/src/secrets.rs
pub fn load_source_secrets(env: &BTreeMap<String, String>) -> Result<BTreeMap<String, Secret>, ConfigError>;   // table [sources] of PT_SECRETS_FILE; absent file or table gives an empty map
```

Rust form of the new keys (D-169):

| Item | Rust |
| --- | --- |
| Structs | `pt_config::sources::{IngestCfg, SourceCfg, StockCfg}`, `pt_config::agent::{ModelCfg, AgentCfg, ToolsCfg}`; every field is `pub` and named as its TOML key (`cfg.agent.max_tool_calls`, `cfg.model.seeds`, `cfg.sources[0].for_each`); derive `Debug, Clone, PartialEq, Eq` |
| Enums of `pt_config::sources` | `Transport { Http, Alpaca, File }`, `ForEach { Once, Symbol, Stock, Series, Record }`, `Format { JsonRows, JsonColumns, Csv, Document }`, `RecordKind { Observation, Filing, Fundamental, Headline, Event, Document }`; `serde(rename_all = "snake_case")`; derive `Debug, Clone, Copy, PartialEq, Eq`; `ForEach` also derives `Default` (`Once`) |
| Integer keys | `u64`: `ingest.max_body_bytes`, `agent.max_bundle_bytes`, `tools.doc_max_chars`, each element of `model.seeds`. `u32`: every other integer key, `stocks[].sic` included |
| Decimal keys | `rust_decimal::Decimal`; the default `model.temperature` prints `0` |
| `model.training_cutoff` | `Option<NaiveDate>` |
| String lists, `sources[].fields` | `Vec<String>`, `BTreeMap<String, String>` |
| Narrowing | A caller that needs `usize` or `i64` converts with `try_from`; a failure is the caller's `Invalid` variant. `model.seeds` to `i64` cannot fail after `parse` (R-704) |

Validation of the new sections (D-178). `config::parse` returns `ConfigError::Invalid` only through the private function `validate` of `crates/config/src/config.rs`.

```rust
// crates/config/src/sources.rs: step C22 adds the function with the `[[sources]]` checks of R-701; C32 adds the checks of R-891 to the same entry loop; C23 appends the `[ingest]` checks, C24 the `[[stocks]]` checks
pub(crate) fn validate(cfg: &Config) -> Result<(), ConfigError>;
// crates/config/src/agent.rs: step C25 adds the function with the `[model]` checks; C26 appends the `[agent]` checks, C27 the `[tools]` checks
pub(crate) fn validate(cfg: &Config) -> Result<(), ConfigError>;
// crates/config/src/config.rs, private fn validate: the last two statements before `Ok(())`, in this order
//     crate::sources::validate(cfg)?;     // added by step C22
//     crate::agent::validate(cfg)?;       // added by step C25, on the line after the one of C22
```

| Item | Rule |
| --- | --- |
| Order of checks | The landed checks; then `[[sources]]` entries in file order, `[ingest]`, `[[stocks]]`; then `[model]`, `[agent]`, `[tools]`. The first failure is returned (R-890) |
| Error kind | A rule of the key table is checked by these two functions, never by a serde hook: a broken rule is `Invalid`. A wrong TOML type, an unknown key, a negative integer and the two `model.training_cutoff` cases of D-169 stay `Parse` |
| Error text (D-182) | An `Invalid` of a `[[sources]]` rule holds `sources[<name>].<key>` with the name as written in the file (`sources[a].host`, `sources[A b].name`, `sources[].name`, `sources[a].of`, `sources[a].secret`, `sources[a].request`); a required field holds `sources[<name>].fields.<field>`. The other sections hold `ingest.<key>`, `stocks`, `model.<key>`, `agent.<key>`, `tools.<key>` |
| Order inside one entry | Not specified: when one `[[sources]]` entry breaks two rules, either key may be named. Between entries and between sections the order above holds |
| Edits of `config.rs` | C22 adds one line, C25 adds one line; C23, C24, C26, C27, C32 change no line of `config.rs` |
| Chain order | `config-agent` is after `config-sources`: the two call lines are adjacent lines of one function |

`config_hash`: the canonical text gains one line per new key whose value differs from its default, after the landed lines, in the order of the table above; `sources[]` and `stocks[]` contribute lines in file order only when the list is non-empty (D-137).

### 6.3 `pt-store`

Migration `0007_pit.sql`: tables `payloads`, `fetches`, `records`, `documents`, `features`, `universe_snapshots`, `text_models`. Migration `0008_agent.sql`: tables `bundles`, `model_calls`, `proposals`. All `STRICT`, each with a no-update and a no-delete trigger (ST-33). Instants are RFC 3339 UTC with `Z` (ST-03).

| Table | Columns | Key |
| --- | --- | --- |
| `payloads` | `sha256`, `source`, `request_key`, `received_at`, `body` BLOB | `sha256` |
| `fetches` | `id`, `source`, `request_key`, `started_at`, `status` INTEGER (0 for a transport failure), `sha256` NULL, `error` NULL | `id` |
| `records` | `id`, `source`, `kind`, `external_id`, `entity`, `published_at` NULL, `received_at`, `available_at`, `backfilled` 0 or 1, `payload_sha256`, `content_sha256`, `fields_json` | `id`; UNIQUE (`source`, `kind`, `external_id`, `content_sha256`) |
| `documents` | `id`, `record_id`, `sanitizer_version`, `text`, `text_sha256`, `truncated`, `duplicate_of` NULL, `stale` NULL, `available_at`, `computed_at` | `id`; UNIQUE (`record_id`, `sanitizer_version`) |
| `features` | `id`, `entity`, `name`, `version`, `period`, `value` REAL, `available_at`, `computed_at`, `inputs_sha256` | `id`; UNIQUE (`entity`, `name`, `version`, `period`, `inputs_sha256`) |
| `universe_snapshots` | `date`, `symbol`, `kind` (`etf`, `stock`), `tradable` | (`date`, `symbol`) |
| `text_models` | `id`, `name`, `version`, `fitted_through`, `params_json`, `body_json`, `n_articles`, `created_at` | `id`; UNIQUE (`name`, `version`, `fitted_through`) |
| `bundles` | `sha256`, `agent_id`, `session`, `cut_at`, `created_at`, `version`, `body` BLOB | `sha256` |
| `model_calls` | `id`, `agent_id`, `session`, `seed`, `turn`, `bundle_sha256`, `prompt_sha256`, `request_json`, `response_json` NULL, `status` (`ok`, `http_error`, `timeout`, `malformed`), `prompt_tokens`, `completion_tokens`, `latency_ms`, `created_at` | `id` |
| `proposals` | `id`, `agent_id`, `session`, `seed`, `bundle_sha256`, `status` (`valid`, `invalid`, `error`), `reason` NULL, `allocation_json` NULL, `allocatable_json`, `created_at` | `id`; UNIQUE (`agent_id`, `session`, `seed`) |

```rust
// crates/store/src/pit.rs
pub struct NewPayload<'a> { pub sha256: &'a str, pub source: &'a str, pub request_key: &'a str, pub received_at: DateTime<Utc>, pub body: &'a [u8] }
pub struct FetchLog<'a> { pub source: &'a str, pub request_key: &'a str, pub started_at: DateTime<Utc>, pub status: u16, pub sha256: Option<&'a str>, pub error: Option<&'a str> }
pub struct NewRecord { pub source: String, pub kind: RecordKind, pub external_id: String, pub entity: String, pub published_at: Option<DateTime<Utc>>, pub received_at: DateTime<Utc>, pub payload_sha256: String, pub fields: BTreeMap<String, String> }
pub struct RecordRow { pub id: i64, /* the columns of `records` */ }
pub struct PutStats { pub inserted: usize, pub duplicates: usize }
pub struct RecordQuery<'a> { pub kind: RecordKind, pub entity: Option<&'a str>, pub cut: DateTime<Utc>, pub available_from: Option<DateTime<Utc>>, pub limit: u32 }
impl Store {
    pub fn put_payload(&self, p: &NewPayload) -> Result<bool>;                 // false when the hash is stored already
    pub fn log_fetch(&self, f: &FetchLog) -> Result<i64>;
    pub fn last_fetch_ok(&self, source: &str, request_key: &str) -> Result<Option<DateTime<Utc>>>;   // latest status 200
    pub fn payload(&self, sha256: &str) -> Result<Option<Vec<u8>>>;
    pub fn put_records(&self, rows: &[NewRecord]) -> Result<PutStats>;         // one transaction
    pub fn records_before(&self, q: &RecordQuery) -> Result<Vec<RecordRow>>;   // available_at < cut; ordered by available_at, id
    pub fn records_without_document(&self, sanitizer_version: u32) -> Result<Vec<RecordRow>>;
    pub fn put_document(&self, d: &NewDocument) -> Result<bool>;
    pub fn documents_before(&self, q: &DocumentQuery) -> Result<Vec<DocumentRow>>;   // available_at < cut and computed_at <= known_by
    pub fn put_features(&self, rows: &[NewFeature]) -> Result<PutStats>;       // one transaction
    pub fn features_known(&self, entity: &str, name: &str, known_by: Option<DateTime<Utc>>) -> Result<Vec<FeatureRow>>;   // every version; ordered by available_at, id
    pub fn put_universe_snapshot(&self, date: NaiveDate, rows: &[UniverseMember]) -> Result<usize>;   // rows of a stored date are not replaced
    pub fn universe_on(&self, date: NaiveDate) -> Result<Vec<UniverseMember>>;
    pub fn first_universe_date(&self) -> Result<Option<NaiveDate>>;
    pub fn put_text_model(&self, m: &NewTextModel) -> Result<bool>;
    pub fn text_model_before(&self, name: &str, session: NaiveDate, known_by: Option<DateTime<Utc>>) -> Result<Option<TextModelRow>>;   // greatest fitted_through < session
}
// crates/store/src/agent.rs
impl Store {
    pub fn put_bundle(&self, b: &NewBundle) -> Result<bool>;
    pub fn bundles(&self, agent_id: Option<&str>) -> Result<Vec<BundleRow>>;
    pub fn log_model_call(&self, c: &NewModelCall) -> Result<i64>;
    pub fn model_calls(&self, agent_id: &str) -> Result<Vec<ModelCallRow>>;
    pub fn put_proposal(&self, p: &NewProposal) -> Result<bool>;               // false when (agent_id, session, seed) is stored
    pub fn proposals(&self, agent_id: &str) -> Result<Vec<ProposalRow>>;       // ordered by session, seed
    pub fn effective_allocation(&self, agent_id: &str, seed: i64, asof: NaiveDate) -> Result<Option<ProposalRow>>;   // latest valid row with session <= asof
}
```

Constraints (D-171). Migration 0007 is as built by D61 and D62; migration 0008 follows the same rules.

| Kind | Migration 0007 | Migration 0008 |
| --- | --- | --- |
| Foreign key | `documents.record_id` to `records(id)`; `documents.duplicate_of` to `documents(id)`. No other: `records.payload_sha256` and `fetches.sha256` carry none | None |
| `CHECK` on a 0 or 1 column | `records.backfilled`, `documents.truncated`, `universe_snapshots.tradable`: `IN (0, 1)`; `documents.stale`: `INTEGER`, NULL or `IN (0, 1)` | none (no such column) |
| `CHECK` on a count | `fetches.status >= 0`, `text_models.n_articles >= 0` | `model_calls.turn >= 0`, `model_calls.prompt_tokens >= 0`, `model_calls.completion_tokens >= 0`, `model_calls.latency_ms >= 0` |
| `CHECK` on a listed text value | `universe_snapshots.kind IN ('etf', 'stock')`. `records.kind` carries none | `model_calls.status IN ('ok', 'http_error', 'timeout', 'malformed')`; `proposals.status IN ('valid', 'invalid', 'error')` |
| NULL | Only the columns marked NULL in the table above; every other column is `NOT NULL` | The same |
| Body column | `payloads.body` is `BLOB` | `bundles.body` is `BLOB NOT NULL`, as built by D50. `NewBundle.body` is `&[u8]` and `BundleRow.body` is `Vec<u8>`: the UTF-8 bytes of the text of `bundle::build`; `verify_bundles` compares bytes (D-183) |
| Trigger | `<table>_no_update` and `<table>_no_delete`, each `SELECT RAISE(ABORT, '<table> is append-only')`; the text `<table> is append-only` is part of `StoreError::to_string()` of the refused call | The same |

`Store::execute_raw` runs one statement that returns no row and gives the count of changed rows; a statement that returns a row is an error. A test reads a row with its own `rusqlite` connection or through a repository function.

```rust
// crates/store/src/pit.rs, declared by the step that adds NewRecord (D-170)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecordKind { Observation, Filing, Fundamental, Headline, Event, Document }
impl RecordKind { pub fn as_str(self) -> &'static str;   pub fn parse(text: &str) -> Option<RecordKind>; }   // "observation", "filing", "fundamental", "headline", "event", "document"
```

`RecordKind` in `NewRecord`, `RecordRow`, `RecordQuery` and in `pt_agent::toolspec::ToolCall::Records` is `pt_store::pit::RecordKind`. `pt-store` does not depend on `pt-config`; `pt_sources::extract` maps `pt_config::sources::RecordKind` to it, variant by variant, in a private function.

`available_at = max(published_at, received_at)`; a NULL `published_at` gives `received_at`. `backfilled = 1` when `published_at` is before the `started_at` of the source's first row in `fetches` (D-134). `content_sha256` is the SHA-256 of the canonical JSON of `fields`. `records.kind` text is the lower-case `RecordKind` name.

### 6.4 `pt-sources`, `pt-text`, `pt-data`

```rust
// crates/sources/src/error.rs, written whole by step W14 (variants and message texts: section 6.13):
// SourcesError { Template(String), Shape(String), TooLarge, Secret(String), Host(String), Path(String), UnknownSource(String), Status(u16), Transport(String), Store(String) }
// crates/text/src/error.rs, written whole by step W14: TextError { TooFewArticles, Singular, NonFinite }
// crates/sources/src/template.rs (pure)
pub fn expand(template: &str, vars: &BTreeMap<String, String>) -> Result<String>;     // percent-encodes each value; an unknown or unclosed placeholder is an error
// crates/sources/src/extract.rs (pure)
pub struct Extracted { pub rows: Vec<NewRecord>, pub rejected: Vec<Rejected> }           // Rejected { index: usize, reason: String }
pub fn extract(spec: &SourceCfg, entity: &str, body: &[u8], payload_sha256: &str, received_at: DateTime<Utc>) -> Result<Extracted>;
pub fn parse_instant(text: &str) -> Option<DateTime<Utc>>;                               // D-132
pub fn shape(body: &[u8]) -> Result<String>;                                              // keys and JSON types, no values
// crates/sources/src/transport.rs
pub struct Fetched { pub status: u16, pub body: Vec<u8> }
pub trait Transport { fn get(&self, source: &SourceCfg, request: &str) -> Result<Fetched>; }
pub struct HttpTransport;   pub struct AlpacaTransport<'a>;   pub struct FileTransport;
impl HttpTransport {
    pub fn new(cfg: &IngestCfg, secrets: BTreeMap<String, Secret>, sleeper: Arc<dyn Sleeper>) -> Result<Self>;
    /// `base_urls` maps a source name to a URL used in place of `sources[].host`; each must pass `is_loopback`, else `SourcesError::Host`.
    pub fn with_base_urls(cfg: &IngestCfg, secrets: BTreeMap<String, Secret>, sleeper: Arc<dyn Sleeper>, base_urls: BTreeMap<String, String>) -> Result<Self>;
}
impl<'a> AlpacaTransport<'a> { pub fn new(http: &'a HttpClient) -> Self; }
impl FileTransport { pub fn new(root: PathBuf) -> Self; }
// crates/sources/src/tick.rs
pub struct Transports<'a> { pub http: Option<&'a dyn Transport>, pub alpaca: Option<&'a dyn Transport>, pub file: Option<&'a dyn Transport> }   // a source whose transport is None is logged as a fetch with status 0 and counted in `errors`
pub struct SourceReport { pub name: String, pub fetched: u32, pub not_due: u32, pub payloads_new: u32, pub records_new: u32, pub duplicates: u32, pub rejected: u32, pub errors: u32 }
pub fn tick(store: &Store, cfg: &Config, transports: &Transports, clock: &dyn Clock) -> Result<Vec<SourceReport>>;
pub fn probe(cfg: &Config, transports: &Transports, source: &str, clock: &dyn Clock) -> Result<String>;   // the `shape` of the source's first request; stores nothing

// crates/text (pure). No item is re-exported from the crate root: the path is pt_text::<module>::<item>,
// modules normalize, markup, tokens, tf, novelty, sestm, error.
pub const SANITIZER_VERSION: u32 = 1;                                     // normalize.rs (step T11); stays 1 in revision 1 (D-167)
#[derive(Debug, Clone, PartialEq, Eq)] pub struct Cleaned { pub text: String, pub truncated: bool }   // normalize.rs
pub fn clean(raw: &[u8], max_chars: usize) -> Cleaned;                    // normalize.rs; Cleaned { text: String, truncated: bool }
pub fn strip_markup(html: &str) -> String;                                // markup.rs
pub fn words(text: &str) -> Vec<String>;                                  // tokens.rs
pub fn content_words(text: &str) -> Vec<String>;                          // tokens.rs: `words` without STOP_WORDS
pub type TermCounts = BTreeMap<String, u32>;
pub fn term_counts(words: &[String]) -> TermCounts;                       // tf.rs
pub fn cosine(a: &TermCounts, b: &TermCounts) -> Option<f64>;             // tf.rs; None when either is empty
pub fn novelty(doc: &TermCounts, prior: &[TermCounts]) -> f64;            // novelty.rs; a pair whose cosine is None is skipped
pub struct SestmParams { pub words_per_side: usize, pub kappa_quantile: f64, pub lambda: f64 }
pub struct SestmModel { pub words: Vec<String>, pub o_plus: Vec<f64>, pub o_minus: Vec<f64> }
pub fn sestm_fit(articles: &[(TermCounts, f64)], p: &SestmParams) -> Result<SestmModel>;   // sestm.rs
pub fn sestm_score(model: &SestmModel, doc: &TermCounts, lambda: f64) -> Option<f64>;      // None when no model word occurs

// crates/data
pub struct DeriveReport { pub documents: usize, pub duplicates: usize, pub features: usize, pub skipped: usize }
pub fn derive(store: &Store, cfg: &Config, now: DateTime<Utc>) -> Result<DeriveReport>;            // derive.rs
pub fn fit_sestm_if_due(store: &Store, cfg: &Config, session: NaiveDate, now: DateTime<Utc>) -> Result<bool>;   // sestm_fit.rs
pub fn snapshot_universe(store: &Store, cfg: &Config, date: NaiveDate) -> Result<usize>;           // snapshot.rs
// crates/data/src/view.rs: StoreView::load keeps its signature; it also loads adjusted OHLCV and, for each symbol, every feature row with computed_at <= asof (all rows when asof is None)
```

Feature names and versions: `gpa` 1, `sim_cosine` 1, `sestm_score` 1. Section 6.8 defines them.

### 6.5 `pt-strategy`, `pt-stats`

```rust
// crates/strategy/src/registry.rs
pub const IDS: [&str; 16];     // the IDs of the table below, in that order
pub struct ToolContext { pub calendar: Arc<TradingCalendar>, pub risk_free: Symbol, pub tsmom_lookbacks: Vec<u32>, pub etfs: BTreeSet<Symbol>, pub stocks: BTreeSet<Symbol>, pub financial: BTreeSet<Symbol>, pub vol: VolParams, pub params: ToolParams }
pub struct ToolParams { pub trend_ema_alpha: f64, pub trend_ema_months: u32, pub pairs_count: usize, pub pairs_entry_sigmas: f64, pub sestm_long_short: usize }
pub fn build(id: &str, ctx: &ToolContext) -> Result<Box<dyn Strategy>, StrategyError>;   // unknown id: StrategyError::Invalid("unknown strategy \"<id>\"")
pub fn kind(id: &str) -> Option<UniverseKind>;                                             // Etf or Stock
// crates/strategy/src/rank.rs
pub fn average_ranks(values: &[f64]) -> Vec<f64>;                 // 1-based, ascending, ties share the mean rank
pub fn quintile(rank: f64, n: usize) -> u8;                       // ceil(5 * rank / n), in 1..=5
// quintile, as built (D-184): the least q in 1..=4 with 5 * rank <= q * n, else 5. Total: every input gives a value in 1..=5.
// A NaN rank gives 5; n = 0 with a positive rank gives 5; a rank of 0 or less gives 1; a rank above n gives 5. Callers pass n >= 1 and 1 <= rank <= n.
pub fn demean_unit_gross(values: &BTreeMap<Symbol, f64>) -> BTreeMap<Symbol, f64>;
// demean_unit_gross, as built (D-184): no guard. Callers pass finite values (6.8: "over stocks with a finite v").
// A NaN value, or an infinite value among unequal values, makes every output NaN; the keys are kept; no input panics.
// crates/strategy/src/erc.rs
pub struct ErcWeights { pub weights: Vec<f64>, pub converged: bool }
pub fn erc_weights(cov: &[Vec<f64>]) -> ErcWeights;                // row-major square matrix; Arch 6.8 `erc-v1`
// crates/strategy/src/pairs.rs
pub fn select_pairs(indices: &BTreeMap<Symbol, Vec<f64>>, count: usize) -> Vec<(Symbol, Symbol)>;   // least SSD first; each pair in symbol order
pub fn pair_position(spreads: &[f64], mu: f64, sd: f64, entry: f64) -> i8;                            // 1, -1 or 0: the sign of the open spread after the last element
// crates/strategy/src/alpha_ops.rs: series are oldest first; a window longer than the series gives None
pub fn delay(x: &[f64], d: usize) -> Option<f64>;      pub fn delta(x: &[f64], d: usize) -> Option<f64>;
pub fn sum(x: &[f64], d: usize) -> Option<f64>;        pub fn ts_min(x: &[f64], d: usize) -> Option<f64>;     pub fn ts_max(x: &[f64], d: usize) -> Option<f64>;
pub fn correlation(x: &[f64], y: &[f64], d: usize) -> Option<f64>;    pub fn sign(x: f64) -> f64;    pub fn returns(close: &[f64]) -> Option<f64>;
// crates/strategy/src/alphas.rs
pub fn alpha_value(id: &str, bars: &[AdjBar]) -> Option<f64>;      // the raw value of one stock at the last bar; None for an unknown id or too few bars
// crates/stats/src/changepoint.rs
pub struct BocpdParams { pub lambda: f64, pub a: f64, pub b: f64, pub tail_mass: f64 }
pub struct RunLengthSummary { pub n: usize, pub map_run_length: usize, pub p_run_under_5: f64, pub expected_run_length: f64, pub predictive_vol: f64 }
pub fn bocpd(returns: &[f64], p: &BocpdParams) -> Result<RunLengthSummary, StatsError>;
// BocpdParams and RunLengthSummary derive Debug, Clone, Copy, PartialEq; every field is pub. Domain, tail drop, ties and errors: 6.8 `regime` (D-179).
```

| ID | Kind | Type and file | Parameters |
| --- | --- | --- | --- |
| `tsmom-v1` | Etf | `Tsmom`, landed | `strategy.lookback_months` |
| `bh-volscaled-v1` | Etf | `LongOnly`, landed | none |
| `tsmom-combo-v1` | Etf | `TsmomCombo`, `combo.rs` | lookbacks 1, 3, 12 |
| `sma10-v1` | Etf | `Sma10`, `sma.rs` | 10 months |
| `trend-ema-v1` | Etf | `TrendEma`, `trend_ema.rs` | `tools.trend_ema_alpha`, `tools.trend_ema_months` |
| `xsmom-v1` | Etf | `XsMom`, `xsmom.rs` | months 2 to 12 |
| `erc-v1` | Etf | `Erc`, `erc.rs` | landed `VolParams` |
| `pairs-ggr-v1` | Etf | `PairsGgr`, `pairs.rs` | `tools.pairs_count`, `tools.pairs_entry_sigmas` |
| `alpha101-006-v1`, `alpha101-009-v1`, `alpha101-012-v1`, `alpha101-023-v1`, `alpha101-101-v1` | Stock | `Alpha`, `alphas.rs`; operators in `alpha_ops.rs` | none |
| `gpa-v1` | Stock | `Gpa`, `gpa.rs` | none |
| `lazy-prices-v1` | Stock | `LazyPrices`, `lazy.rs` | none |
| `sestm-v1` | Stock | `SestmSignal`, `sestm_signal.rs` | `tools.sestm_long_short` |

Each new strategy type has `pub fn new(ctx: &ToolContext) -> Self`; `Alpha::new(id: &str, ctx: &ToolContext) -> Result<Alpha, StrategyError>`. `registry::build` wraps the strategy so that only the universe symbols of its kind (`ctx.etfs` or `ctx.stocks`) are passed to it; other symbols appear in neither `signals` nor `ineligible`, and `id` and `params_canonical` are those of the wrapped type. `params_canonical` lists every parameter as `key=value` joined by `;`. `ToolContext`, `ToolParams`, `UniverseKind` and `IDS` are written by the first strategy step; `build` and `kind` by the last.

### 6.6 `pt-agent`

```rust
// agent_id.rs (pure)
pub struct AgentSpec<'a> { pub model_name: &'a str, pub weights_sha256: &'a str, pub prompt_sha256: &'a str, pub bundle_version: u32, pub tools: &'a [String], pub temperature: Decimal, pub seeds: &'a [i64], pub max_tokens: u32, pub max_tool_calls: u32 }
pub fn agent_id(spec: &AgentSpec) -> String;      // "agent-" + the first 16 hex characters of the SHA-256 of the canonical text
// bundle.rs (pure)
pub const BUNDLE_VERSION: u32 = 1;
pub struct BundleInputs { /* section 6.9 */ }
pub fn build(inputs: &BundleInputs, max_bytes: usize) -> String;      // canonical JSON
pub fn sha256_hex(text: &str) -> String;
// store_view.rs (effectful, read-only)
pub fn load_inputs(store: &Store, cfg: &Config, agent_id: &str, allocatable: &BTreeSet<String>, session: NaiveDate, created_at: DateTime<Utc>) -> Result<BundleInputs>;
// context.rs (pure)
pub fn tool_context(cfg: &Config, calendar: Arc<TradingCalendar>) -> Result<ToolContext>;      // the one mapping from `Config` to `pt_strategy::registry::ToolContext`; used by `pt-agent`, `pt-validate` and `pt-cli`
// prompt.rs (pure)
pub const SYSTEM_PROMPT: &str;                                         // include_str!("../prompts/system-v1.txt")
pub fn data_block(label: &str, json: &str) -> String;
pub fn initial_messages(bundle_json: &str, allocatable: &BTreeSet<String>) -> Vec<Message>;
// toolspec.rs (pure)
pub enum ToolCall { ListStrategies, StrategySignals { id: String }, Bars { symbol: Symbol, sessions: u32 }, Records { kind: RecordKind, entity: Option<String>, days: u32, limit: u32 }, Features { symbol: Symbol, name: FeatureName }, Regime { symbol: Symbol }, VolState { symbol: Symbol }, UniverseList }
pub struct ToolLimits<'a> { pub tools: &'a [String], pub symbols: &'a BTreeSet<Symbol> }
pub fn definitions() -> serde_json::Value;                             // the `tools` array of 6.7
pub fn parse_call(name: &str, arguments_json: &str, limits: &ToolLimits) -> Result<ToolCall, ToolError>;
// tools.rs (effectful, read-only)
pub struct ToolEnv<'a> { pub store: &'a Store, pub cfg: &'a Config, pub view: &'a dyn HistoryView, pub allocatable: &'a BTreeSet<String>, pub session: NaiveDate, pub cut_at: DateTime<Utc>, pub created_at: DateTime<Utc> }   // `view`: D-185
pub fn execute(call: &ToolCall, env: &ToolEnv) -> String;              // canonical JSON; an error is {"error":"<text>"}
// proposal.rs (pure)
pub struct Allocation { pub weights: BTreeMap<String, Decimal>, pub cash: Decimal }
pub fn parse(text: &str, allocatable: &BTreeSet<String>) -> Result<Allocation, ProposalError>;
pub fn to_json(a: &Allocation) -> String;       pub fn from_json(s: &str) -> Result<Allocation, ProposalError>;
// blend.rs (pure)
pub struct Blend;  impl Blend { pub fn new(id: String, parts: Vec<(f64, Box<dyn Strategy>)>) -> Blend; }   impl Strategy for Blend
// stored.rs (effectful, read-only)
pub struct StoredAgent<'a>;  impl<'a> StoredAgent<'a> { pub fn new(store: &'a Store, cfg: &'a Config, agent_id: String, start: NaiveDate) -> Result<Self>; }   impl Strategy for StoredAgent<'_>
// run.rs
pub struct ProposeReport { pub agent_id: String, pub session: NaiveDate, pub outcomes: Vec<(i64, String)> }   // seed, status
/// Loads the market view of one decision. The argument is the bundle's `created_at` (D-185).
pub type ViewLoader<'a> = dyn Fn(DateTime<Utc>) -> Result<Box<dyn HistoryView>, AgentError> + 'a;
pub fn propose(store: &Store, cfg: &Config, model: &ModelClient, views: &ViewLoader, allowlist: &[String], session: NaiveDate, clock: &dyn Clock) -> Result<ProposeReport>;
pub fn verify_bundles(store: &Store, cfg: &Config) -> Result<Vec<String>>;    // rebuilds each bundle of the current agent ID from its stored `session`, `created_at` and the `allocatable` flags of its body; returns the hashes that differ
```

`ToolError` and `ProposalError` are type aliases of the one enum of `crates/agent/src/error.rs` (ST-18), written whole by step W14: `AgentError { Tool(String), Proposal(String), Model(String), Store(String), Strategy(String), Invalid(String) }`. A refused tool call is `Tool(<reason>)`; a refused proposal is `Proposal(<reason of 6.9>)`. The two aliases are `pub type ToolError = AgentError;` and `pub type ProposalError = AgentError;` in `crates/agent/src/error.rs`. Message texts: section 6.13.

`agent_id` canonical text: the temperature is written as `temperature.normalize().to_string()`, so `0.7` and `0.70` give one ID. `AgentSpec.seeds` holds `model.seeds` converted with `i64::try_from`.

Tools (the `name` of 6.7), arguments and limits:

| Name | Arguments | Refused when |
| --- | --- | --- |
| `list_strategies` | none | never |
| `strategy_signals` | `id` | `id` not in `agent.tools` |
| `bars` | `symbol`, `sessions` | symbol not in `[[universe]]`; `sessions` outside 1 to 252 |
| `records` | `kind`, `entity` (optional), `days`, `limit` | `kind` not a `RecordKind` other than `document`; `days` outside 1 to 365; `limit` outside 1 to 50; `entity` longer than 32 characters or holding a character outside `A-Z a-z 0-9 . _ -` |
| `features` | `symbol`, `name` | symbol not in `[[stocks]]`; `name` not one of 6.4 |
| `regime` | `symbol` | symbol not in `[[universe]]` |
| `vol_state` | `symbol` | symbol not in `[[universe]]` |
| `universe` | none | never |

Every string taken from a record field passes through `pt_text::normalize::clean` with `agent.max_text_chars` before it enters a bundle or a tool result. Every tool reads as of the bundle: bars with date on or before `session` and fetched at or before `created_at`; records, documents and features with `available_at < cut_at`, derived rows with `computed_at <= created_at`. Market data reaches a tool only through `env.view` (table below). An unknown tool name, an unknown argument key and a missing argument are refused. A refusal is returned to the model as `{"error":"<reason>"}` and counts as a tool call.

The market view (D-185, `decisions.md` Q-R3). `pt-agent` does not depend on `pt-data`; the caller of `propose` supplies a loader, and the caller of `execute` supplies a view.

| Item | Rule |
| --- | --- |
| `ViewLoader` | Declared in `run.rs` (step U06). A closure or function from the bundle's `created_at` to an owned view; its error is returned unchanged |
| Contract of a loader | The view answers, for every `[[universe]]` symbol and `strategy.risk_free_symbol`, `adj_closes` and `adj_bars` from the bars of feed `data.feed` in the version of each date fetched at or before the argument, and `feature` from the feature rows computed at or before the argument. `StoreView::load(store, symbols, feed, basis, Some(created_at))` meets it |
| When `propose` calls it | Once per call of `propose`, with the `created_at` of the bundle (the stored value when the bundle exists), before the bundle row is written and before the first model request. Not at all when every seed of `model.seeds` has a stored proposal (from step U26) |
| A loader error | `propose` returns `Err` with that `AgentError`; no model request is sent; no row is written to `bundles`, `model_calls` or `proposals` |
| Use of the view | The one loaded view serves every seed and every tool call of that `propose` call: it is `ToolEnv.view` |
| `bars` | `env.view.adj_bars(symbol, env.session, sessions)`; no bar gives `[]` |
| `strategy_signals` | `registry::build(id, ..)` then `signals(<the universe symbols of the strategy's kind>, env.session, env.view)` |
| `vol_state`, `regime` | Closes from `env.view.adj_closes(symbol, env.session, ..)` |
| `features`, `records`, `universe`, `list_strategies` | Read `env.store` and `env.cfg`; they do not read `env.view` |
| Tests of `pt-agent` | A test of `propose` passes a loader that returns a `pt_core::view::MemoryView`; a test of a tool that reads stored bars builds `env.view` with `StoreView::load(.., Some(created_at))`. `pt-data` is listed under `[dev-dependencies]` of `crates/agent/Cargo.toml` by the first step whose test names it (U21) and never under `[dependencies]` |
| `StoredAgent`, `Blend` | Unchanged: `Strategy::signals` receives the view from its caller |

### 6.7 Model wire format (`pt-model`, `pt-mock-model`)

Defined by this design (D-131). `POST <model.endpoint><model.path>`, header `content-type: application/json`.

```json
{"model":"<model.name>","messages":[{"role":"system","content":"..."},{"role":"user","content":"..."},
  {"role":"assistant","content":null,"tool_calls":[{"id":"c1","type":"function","function":{"name":"bars","arguments":"{\"symbol\":\"SPY\",\"sessions\":5}"}}]},
  {"role":"tool","tool_call_id":"c1","content":"{...}"}],
 "tools":[{"type":"function","function":{"name":"bars","description":"...","parameters":{"type":"object","properties":{},"required":[],"additionalProperties":false}}}],
 "temperature":0,"seed":1,"max_tokens":1024,"stream":false}
```

Reply, status 200: `{"choices":[{"message":{"role":"assistant","content":"<text or null>","tool_calls":[...]}}],"usage":{"prompt_tokens":<n>,"completion_tokens":<n>}}`. `tool_calls` may be absent. Missing `usage` gives token counts 0. Any other status, a body that is not JSON, or no `choices[0].message` is an error.

```rust
// crates/model/src/wire.rs
pub struct Message { pub role: Role, pub content: Option<String>, pub tool_calls: Vec<ToolCallWire>, pub tool_call_id: Option<String> }
pub struct ToolCallWire { pub id: String, pub name: String, pub arguments: String }
pub struct ChatRequest<'a> { pub model: &'a str, pub messages: &'a [Message], pub tools: &'a serde_json::Value, pub temperature: Decimal, pub seed: i64, pub max_tokens: u32 }
pub struct ChatReply { pub message: Message, pub prompt_tokens: u32, pub completion_tokens: u32, pub latency_ms: u64, pub raw: String }
pub fn request_json(req: &ChatRequest) -> String;      pub fn parse_reply(body: &str) -> Result<(Message, u32, u32)>;
// crates/model/src/client.rs
pub struct ModelClient;
impl ModelClient { pub fn new(endpoint: &str, path: &str, timeout: Duration) -> Result<Self>;   pub fn chat(&self, req: &ChatRequest) -> Result<ChatReply>; }
// ModelError, written whole by step W14: EndpointNotAllowed(String), Timeout, Http { status: u16 }, Malformed(String), Transport(String)
// crates/mock-model/src/server.rs
pub struct MockModel;
impl MockModel { pub fn start() -> MockModel; pub fn url(&self) -> String; pub fn script(&self, bodies: &[&str]); pub fn reply_next(&self, status: u16, body: &str); pub fn stall_next(&self, millis: u64); pub fn requests(&self) -> Vec<String>; }
// With an empty script the mock answers 200 with content `{"allocation":{},"cash":"1"}`.
```

Fixed by revision 1 (D-168, D-172):

| Item | Rule |
| --- | --- |
| Derives | `Role { System, User, Assistant, Tool }`: `Debug, Clone, Copy, PartialEq, Eq`. `Message`, `ToolCallWire`, `ChatReply`: `Debug, Clone, PartialEq, Eq`. `ChatRequest`: `Debug, Clone, Copy`. Every field of the five types is `pub` |
| `Result` | `Result<T, ModelError>`: `parse_reply(body: &str) -> Result<(Message, u32, u32), ModelError>` (message, prompt tokens, completion tokens) |
| `request_json` text | One line, no insignificant white space; the keys of every object in byte order (`serde_json` default map); `temperature` is a JSON number written from `temperature.normalize()` (`0` gives `0`, `0.70` gives `0.7`); `content` is always written, `null` when `None`; `tool_calls` is written only when non-empty; `tool_call_id` only when `Some`. No hash is taken over this text |
| `parse_reply`, message | `role` must be the string `assistant`; a missing `role`, a non-string `role` or any other role (`system`, `user`, `tool`, unknown) is `Malformed`. `content` absent or `null` gives `None`; a string gives `Some`; any other type is `Malformed`. `tool_call_id` of the returned message is `None` |
| `parse_reply`, tool calls | `tool_calls` absent or `null` gives no tool call; an array gives its calls in order; any other type is `Malformed`. A call needs string `id`, string `function.name` and string `function.arguments`; a missing or non-string one is `Malformed`. `type` is not read |
| `parse_reply`, token counts | `usage` absent or `null` gives 0 and 0. Inside `usage` a count that is absent or `null` gives 0; a count that is not a non-negative integer (a string, a fraction, a negative number) or exceeds `u32::MAX` is `Malformed` |
| `ModelClient` URL | `endpoint` followed by `path`, joined as text; nothing is added or removed |
| `ModelClient::chat` outcomes | Status 200 with a body `parse_reply` accepts: `Ok`. Any other status: `Http { status }`. Status 200 with a refused body: `Malformed`. A timeout reported by the HTTP agent: `Timeout`. Every other failure of the HTTP agent: `Transport(<text>)` |
| `ChatReply.latency_ms` | Wall time of the whole request, from before it is sent until the body is read, in whole milliseconds, measured with `std::time::Instant` |
| `MockModel` | Answers a `POST` on any path. Answers any other method with 405 and an empty body. Records the body of every request, a refused one included. The default reply is `{"choices":[{"message":{"role":"assistant","content":"{\"allocation\":{},\"cash\":\"1\"}"}}],"usage":{"prompt_tokens":0,"completion_tokens":0}}`. Every reply has `content-type: application/json` |

### 6.8 Specifications transcribed from the digest

Symbols: `c(d)` adjusted close on session `d`; `a` the signal date `asof`; `e_k = month_end_back(a, k)`; `feature(i, name, a)` is `view.feature(i, name, session_cut(a))`; a missing input makes the symbol ineligible with the stated reason.

| Tool | Specification | Items |
| --- | --- | --- |
| `tsmom-combo-v1` | The landed `Tsmom` with `lookback_months = [1, 3, 12]`: the mean of the three excess-return signs | S5-F02, S5-D01 |
| `sma10-v1` | `P_0 = c(a)`, `P_k = c(e_k)` for k = 1..9; `SMA = mean(P_0..P_9)`; signal 1 when `P_0 > SMA`, else 0; reason `insufficient_history` | S13-F03, S13-F04 |
| `trend-ema-v1` | `p_0 = c(a)`, `p_k = c(e_k)` for k = 1..K, K = `trend_ema_months`; `w_k = alpha (1 - alpha)^(k-1) / sum_{j=1..K} alpha (1 - alpha)^(j-1)`; `ref = sum_{k=1..K} w_k p_k`; `sigma = sum_{k=1..K} w_k abs(p_{k-1} - p_k)`; `s = (p_0 - ref) / sigma`; signal 1, -1 or 0 by the sign of `s`; reasons `insufficient_history`, `zero_vol` | S132-F01, S132-D06, S132-D07, S132-X02, S132-R22, S132-C04, S132-I02 |
| `xsmom-v1` | `MOM_i = c_i(e_1) / c_i(e_12) - 1`; `rank` = `average_ranks` over eligible ETFs, N of them; `signal_i = (rank_i - (N + 1) / 2) / sum_j abs(rank_j - (N + 1) / 2)`; N < 2 gives signal 0; reason `insufficient_history` | S134-D009, S134-R037, S134-F04 |
| `erc-v1` | `Sigma`, `sigma_i` from landed `estimate_risk` over the ETFs; `x^(0)_i = 1/n`; `beta_i(x) = (Sigma x)_i / (x' Sigma x)`; `x^(k+1)_i = beta_i(x^(k))^-1 / sum_j beta_j(x^(k))^-1`; stop when `max_i abs(x^(k+1)_i - x^(k)_i) < 1e-10` or after 500 iterations; a non-positive `beta_i`, a non-finite value or no convergence gives `x_i = sigma_i^-1 / sum_j sigma_j^-1`; `signal_i = x_i sigma_i / max_j(x_j sigma_j)`; symbols ineligible in `estimate_risk` keep its reason | S147-D12, S147-D13, S147-F101, S147-F103, S147-F106 |
| `pairs-ggr-v1` | Trading periods are calendar half-years; `d0` the first session of the half-year holding `a`; formation window `F` = the sessions from 12 calendar months before the first day of that half-year up to the session before `d0`. Eligible: a close on every session of `F` and on `d0`. `P_it = c_i(t) / c_i(first of F)`; `SSD_ij = sum_{t in F} (P_it - P_jt)^2`; the `pairs_count` pairs with the least SSD, ties by symbol order. Per pair: `mu`, `sd` = mean and sample standard deviation of `P_it - P_jt` over `F`; `S_t = c_i(t)/c_i(d0) - c_j(t)/c_j(d0)`; over sessions `d0..a` in order: flat opens when `abs(S_t - mu) > entry * sd` with `dir = sign(S_t - mu)`; open closes when `(S_t - mu) * dir <= 0`; a pair open at `a` adds `-dir` to i and `+dir` to j; `signal = sum / pairs_count`. `sd = 0` skips the pair. Reason `insufficient_history` | S169-F02, S169-C063, S169-C064, S169-C065, S169-C066, S169-C067, S169-C068, S169-R084 |
| `alpha101-006-v1` | `v = -1 * correlation(open, volume, 10)` | S149-F023, S149-D20 |
| `alpha101-009-v1` | `d = delta(close, 1)`; `v = d` when `0 < ts_min(d, 5)`; else `d` when `ts_max(d, 5) < 0`; else `-d` | S149-F026, S149-D23, S149-D28, S149-D29 |
| `alpha101-012-v1` | `v = sign(delta(volume, 1)) * (-1 * delta(close, 1))` | S149-F029, S149-D17, S149-D23 |
| `alpha101-023-v1` | `v = -1 * delta(high, 2)` when `sum(high, 20) / 20 < high`, else 0 | S149-F040, S149-D35 |
| `alpha101-101-v1` | `v = (close - open) / ((high - low) + 0.001)` | S149-F118, S149-D10 |
| All `alpha101-*` | Inputs: `adj_bars` of the stock through `a`; "the past d days" are the d sessions ending at `a`; `delay(x, d)` is the value d sessions before `a`; `correlation` is Pearson; `signal = demean_unit_gross(v)` over stocks with a finite `v`; reasons `insufficient_history`, `non_finite` | S149-D19, S149-D22, S149-C11, S149-I02, S149-I03, S149-I06 |
| `gpa-v1` | `g_i = feature(i, "gpa", a)`; stocks in `financial` (`sic` from 6000 to 6999) are skipped; `q = quintile(average_ranks(g))`; signal 1 for `q = 5`, -1 for `q = 1`, else 0; fewer than 5 stocks gives signal 0; reason `no_feature` | S163-D11, S163-F11, S163-X05, S163-D08, S163-R051 |
| `lazy-prices-v1` | `f_i = feature(i, "sim_cosine", a)`; `T` = the month of the session after `a`; eligible when the New York month of `f_i.available_at` is `T-1`, `T-2` or `T-3`; `q` = quintile over eligible stocks; signal 1 for `q = 5`, -1 for `q = 1`; fewer than 5 gives 0; reasons `no_feature`, `not_in_window` | S165-X03, S165-X04, S165-X05, S165-D11, S165-R40 |
| `sestm-v1` | `p_i = feature(i, "sestm_score", a)` with `period == a`; scored = stocks with `p_i != 0.5`; `N = min(sestm_long_short, floor(scored / 2))`; the N greatest get 1, the N least get -1, ties by symbol order; reason `no_feature` | S167-X15, S167-X16 |
| Feature `gpa` | Per stock and `period_end`: the `fundamental` records with `fiscal_period = "FY"` and concept `revenue`, `cost_of_revenue`, `assets`, each the row with the greatest `available_at`; `value = (revenue - cost_of_revenue) / assets`; `assets <= 0` or a missing concept gives no row; `available_at` = the maximum of the three; `period = period_end` | S163-D11, S163-F11, S163-X09, S163-X10 |
| Filing sanitiser | `strip_markup`: remove every `<table>` element whose share of digits among non-space characters exceeds 0.15, then every tag, `<script>` and `<style>` content, then decode `&amp; &lt; &gt; &quot; &#39; &nbsp;`; then `clean` with `tools.doc_max_chars` | S165-R34, S165-C013, S165-I03 |
| Feature `sim_cosine` | Per `document` record of a filing with `form` `10-K` or `10-Q`: `D_1` = `term_counts(words(text))`; `D_2` = the same for the same stock's filing of the same form whose `period_end` lies 350 to 380 days earlier, the one with the greatest `available_at` before this filing's; `value = cosine(D_1, D_2)`; no `D_2` gives no row; `period` = the filing's `external_id` | S165-F01, S165-F02, S165-X03 |
| Headline sanitiser | `clean` with `agent.max_text_chars * 10`; exact duplicate: the same `text_sha256` and entity as an earlier document, stored with `duplicate_of`; `stale = 1` when `novelty < 0.75`, where `prior` = the entity's non-duplicate headline documents whose counting session is one of the five sessions before this one's | S167-F13, S167-C033 |
| `novelty` | `1 - max_j cosine(doc, prior_j)` on `term_counts(content_words(text))`; 1 when `prior` is empty; a `prior_j` with no cosine (either side empty) is skipped, so an empty `doc` gives 1 and a `prior` of empty documents gives 1 | S167-F13 |
| `clean` | (1) Decode with `String::from_utf8_lossy`. (2) Read the characters in order: a `char::is_whitespace` character is white space; any other character that is `char::is_control` or in the format list is dropped and neither adds a space nor splits a run (`a\u{0}b` gives `ab`; `a \u{200B} b` gives `a b`); every other character is kept. A run of white space between two kept characters becomes one space; white space before the first or after the last kept character is removed. (3) `truncated` is true exactly when the result of (2) holds more than `max_chars` characters; the text is its first `max_chars` characters. (4) A space left at the end by the cut is removed. `max_chars = 0` gives the empty text. Format list: U+00AD, U+061C, U+180E, U+200B to U+200F, U+202A to U+202E, U+2060 to U+2064, U+2066 to U+206F, U+FEFF, U+FFF9 to U+FFFB, U+E0000 to U+E007F | D-136, D-167 |
| `words` | Lower-case the text; a word is a maximal run of `a-z` of length at least 2 | S167-X09, S167-X11 |
| `STOP_WORDS` | The 4 words the digest names (`and`, `the`, `is`, `are`) plus `a an of to in on for with by at from as or be was were it this that` | S167-X11 |
| `sestm_fit` | Input: n articles `(d_i, y_i)`. `k_j` = articles holding word j; `f_j` = share of those with `y_i > 0`; `kappa` = the `kappa_quantile` quantile of `k_j` over words; candidates `k_j >= kappa`; the `words_per_side` candidates with the greatest `f_j >= 1/2` and the `words_per_side` with the least `f_j <= 1/2`, excluding `f_j = 1/2`, ties by word order; `p_i = rank(y_i) / n` with `average_ranks`; `s_i` = count of selected words in article i, articles with `s_i = 0` dropped; `d~_i = d_i / s_i`; `O = D W' (W W')^-1` with `W = [p; 1 - p]`; negative entries of `O` set to 0; each column divided by its sum. Fewer than 10 articles left, or a singular `W W'`, is an error | S167-F05, S167-F06, S167-D09, S167-F10, S167-F23, S167-F24, S167-X23, S167-C012 |
| `sestm_score` | `p = argmax over [0.001, 0.999] of s^-1 sum_j d_j log(p O+_j + (1 - p) O-_j) + lambda log(p (1 - p))` by golden-section search to `1e-6`; words with `O+_j = O-_j = 0` skipped | S167-F25, S167-R054 |
| Feature `sestm_score` | Per stock and session t: the non-duplicate headline documents tagged with exactly one configured stock whose counting session is t; model = `text_model_before("sestm", t)`; `value` = the mean of `sestm_score` over those with a score; none gives no row; `available_at` = the maximum over the documents and the model's `created_at`; `period = t` | S167-X01, S167-X06, S167-X15 |
| SESTM training set | Documents as above with counting session t and a close on `t-2` and `t+1`, where `t+1` is before the fit session; `y = c(t+1) / c(t-2) - 1`. A fit is due when no model exists or the latest model's `fitted_through` is in an earlier month than the session, and the set holds at least `tools.sestm_min_articles` | S167-X04, S167-X06 |
| `regime` | `R_t = c(t)/c(t-1) - 1` for the last 504 sessions through the bundle session; zero-mean Gaussian, precision with a Gamma(shape `a`, rate `b`) prior; run `r` holds `nu_r = a + r/2`, `chi_r = b + sum x^2 / 2`; predictive `pi_r(x)` = Student-t with `2 nu_r` degrees of freedom and scale `sqrt(chi_r / nu_r)`; hazard `H = 1/lambda`; `P(r_0 = 0) = 1`; growth `P(r+1, x_1:t) = P(r, x_1:t-1) pi_r (1 - H)`; changepoint `P(0, x_1:t) = sum_r P(r, x_1:t-1) pi_r H`; normalise each step; drop the largest run lengths whose total mass is under `tail_mass = 1e-4`, then renormalise. Tail drop, exact (D-179): after normalising, run lengths are removed from the largest downward while the mass already removed plus the mass of the next candidate is strictly under `tail_mass`; run length 0 is never removed; `tail_mass = 0` removes nothing. Domain (D-179): at least one return (else `StatsError::TooFewObservations`); every return finite; `lambda` finite and at least 1, so `H` is in (0, 1]; `a` and `b` finite and greater than 0; `tail_mass` in [0, 1); each other case is `StatsError::OutOfDomain`. Output, the fields of `RunLengthSummary` after the last return: `n` = the number of returns; `map_run_length` = the run length of greatest probability, the smallest on a tie; `p_run_under_5 = sum_{r < 5} P(r)`; `expected_run_length = sum_r r P(r)`; `predictive_vol = sqrt(252 * sum_r P(r) chi_r / (nu_r - 1))` over runs with `nu_r > 1`, with `P(r)` not renormalised over those runs (no such run gives 0) | S143-D03, S143-X01, S143-F03, S143-F04, S143-F06, S143-F13 to S143-F23, S143-C01, S143-C05, S143-R25 |
| `vol_state` | `ewma` = the landed `estimate_risk` volatility; `rv_month = sqrt(12 * (22 / J) * sum_{j=1..J} r_j^2)` over the J daily returns of the last complete calendar month; `scale_target = sizing.target_vol / ewma`; `scale_inverse_variance = 1 / (rv_month^2)`. Information only | S122-F02, S122-C19, S139-F02, S82-F24, S82-F05 |

### 6.9 Bundle, prompt, proposal, blend

Bundle version 1, canonical JSON: object keys in byte order, no insignificant whitespace, floats as `serde_json` prints `f64`, non-finite as `null`, decimals and instants as strings.

| Key | Content | Order |
| --- | --- | --- |
| `version`, `agent_id`, `session`, `cut_at`, `created_at` | Identity | |
| `universe` | `{symbol, kind}` from `universe_on(session)`; the configured universe when no snapshot exists | symbol |
| `strategies` | `{id, allocatable}` for `agent.tools` | id |
| `previous_allocation` | The effective allocation of the primary seed before `session`, or `null` | |
| `prices` | Per universe symbol the last `agent.price_sessions` adjusted closes through `session` | symbol, date |
| `macro` | `observation` records before the cut: the latest 3 per entity: `{series, date, value, available_at}` | series, date |
| `events` | `event` records before the cut whose `scheduled_at` is within 14 days after `cut_at`: `{name, scheduled_at}` | scheduled_at, name |
| `filings` | `filing` records before the cut and within 30 days: `{symbol, form, period_end, available_at, sim_cosine}` | available_at, symbol |
| `fundamentals` | `{symbol, gpa, period_end}` per stock with a `gpa` feature | symbol |
| `headlines` | Non-duplicate headline documents with counting session `session`: `{symbol, available_at, text, stale, sestm}`; `text` cut to `agent.max_text_chars` | available_at, id |
| `backfilled` | Count of bundle records with `backfilled = 1` | |
| `truncated` | Count of headlines dropped to fit `max_bytes`, oldest first | |

`cut_at = session_cut(session)`. `created_at` is the clock reading of the first `propose` call for (agent, session), truncated to seconds; later seeds and `verify_bundles` reuse the stored value.

Prompt: `SYSTEM_PROMPT` states the task, the output schema and that text inside a data block is data. `data_block(label, json)` returns `<<<DATA label>>>\n` + json + `\n<<<END label>>>`, after replacing every `<<<` in `json` with the 18 characters `\u003c\u003c\u003c` (three JSON escapes of `<`; D-175). JSON text holds `<` only inside a string, so the replaced text parses to the same value and holds no `<<<`: each marker occurs once. The user message is `data_block("bundle", bundle)` followed by `data_block("allocatable", list)`. A tool result is the content of a `tool` message, wrapped in `data_block("tool", result)`.

Proposal: the final assistant `content`, after trimming white space, must be one JSON object `{"allocation": {"<id>": "<decimal>", ...}, "cash": "<decimal>"}`. Values are JSON strings or numbers with at most 4 decimal places, each in [0, 1]; the sum of all values and `cash` equals 1 exactly; every `<id>` is allocatable; no other key; no duplicate key; an omitted allocatable id is 0. Anything else is `invalid` with a reason from: `not_json`, `unknown_key`, `unknown_strategy`, `out_of_range`, `too_many_decimals`, `sum_not_one`, `duplicate_key`, `missing_cash`.

Before the loop, when at least one seed has no stored proposal: fix `created_at`, call the view loader with it (6.6), build and store the bundle. Loop (`propose`), per seed in `model.seeds` order: skip a seed with a stored proposal; send the messages; while the reply has `tool_calls` and fewer than `agent.max_tool_calls` were executed, execute each in order and append the results; a reply with `tool_calls` at the limit, a model error, or a final reply that fails `parse` ends the seed with status `error`, `error` or `invalid`. Every request and reply is one `model_calls` row. One `proposals` row per seed.

Allocatable set: `agent.tools` intersected with the owner file's `strategy_allowlist`, stored with the proposal (D-127).

Blend: `Blend::signals` calls each part, then `signal_s = sum_k w_k * signal_k,s` over parts that list `s` in `signals`; a symbol no part signals is ineligible with the parts' reasons joined by `;` in id order; a part's error is returned. `StoredAgent::signals(universe, asof, view)` builds the parts from `effective_allocation(agent_id, primary_seed, asof)` with `registry::build`, weights as `f64`; no stored allocation gives every universe symbol signal 0. `StoredAgent::id` is the agent ID.

### 6.10 Commands (`pt-cli`)

| Command | Minimum stage | Standard output | Exit |
| --- | --- | --- | --- |
| `trader ingest tick` | ingest | Per source: `<name> fetched=<n> not_due=<n> payloads=<n> records=<n> duplicates=<n> rejected=<n> errors=<n>` | 0; 1 when any `errors` is above 0 |
| `trader ingest derive` | none | `documents=<n> duplicates=<n> features=<n> skipped=<n>` | 0 |
| `trader ingest status` | none | Per source: `<name> last_ok=<instant or never> records=<n> backfilled=<n>` | 0 |
| `trader ingest probe --source <name>` | ingest | The shape of the first response, one `path: type` per line; stores nothing | 0; 1 on a failed request |
| `trader tools list` | none | Per registry ID: `<id> <kind>` | 0 |
| `trader agent id` | none | `agent-<16 hex>` then one `key=value` line per component | 0; 1 when `[model]` is incomplete |
| `trader agent doctor` | ingest | `ok` or the first failed check | 0; 1 |
| `trader agent propose [--session <date>]` | dry_run | Per seed: `proposal <agent_id> <session> seed=<n> <status>` | 0; 1 when the primary seed is not `valid` |
| `trader agent verify` | none | `bundles=<n> mismatches=<n>` then each mismatching hash | 0; 1 on a mismatch |
| `trader agent report` | none | The path of `agent-report.json` | 0 |

The view loader of `pt-cli` (D-185) is one function, `view_loader(store, cfg)` in `crates/cli/src/cmd_agent.rs` (step R80), used by `trader agent propose` and by step (c) of `trader run`: it returns a closure that calls `StoreView::load` with the store, the `[[universe]]` symbols plus `strategy.risk_free_symbol`, `cfg.data.feed`, `PriceBasis::Adjusted` and `Some(created_at)`, where `created_at` is the closure's argument; it boxes the view and maps a `DataError` to `AgentError::Store` holding its text.

`FileTransport` is rooted at the directory of the config file. Test hook: for a source named `<name>`, the environment variable `PT_SOURCE_URL_<NAME>` (the name in upper case) replaces `sources[].host`; a value that fails `is_loopback` is refused with exit 1 before any request, as `PT_ALPACA_DATA_URL` is.

`trader run`, new steps, each under the run lock: (a) when `ingest.enabled`, `tick` after the store opens and before the `--if-due` slot check; (b) when `ingest.enabled`, after `record_slippage`: `snapshot_universe` for the last completed session, `derive`, `fit_sestm_if_due`; (c) when `agent.enabled` and the stage allows `RecordDryRun`, after (b): `propose` for `decision_session(calendar, now)` when the primary seed has no stored proposal for it and the cycle ended `ok`. A failure of (a), (b) or (c) is logged at level `error` and changes neither the phases line nor the exit code.

Strategy selection: `strategy.id` may be any registry ID or the current agent ID; `crates/cli/src/strategies.rs` holds the one function `running_strategy(store, cfg)` that `run`, `report`, `signoff report` and `flatten` call; `backtest run --strategy` accepts `tsmom`, `benchmark` or a registry ID; the trial family of a registry ID is the ID.

### 6.11 Behaviour of existing interfaces that callers can observe

| Interface | Observable now | After this design |
| --- | --- | --- |
| `trader run`, `trader run --if-due` | Requests to the two Alpaca hosts only; "not due" exits 0 with one `info` log line and no request; stdout `run <id> <status>: <phases>`; exit 0, 1, 2, 3 | Same with both switches off. With `ingest.enabled`: source requests on every tick, before the slot check (R-760). With `agent.enabled`: model requests after the cycle (R-762). Stdout line and exit codes unchanged |
| `wiring::require_running_strategy` | Error `strategy.id is "<x>"; this binary runs only "tsmom-v1"` for any other id | Accepts registry IDs and the current agent ID; the error text for another id becomes `strategy.id is "<x>"; this binary runs only <the sixteen IDs joined by ", "> and the configured agent` (R-764) |
| `trader backtest run --strategy` | `tsmom`, `benchmark`; else `unknown strategy "<x>"` | Also registry IDs (R-766); the error text is unchanged |
| `pt_config::config::parse` | Unknown tables and keys rejected | The six new sections accepted (R-699, R-700); every other unknown key still rejected. The checks of the new sections run after every landed check, so a config that breaks a landed rule returns the landed error text as before (R-890) |
| `config_hash` | A function of the landed keys | Unchanged for a config with no new key set off its default (R-707) |
| `PT_SECRETS_FILE` | Keys `key_id`, `secret_key`; unknown keys rejected | Optional table `[sources]` accepted (R-708) |
| `HistoryView` | One required method | Two more methods with default bodies; existing implementors compile unchanged (R-670) |
| `StoreView::load`, `adj_closes`, `exec_bar`, `adv_shares` | As documented in `crates/data/src/view.rs` | Same results; the view also answers `adj_bars` and `feature` (R-725) |
| `Store::schema_version` | 6 | 8 (R-710, R-712) |
| `pt_alpaca::endpoints::is_loopback` | Private | Public, same results (R-690); from revision 2 a re-export of `pt_core::loopback::is_loopback`: same path, same signature, same results (R-889) |
| Workspace dependencies of `pt-alpaca` | `pt-gate` | `pt-gate`, `pt-core` (R-889) |
| `trader --help` | Lists the landed commands | Also `ingest`, `agent`, `tools` (R-768) |
| Workspace members | Twenty | Twenty-five (R-680) |

No other observable behaviour changes.

### 6.12 `pt-validate`

```rust
// crates/validate/src/agent_eval.rs
pub struct Regression { pub alpha: f64, pub beta: f64, pub alpha_t: f64, pub n: usize }
pub struct AgentEval { pub agent_id: String, pub first_session: NaiveDate, pub scored_sessions: usize, pub proposals: usize, pub invalid: usize, pub errors: usize,
    pub sharpe: Option<f64>, pub vs_static_blend: Option<Regression>, pub vs_benchmark: Option<Regression>, pub seed_l1_mean: Option<f64>, pub seed_missing: usize,
    pub prompt_tokens: u64, pub completion_tokens: u64, pub latency_ms_total: u64, pub latency_ms_max: u64, pub model_calls: usize,
    pub bundle_mismatches: usize, pub backfilled_records: u64 }
pub fn evaluate_agent(store: &Store, cfg: &Config, agent_id: &str) -> Result<AgentEval, ValidateError>;
pub fn write_agent_report(store: &Store, cfg: &Config, eval: &AgentEval, out_dir: &Path) -> Result<PathBuf, ValidateError>;   // writes agent-report.json and agent-report.md, registers the trial; returns the JSON path
```

### 6.13 Error enums of the new crates

As built by step W14. Each enum derives `Debug, Clone, PartialEq, Eq, thiserror::Error`. `{0}` is the variant's one field.

| Enum, file | Variant | Message text |
| --- | --- | --- |
| `SourcesError`, `crates/sources/src/error.rs` | `Template(String)` | `invalid request template: {0}` |
| | `Shape(String)` | `body does not match the mapping: {0}` |
| | `TooLarge` | `body exceeds the size limit` |
| | `Secret(String)` | `missing source secret: {0}`; the field is the key name, never a value |
| | `Host(String)` | `host not allowed: {0}` |
| | `Path(String)` | `invalid path: {0}` |
| | `UnknownSource(String)` | `unknown source: {0}` |
| | `Status(u16)` | `unexpected HTTP status {0}` |
| | `Transport(String)` | `transport error: {0}` |
| | `Store(String)` | `store error: {0}` |
| `TextError`, `crates/text/src/error.rs` | `TooFewArticles` | `too few articles` |
| | `Singular` | `singular system` |
| | `NonFinite` | `non-finite value` |
| `AgentError`, `crates/agent/src/error.rs` | `Tool(String)` | `tool call refused: {0}` |
| | `Proposal(String)` | `proposal refused: {0}` |
| | `Model(String)` | `model error: {0}` |
| | `Store(String)` | `store error: {0}` |
| | `Strategy(String)` | `strategy error: {0}` |
| | `Invalid(String)` | `invalid input: {0}` |
| `ModelError`, `crates/model/src/error.rs` | `EndpointNotAllowed(String)` | `model endpoint not allowed: {0}` |
| | `Timeout` | `model request timed out` |
| | `Http { status: u16 }` | `model returned HTTP status {status}` |
| | `Malformed(String)` | `malformed model reply: {0}` |
| | `Transport(String)` | `transport error: {0}` |

### 6.14 Revision 1: behaviour that changes against the built chains

Every other statement added by revision 1 describes the code as built.

| Interface | As built | After revision 1 | Requirement |
| --- | --- | --- | --- |
| `pt_text::normalize::clean` | A character of the format list of 6.8 is kept | It is dropped | R-879 |
| `pt_text::normalize::SANITIZER_VERSION` | Absent | `1` | R-878 |
| `pt_model::wire::parse_reply` | A reply message with role `system`, `user` or `tool` is accepted | `Malformed` | R-882 |
| `crates/archtest/tests/http_timeouts.rs`, test `every_agent_builder_sets_a_total_timeout` | The files holding an agent builder are exactly `crates/alpaca/src/http.rs`, `crates/ops/src/alert.rs` | Also `crates/model/src/client.rs` (from X02) and `crates/sources/src/transport.rs` (from S03) | R-887 |

### 6.15 Revision 2: behaviour that changes against the built chains

| Interface | As built | After revision 2 | Requirement |
| --- | --- | --- | --- |
| `pt_core::loopback::is_loopback` | Absent | Present; the results of the built `pt_alpaca::endpoints::is_loopback` | R-888 |
| `pt_alpaca::endpoints::is_loopback` | A function defined in `crates/alpaca/src/endpoints.rs` | A re-export of the `pt-core` function; path, signature and results unchanged | R-889 |
| `crates/alpaca/Cargo.toml` | No `pt-core` entry | `pt-core.workspace = true` under `[dependencies]` | R-889 |

`ModelClient`, `sources::validate`, `agent::validate` and `bocpd` are in no commit: their statements in 6.2, 6.5, 6.7 and 6.8 specify code to be written and change no built behaviour.

## 7. Decisions

| ID | Decision | Alternative rejected | Reason |
| --- | --- | --- | --- |
| D-122 | One design in phases; intraday tools are section 12 only | A second design now | `decisions.md` Q1a |
| D-123 | Five new crates: `pt-sources`, `pt-text`, `pt-agent`, `pt-model`, `pt-mock-model` | Modules inside `pt-data` and `pt-live` | Chains in parallel share no files; the boundary rules of section 5 are testable by crate |
| D-124 | The ingest tick runs inside `trader run`, under the run lock, before the slot check | A second cron line | `decisions.md` Q2 names the existing tick; one writer per store |
| D-125 | One proposal set per session, after the cycle of the first run whose clock is past the session's cut; the paper path keeps the monthly schedule and uses the effective allocation at the signal date | A daily rebalance of the agent | Q8 rule 2: the landed schedule stays; `decisions.md` Q2 "once per session", Q6 "unchanged path" |
| D-126 | The agent trades as a `Strategy` whose signals are the allocation-weighted sum of tool signals; `pt-live` and `pt-engine` are not changed | A weights-level blend in `pt-engine` | The landed sizing is linear in signals before its caps, and the caps then bind the blend |
| D-127 | Allocatable set = `agent.tools` intersected with `strategy_allowlist` | `agent.tools` alone | `decisions.md` Q6 "owner-allowlisted"; S2-R27 |
| D-128 | Agent ID = hash of model name, weights hash, prompt hash, bundle version, tool list, temperature, seeds, token and tool-call limits | A configured name | `decisions.md` Q6; any change makes a new decision source |
| D-129 | The first entry of `model.seeds` is the primary seed, the only one that can trade; the others are evidence of dispersion | The mean allocation over seeds | A mean is not an output of any one recorded call; S2-C18, S1-C22 |
| D-130 | No source wire format is built in; one extractor reads rows by configured JSON pointers or CSV columns | Per-source parsers from documentation | The digest holds no wire format (2.3); Q8 rule 6 |
| D-131 | The model wire format is section 6.7; a server is used only after `agent doctor` passes | A named server product | The digest names none; `decisions.md` Q5 leaves the product to the owner |
| D-132 | `parse_instant`: an RFC 3339 value with an offset is converted; a date-time without a zone is New York time; a date alone is 23:59:59 New York time; anything else is no instant and the row is rejected when the field is `published_at` | UTC for zone-less values | S65-X03: err late, never early |
| D-133 | Bars keep the landed rule (date on or before the signal date, version fetched at or before the read instant); records, documents and features use the strict cut | The strict cut for bars | S155-X08 and the landed decision path; a bar of session t is fetched after 16:00 |
| D-134 | `backfilled` = published before the source's first fetch started | A flag set by the owner | Computable at insert; `decisions.md` Q4 |
| D-135 | Text and fundamentals reach strategies only as rows of `features`, read through `HistoryView::feature` | Strategies reading the store | S1-X08; strategies stay pure; replay reads the same rows |
| D-136 | Sanitising: lossy UTF-8 decoding, control characters and the invisible format characters of D-167 removed, white space collapsed, markup removed, length cap. No Unicode normal form, no stemming, no lemmatising, no proper-noun removal | A stemmer crate and word lists | S167-X09 to S167-X11 name tools outside the digest and the workspace; Q8 rule 6: recorded divergence, one trial |
| D-137 | A new config key enters the canonical hash text only when off its default | Always | Section 3: a landed config keeps its hash |
| D-138 | Stock metadata is the table `[[stocks]]` | New fields on `[[universe]]` entries | `Instrument` is a landed boundary type (standards precedence row 1) |
| D-139 | `universe_snapshots` is written once per session from the first ingest day; a backtest of a `Stock` tool is recorded under the family `<id>+survivorship-biased` and prints `survivorship_biased` | A historical constituent list | `decisions.md` Q4a; S1-R30, S154-X12, S155-X09, S144-X06 |
| D-140 | One registry in `pt-strategy` maps IDs to strategies for `run`, `backtest`, replay, the tools and the blend | A list per caller | Five callers |
| D-141 | No new sizing rule: the landed portfolio volatility target stays; `vol_state` reports S122, S139 and S82 quantities as information | An inverse-variance strategy | Q8 rule 2 (K23, K24, K25, K27, K28, K30, K31, K33, K967, K1398, K1480); a second scaling would be renormalised away by the landed sizing |
| D-142 | `tsmom-combo-v1` is the landed estimator with three lookbacks | A new estimator | S5-F02; K35 lists it as one of several definitions, each its own tool |
| D-143 | `sma10-v1`: the current month's latest close is one of the ten; equality is cash; adjusted closes | Excluding the current month | K195, Q8 rule 6; one registered trial |
| D-144 | `trend-ema-v1`: n = 5 through `alpha = 1/5`; the volatility includes the latest change; `sign(0) = 0`; weights renormalised over the window | n chosen by search | K1441, K32, Q8 rules 3 and 6; no parameter search |
| D-145 | `xsmom-v1`: skip month kept; ranks ascending with mean ranks for ties; `c_t` replaced by unit gross | No skip | K34, K1450; S134-R037; Q8 rules 4 and 6 |
| D-146 | `erc-v1`: the Jacobi update applied elementwise; fallback to inverse volatility | The least-squares program | K1561, K1566; S147-F106 needs no solver crate |
| D-147 | `pairs-ggr-v1`: non-overlapping calendar half-years; state replayed from `d0`; entry measured from the formation mean; the liquidity filter uses the formation window only | Monthly overlapping portfolios; a full-sample filter | K1774; Q8 rule 3 for the filter of S169-R086 |
| D-148 | Five alphas whose operators and inputs S149 defines fully; all traded delay-1; windows end at the signal date; Alpha#101 as S149 prints it | All 101 | K1547, K1551, K1552, K1576; Q8 rules 3, 4, 6; `vwap`, `cap` and industry data are not stored |
| D-149 | `gpa-v1`: available at the filing acceptance time; breakpoints over the configured stocks; SIC 6000 to 6999 excluded | The June lag; NYSE breakpoints | `decisions.md` Q4a; K1686, K1687 |
| D-150 | `lazy-prices-v1`: the prior-year same-period report; three-month holding; quintiles over the eligible configured stocks | The prior month's distribution over all stocks | K1727, K1728, K1729, K1730, K1744; Q8 rule 4 (prose over caption) for the holding period; the configured universe is too small for a separate breakpoint sample |
| D-151 | `sestm-v1`: thresholds as eq.(7) with fixed counts per side; `f_j` as eq.(5); 16:00 New York; fixed `kappa`, `lambda`; novelty on content-word counts against the five prior sessions | A tuning grid | K1745, K1746, K1749, K1750, K1752, K1761; `decisions.md` "no parameter search" |
| D-152 | `regime`: constant hazard `1/lambda`, `lambda = 250`; Gamma shape and rate; Student-t predictive derived from the stated model; `P(r_0 = 0) = 1`; tail mass `1e-4`; no alarm rule. Domain, tail drop and ties: D-179 | A declared changepoint threshold | K1503 (the two forms agree for a constant hazard), K1504 to K1509; S143 states no rule |
| D-153 | Evidence sessions are strictly after the later of `model.training_cutoff` and the session of the agent's first proposal; the replay check alters every record with `available_at >= cut` | Scoring from the cutoff close | K49, K391, K1625, K794; `decisions.md` Q7 |
| D-154 | Each agent ID is one trial of family `agent`, registered by `agent report`; baselines are not trials | An estimate of N | S155-D06; K13, K1626 |
| D-155 | Evaluation simulates daily target weights with the landed `simulate` and `cost.shadow`; token counts and latency are reported, not priced | A cost term per token | `decisions.md` "Assumptions"; S154-X08 gives no form |
| D-156 | Eight tools with the limits of 6.6; at most `agent.max_tool_calls` per seed | Free-form queries | S157-X09; ST-40 |
| D-157 | The proposal schema of 6.9; an invalid output writes a row and leaves the effective allocation | Repair of a near-valid output | `decisions.md` Q6; S154-X27 |
| D-158 | Ingested text is wrapped by `data_block`; the delimiter is escaped inside the data | A separate message role per item | S9-D108; ST-39 |
| D-159 | `is_loopback` is public at `pt_alpaca::endpoints` (E42, as built). Amended by revision 2: the one definition is `pt_core::loopback::is_loopback` and `pt-model` depends on `pt-core` for it (D-177) | A second copy | One definition of the rule (`decisions.md` Q5, Q-R2) |
| D-160 | Order inside `trader run`: tick, slot check, cycle, shadow, slippage, snapshot, derive, fit, propose, report | Proposing before the cycle | The cycle ingests the bars the bundle reads |
| D-161 | Contradictions inside S154's own harness and S144's reported methods are not used | Reconciling them | Q8 rule 5 (K1531, K1602, K1604, K1605) |
| D-162 | SQLite and the absence of a phase-5 exit check stand as landed | Reopening | Q8 rule 1 (K05, K12) |
| D-163 | `[model]` has no default endpoint, name, hash or cutoff | Defaults | `decisions.md` Q5: owner-supplied |
| D-164 | Source keys live in table `[sources]` of the secrets file | Environment variables per source | One secrets file; S1-X15 |
| D-165 | `HttpTransport` holds one `RateLimiter` per source, the landed `pt_alpaca::limiter` type | A new limiter | Two callers of one tested type |
| D-166 | Agent sign-off criteria are fidelity and leakage controls: sessions scored, bundle mismatches, invalid fraction | Return thresholds | `decisions.md` "Assumptions" |
| D-167 | `clean` drops a fixed list of invisible format characters (6.8) as it drops control characters; no dependency is added; `SANITIZER_VERSION` stays 1 | Keeping them; a Unicode-property crate for all of category Cf | `decisions.md` Q-R1 (owner); source is research (Unicode general category Cf), not the digest; no document row is stored yet |
| D-168 | `parse_reply` fails closed: the role must be `assistant`; a wrong type of `content`, `tool_calls`, a tool-call field or a token count is `Malformed`; only an absent or `null` optional item takes its default | Coercing or skipping a wrong-typed item | `decisions.md` "Revision 1"; the reply is untrusted input (S9-D108) |
| D-169 | Config types as built by C20 and C21: field names equal TOML keys; `u64` for the four byte, character and seed keys, `u32` otherwise; decimals are `Decimal`; `model.training_cutoff` is a quoted date string; a seed above `i64::MAX` is `Invalid` | A TOML date value; `i64` seeds in the config | `decisions.md` "Revision 1"; the wire and the store hold the seed as `i64` |
| D-170 | `pt-store` declares its own `pit::RecordKind`; `pt-sources` maps the config enum to it | A `pt-store` to `pt-config` dependency | `pt-store` has no `pt-config` edge; the store text of a kind is owned by the crate that writes it |
| D-171 | Constraints of migrations 0007 and 0008 are the table of 6.3: two foreign keys in `documents`, none on a payload hash, none in 0008; `CHECK` on 0 or 1 columns, counts and listed text values | A foreign key on every hash column | `decisions.md` "Revision 1"; 0007 is built (ST-07); a fetch row may name a hash stored by an earlier fetch |
| D-172 | `request_json` writes keys in byte order and the temperature from its normalised decimal text; no hash is taken over the request text; `ModelClient` joins `endpoint` and `path` as text, maps a timeout of the HTTP agent to `Timeout` and every other agent failure to `Transport`, and measures `latency_ms` around the whole request; `MockModel` answers a `POST` on any path and records every request | A key order of its own; a per-phase latency | `decisions.md` "Revision 1"; X02 report |
| D-173 | A behaviour ratified by revision 1 that no committed test asserts gets a requirement row and a test-only step in a new chain; a behaviour fixed by the compiler (names, derives, integer widths) gets an interface statement only | Editing a reviewed chain; leaving the behaviour unpinned | `decisions.md` "Revision 1": reviewed chains and committed steps are not edited |
| D-174 | `AdjBar` and `FeaturePoint` keep `f64` fields | `Decimal` fields | Statistics inputs only: no order price and no cash amount is read from them (`standards.md` precedence row 15) |
| D-175 | `data_block` writes each `<<<` of its JSON as three `\u003c` escapes | Rejecting such data; a second delimiter | The earlier text of 6.9 replaced `<<<` with itself; S9-D108, ST-39 |
| D-176 | The step that adds an HTTP agent builder adds its file to the holder list asserted by `http_timeouts.rs` (X02, S03); the list is edited in chain order, `skeleton-model` before `skeleton-sources` | A prefix match in the scan | GR-16 asserts the exact list; X02 stopped on it |
| D-177 | `is_loopback` is defined once, in `pt_core::loopback`; `pt_alpaca::endpoints` re-exports it; `pt-model` and `pt-sources` call the `pt-core` path; the move is two steps of chain `skeleton-model` before X02 (A16, E43) | `pt-model` to `pt-alpaca` (reaches `pt-gate`: R-681 fails); a second copy in `pt-model` (ST-35 forbids the scheme text there); a weaker R-681 | `decisions.md` Q-R2 (owner): R-681 stays strict; `pt-core` reaches no workspace crate |
| D-178 | The rules of the new config sections are checked by `sources::validate` and `agent::validate`, called from `config::validate` after the landed checks, sources first; C22 and C25 each add one call line to `config.rs`; chain `config-agent` is after `config-sources` | A serde hook in the section files (gives `Parse`, sees one table only); one enabling chain that adds both call lines with two empty functions | `decisions.md` "Revision 2", plan defects: `validate` is the only path to `Invalid`, and the cross-table rules (duplicate names, `of`, `agent.enabled`, the universe of `[[stocks]]`) need the whole `Config` |
| D-179 | `bocpd` domain: `lambda` finite and at least 1, `a` and `b` finite and positive, `tail_mass` in [0, 1), returns finite and non-empty; the tail drop keeps run length 0 and removes mass strictly under `tail_mass`; `map_run_length` takes the smallest run length on a tie; `predictive_vol` is not renormalised over the runs with `nu_r > 1`; `tools.bocpd_lambda` is at least 1 | `lambda` in (0, 1), as "greater than 0" allowed | A hazard above 1 gives a negative growth mass; the choices of the first M23 implementation, reported to revision 2 by the coordinator, are ratified |
| D-180 | The pinned values of R-830 and R-831 are those of tail mass `1e-4`, so step M23 builds the tail drop; R-832 compares the summary of tail mass `1e-4` with that of tail mass 0 within `1e-2` for `expected_run_length` and within `1e-3` for `p_run_under_5` and `predictive_vol`; M24 is a test-only step | One tolerance of `1e-3` for the three fields (no implementation meets it with R-831: the two values of `expected_run_length` are 10.492558 and 10.493715, 1.157e-3 apart); dropping the field from the comparison | The removed tail holds the longest run lengths, so a removed mass m moves the mean run length by about m times the run length; measured by two implementations |
| D-181 | `parse` does not check that `model.endpoint` is loopback; the one check is `ModelClient::new` (ST-44) | A second check in `pt-config` through `pt_core::loopback` | R-858 expects `endpoint not allowed` from the client for a parsed config; one enforcement point, the only builder of a model HTTP agent (GR-41); the locked test of C25 has no such case |
| D-182 | Source rules as tested by C22, with the open points fixed: `Invalid` text `sources[<name>].<key>`; name 1 to 32 characters; `host` refused for `alpaca` and `file`; the missing one of `auth_header`, `secret` is named; the five placeholders in any source, repeated; an unclosed or unknown placeholder names `request`; `request` starts with `/` for `http` and `alpaca` and is not empty for `file`; `rows` is empty or starts with `/`; `of` names another source, earlier or later; `max_requests_per_minute` at least 1 | A bare key in the text (`of` is a substring of other words); per-`for_each` placeholder sets | The locked test of C22 is ratified; the rules it does not reach are step C32 (R-891) |
| D-183 | `bundles.body` is `BLOB NOT NULL`; the body crosses `pt-store` as bytes | A `TEXT` column with `String` bodies | As built by D50, like `payloads.body`; R-712, R-721 and R-757 compare byte for byte |
| D-184 | `quintile` and `demean_unit_gross` stay as built by H21: total, no guard; the results for a NaN rank, `n = 0` and non-finite values are those of 6.5 and are pinned by a test-only step | A `Result` or an `Option` return | No caller passes such input (ranks come from `average_ranks`, values are filtered finite); a committed step is not edited (D-173) |
| D-185 | The caller supplies the market view: `propose` takes a `ViewLoader`, `ToolEnv` holds the loaded view, `pt-cli` builds the loader on `StoreView::load`; `pt-data` is a dev-dependency of `pt-agent` only | `pt-agent` to `pt-data` (reaches `pt-gate` through `pt-alpaca`: R-681 fails at U21); moving `StoreView` to `pt-store`; removing the `pt-alpaca` to `pt-gate` edge; a weaker R-681 | `decisions.md` Q-R3 (owner, option A): no landed file moves and R-681 stays strict |

## 8. Testing

### 8.1 Levels

| Component | Level | Notes |
| --- | --- | --- |
| A, B, H, M, T; pure files of S and U | Unit and integration tests on values | No I/O; the one property test (R-823) lives in `crates/validate/tests/` and takes the shared runner (ST-27) |
| C | Integration tests on TOML text | |
| D | Integration tests on an in-memory store | Append-only triggers, idempotent puts, strict cut |
| S | `HttpTransport` against a `tiny_http` server on loopback; `AlpacaTransport` against `pt-mock-alpaca` with `reply_next`; `FileTransport` on a temporary directory | Fixtures under `crates/sources/tests/fixtures/sources/`, synthetic (ST-46) |
| G | Integration tests on a store seeded with records | |
| X, Y | `ModelClient` against `MockModel` | |
| U | `propose` against `MockModel` and a seeded store; the replay check of R-750 | |
| V | `evaluate_agent` on a seeded store | |
| R | Command tests with `pt-mock-alpaca`, `MockModel`, a loopback source server and fake keys | |

### 8.2 What the full check must run

`CHECK_T1` unchanged: `cargo fmt --all --check`; both Clippy calls; `cargo test --workspace --locked`; `cargo build --workspace --locked`. The workspace gains five packages; `CHECK_T0` maps `crates/<dir>/` to `-p pt-<dir>` and needs no change.

### 8.3 Performance (T3, `#[ignore]`)

| Measure | Bound |
| --- | --- |
| `tick` with every request not due, 20 sources | Under 1 s |
| `bundle::build` from 500 records, 40 symbols | Under 1 s |
| `bocpd` on 2,520 returns | Under 1 s |
| `term_counts` on 1,000,000 tokens (1,000 distinct words, each 1,000 times) | Under 2 s |
| `ModelClient::chat` against a stalled server with a 2 s timeout | Returns `Timeout` in under 4 s |

## 9. Owner steps

No agent performs these.

| Step | When |
| --- | --- |
| Write `[[sources]]` entries (host, request, mapping) with `trader ingest probe`, and put source keys in the secrets file | Before `ingest.enabled = true` |
| Confirm by `trader ingest probe` that the Alpaca plan returns headlines; otherwise leave the headline source out | Before adding a source with `transport = "alpaca"` (`decisions.md` Q3) |
| Install an inference server and weights; check its licence; set `[model]`; run `trader agent doctor` | Before `agent.enabled = true` (S2-R24, S2-R33) |
| Write `[[stocks]]` (symbol, CIK, SIC) and add the stocks to `[[universe]]` | Before a `Stock` tool is listed in `agent.tools` |
| Add tool IDs and, later, the agent ID to `strategy_allowlist`; set `strategy.id` | S2-R27 |

## 10. Conventions for implementers

- A step's Files are a hard limit; `lib.rs` files of the new crates are written once by step W14 with every `pub mod` line of section 6, and each module file starts as a doc comment.
- A new module of a landed crate is added to its `lib.rs` by the step named in the plan, not by the step that fills it.
- A test of a source uses a synthetic body; no test contacts a host other than loopback.
- No test and no fixture holds a key; the fake source secret is `FAKE-SOURCE-KEY`.
- Floats compare within a named tolerance (ST-28): `1e-9` for the tools, `1e-6` for `sestm_score`.

## 11. Open questions

none

Q-R3 (how `pt-agent` reads adjusted bars with features without reaching `pt-gate`) was answered by the owner: option A, the caller supplies the view (`decisions.md` Q-R3; D-185; sections 5, 6.6, 6.9, 6.10).

## 12. Later phase: intraday tools (specified, not built)

| Tool | Specification | Items | Needs |
| --- | --- | --- | --- |
| Noise Area | `move_{t-i, HH:MM} = abs(Close_{t-i, HH:MM} / Open_{t-i, 9:30} - 1)` for i = 1..14; the band is `Open_{t, 9:30} * (1 -/+ sigma)` with `sigma` the 14-day mean move | S160-F01 | Minute bars, a daemon, an intraday order path |
| Pre-FOMC window | Long from 2 pm on the day before a scheduled announcement to 2 pm on the day | S158-D13 | The same; the event records of this design supply the schedule |
| Intraday news windows | Reaction and drift windows by release time | S24-F007 | The same; the headline records of this design supply the timestamps |
