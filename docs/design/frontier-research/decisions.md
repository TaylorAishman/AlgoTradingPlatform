# frontier-research: decisions

Goal (owner, 2026-12-02 and 2026-12-06): "I have provided you with docs/reference/trading-papers, read through them and let's incorporate them into the platform." "My goal for this platform is having some constant data ingestion engine that aggregates, sanitizes, and properly formats news and market data to present to a local model which uses quant and algo strategies like tools in a tool box."

Questions were drafted by the architect in questions mode from the digest (S1-S169, conflicts K01-K1778) and answered by the owner on 2026-12-06. Option letters refer to the architect's question text, summarised here.

## Q1. Which strategy families become tools?

Answer: all three scopes: (A) daily-bar ETF families, (B) daily single-stock cross-sectional families, (C) intraday families. Q1a below phases C.

- A: trend variants (S5-F02, S13-F03, S132-F01), volatility management (S122-F02, S139-F02, S82-F24), allocation (ERC S147-D12, S147-F103; cross-asset momentum S134-D009), regime tool (BOCPD S143-D03), ETF pairs (GGR S169-F02), next to the landed `tsmom-v1` and `bh-volscaled-v1`.
- B: formulaic alphas (S149, needs OHLC, vwap, adv per S149-I06), gross profitability (S163-D11), Lazy Prices filing similarity (S165), per-firm news sentiment SESTM (S167). Reopens paper-trader Q4 (daily-bar ETFs only); `HistoryView` grows to OHLCV.
- C: Noise Area (S160-F01), pre-FOMC 2pm-to-2pm window (S158-D13), intraday news windows (S24-F007).

## Q1a. How do intraday tools fit scheduled polling with daily decisions?

Answer: phase intraday later. This design builds the daily ETF and single-stock tools. The intraday tools are specified but marked a later phase, which will add a daemon and an intraday order path.

## Q2. What does "constant" ingestion mean?

Answer: A, scheduled polling. A new idempotent ingest phase runs on the existing 15-minute tick (`trader run --if-due`, `deploy/cron.example`). Every fetch is stored with its receive time. Model decisions stay once per session after the close; orders go out on T+1. No daemon, no async runtime (paper-trader "no daemon" assumption, S1-R57).

## Q3. Which sources are ingested beyond Alpaca daily bars?

Answer: A, free official sources: SEC EDGAR filings (S165) and XBRL fundamentals, FRED macro series (S1-D51), the FOMC meeting calendar (S158-D13; K1661), and Alpaca news headlines if an owner-run capture confirms the owner's plan includes them (not in the digest; same capture pattern as codebase-audit Q4). One adapter per source behind one interface. No licensed text in the public repository; fixtures are synthetic.

## Q4. Point-in-time rule for text and events

Answer: A, bitemporal, receive time wins. Each record keeps `published_at` (source), `received_at` (platform clock) and a payload hash. `available_at = max(published_at, received_at)`. A record counts for a decision only when `available_at` is strictly before the decision cut (S65-X02). The cut is 16:00 America/New_York of the signal session (S167-X04; K1746 resolved to New York time). A record at or after the cut counts for the next session. Orders on T+1 (S155-X08). Backfilled history is stored, flagged, and excluded from evidence. Resolves K206, K375, K794, K1413, K1511, K1590, K1727, K1744, K1745, K1746.

## Q4a. Stock universe and fundamentals for single-stock tools

Answer: free sources, forward-only. SEC EDGAR filings and XBRL fundamentals with their filing timestamps, plus Alpaca bars. The point-in-time universe is built from the first ingest day forward. Any historical single-stock backtest is labelled survivorship-biased (S1-R30, S154-X12, S155-X09, S144-X06) and is not evidence. Fundamentals follow the Q4 rule using the filing acceptance time (S163-X09; K1190, K1686).

## Q5. Local model, runtime and machine

Answer: A, an out-of-process inference server on loopback. An HTTP JSON chat API with tool calling, called from Rust through the existing `ureq`. The owner installs the server and weights (owner-only step, S2-R24). Config pins the model name, the weights SHA256 and the vendor-stated training cutoff (S65-R49, S154-X11). Tests use a mock model server (the `pt-mock-alpaca` pattern). The endpoint must be loopback (rule of `crates/alpaca/src/endpoints.rs#is_loopback`). No Python and no ML dependency in the workspace (S2-R02). The server product's licence is checked before adoption (S2-R33). The run machine, model name and training cutoff are owner-supplied config values.

## Q6. Tools and model authority

Answer: A, bounded proposer. Tools are read-only typed functions executed by the deterministic engine: date-bounded point-in-time data queries (S157-X09, S157-F02), strategy signals (`Strategy::signals`), backtest and validation summaries. The model's only output is one schema-validated allocation over owner-allowlisted strategy IDs plus cash; an invalid output leaves the previous allocation. The agent is a decision source whose ID is a hash of model weights, prompt, toolset and parameters. It is recorded only (dry-run) until the owner adds that ID to `strategy_allowlist` (S2-R27); then it trades paper through the unchanged portfolio, risk, gate and submit path. No tool submits, cancels or edits config (S154-X27, S156-I25, S9-X20). The model cannot name a symbol or a quantity.

## Q7. Evidence and leakage controls

Answer: A, forward-only evidence. Model decisions are scored only on sessions strictly after the later of the vendor-stated training cutoff and the deployment date (S24-X003, S1-X07, S154-X06; K49 resolved to the strictest reading). Evidence is the dry-run shadow log. Reports give factor exposure and alpha against deterministic baselines (a static blend of the allowlisted tools, `bh-volscaled-v1`) (S1-C22, S65-R72), several seeds per decision date (S2-C18), every agent configuration registered in `trials` (S155-D06, S157-X12), and the randomised-future replay check as an automated test of the context builder (S65-F03, S155-R18). No historical agent backtest command.

## Q8. Resolving digest conflicts

Answer: A, a standing rule applied by the architect. Each resolution is recorded as a `D-n` row for owner review. Order:

1. Owner decisions and landed `decisions.md` files.
2. Landed code behaviour for anything already built (the `tsmom-v1` volatility kernel and lag stay: K23, K24, K27, K1398).
3. For timing conflicts, the causally later reading: longer lag, strict inequality, ex-ante estimate, real-time constant (K27, K31, K47, K1478, K1547, K1708, K1762, K1773 and every `Look-ahead:` entry of an in-scope source).
4. Inside one source: equation over prose over caption.
5. Contradictions between reported numbers are ignored; no requirement cites a reported result.
6. An undefined parameter becomes a config value with a stated default and one registered trial, or the tool moves to Out of scope.

Only conflicts whose Items column names an in-scope source are resolved. This rule replaces the `TODO` precedence table in `docs/reference/README.md` for this design.

## Assumptions (architect, not challenged by the owner)

- One design, phased chains: `guardrails` if a mechanism is missing, then `skeleton` (one source, point-in-time store, context bundle, mock model, one tool call, one recorded proposal in dry-run), then ingestion, tools, model and evaluation chains joined by After (paper-trader Q5; S2-R07, S2-R08).
- The S1-X16 precondition is met: the trial registry, DSR and PBO are landed (`trials` table, `trader validate dsr|pbo`); K12 defines no exit check.
- Fixed owner decisions stand: Rust only, no Python (S2-R02, paper-trader Q6); SQLite only (S2-R05, K05); Alpaca paper only, no live path (S2-X03); whole shares; gross at most 1.0x; the five stages and the first-order flow unchanged (codebase-audit Q3).
- Storage: new append-only SQLite tables for documents, events, features, context bundles and model calls. The raw payload is stored once under its SHA256; a correction is a new row (S1-X13, S1-R65), as with `bars.fetched_at`. No Parquet or polars.
- The market data plan stays Basic and `data.feed` stays a config value (S2-R23 is owner-only; codebase-audit Q5).
- Sanitising is deterministic Rust: encoding normalisation, markup stripping, exact-duplicate removal by content hash, near-duplicate flag by article novelty (S167-F13), mapping to configured symbols, a length cap, a source allowlist. The raw record is never changed; the sanitised form is a derived, versioned record.
- Ingested text is untrusted input. It enters the prompt as delimited data and cannot add tools, change the output schema or reach a tool argument unvalidated (S9-D108).
- The context given to the model is one canonical, versioned bundle per decision, byte-identical for the same store state and decision time (required by the S65-F03 replay check).
- Every model call is logged: bundle hash, prompt hash, response, seed, token count, latency. Seed and temperature are config values (S154-X08, S2-C18).
- Agent evaluation uses the landed engine cost specification and adds recorded token count and latency; the cost forms of K73, K1587 and K1606 are not adopted.
- New HTTP hosts are an explicit config allowlist; every client sets a timeout (archtest `http_timeouts`).
- New API keys live in the secrets file outside the repository. Agents never read it. Tests use mock servers and synthetic fixtures. No licensed news text or model weights are committed (the repository is public).
- Each new strategy tool has fixed parameters taken from its source, no parameter search, its own trial family, and needs owner allowlisting before paper (S2-R27).
- Out of scope, listed by item ID in `requirements.md`: model training and fine-tuning (S1-R49, S52-X01), reinforcement learning, limit-order-book and market-making work, options pricing and hedging, physics-informed networks, time-series foundation models (S1-D33, S1-C21), LLM alpha mining (S150, S151, S153), futures and currency strategies without an ETF proxy (S161, S162).
- Stored instants are UTC; session logic uses America/New_York through `pt-calendar`.
- Money and prices stay `rust_decimal::Decimal`; floats only for statistics; one `thiserror` enum per new crate.
- Observable behaviour of existing `trader` commands does not change unless a requirement row says so.
- Standards carry over from `docs/design/codebase-audit/standards.md`; requirement and decision IDs continue after the landed maxima; component letters keep the landed assignment and `Z` stays guardrails.
- Sign-off thresholds measure fidelity and leakage controls, not returns; the landed validation thresholds are not changed.

## Revision 1: close the requirement gaps (2026-12-06)

Goal: "revise: close the requirement gaps in .devteam/state/gaps/frontier-research.md" (44 gap lines logged by testers and implementers of skeleton, skeleton-text, skeleton-config, skeleton-store-schema, skeleton-model, core-view and text-terms).

### Q-R1: Must `pt_text::normalize::clean` also remove invisible Unicode format characters?

Answer (owner): **Remove a fixed list.** `clean` drops U+00AD, U+061C, U+180E, U+200B to U+200F, U+202A to U+202E, U+2060 to U+2064, U+2066 to U+206F, U+FEFF, U+FFF9 to U+FFFB and U+E0000 to U+E007F like control characters. No new dependency; `SANITIZER_VERSION` stays 1 (no document row is stored yet). D-136 and R-790 are amended; one new T step changes `normalize.rs` (T01 is not edited). Source: research (Unicode general category Cf), not digest.

### Assumptions adopted (ratify the implemented choice unless stated)

Revision mechanics
- Reviewed chains and committed steps of active chains are not edited; any code change is a new step with a new ID. New IDs continue at R-878 and D-167; amended requirement rows keep their IDs.
- Every ratified choice is written into architecture.md section 6 as an observable interface and into the acceptance column of the named requirement.

skeleton (W14, W15, B08)
- A scaffold step's Proof may hold scans that pass before the step; W14's red phase is members.rs only; a step that only extends a scan list has no red phase (W15, R-873).
- R-682 acceptance gains "each enum holds exactly the variants of Arch 6.4, 6.6, 6.7".
- The `#[error]` texts of the four new error.rs files as written by W14 are ratified and listed in Arch 6.4, 6.6, 6.7. `SourcesError::Secret` carries the key name, never a value.
- `ToolError` and `ProposalError` are type aliases of `AgentError` in crates/agent/src/error.rs.
- `SANITIZER_VERSION` lives in crates/text/src/normalize.rs (`pt_text::normalize::SANITIZER_VERSION`); no root re-export. One new T step adds it.
- R-677 year 9999: "a value or None, no panic".
- `counting_session` and `decision_session` skip a session whose `session_cut` is None.

skeleton-text (T01)
- `clean` order: decode lossily, whitespace runs to one space, drop control characters, trim, cut to max_chars characters, trim the trailing space left by the cut.
- `truncated` is true only when the cleaned text held more than max_chars characters; max_chars == 0 gives empty text, truncated true when the cleaned text was non-empty.
- `Cleaned` derives Debug, Clone, PartialEq, Eq with public fields text, truncated.

skeleton-config (C20, C21)
- Rust names: Transport {Http, Alpaca, File}, ForEach {Once, Symbol, Stock, Series, Record}, Format {JsonRows, JsonColumns, Csv, Document}, RecordKind {Observation, Filing, Fundamental, Headline, Event, Document}, serde snake_case; field names equal TOML keys.
- u64 for ingest.max_body_bytes, agent.max_bundle_bytes, tools.doc_max_chars, model.seeds; u32 for every other integer key including stocks[].sic.
- Decimal keys are rust_decimal::Decimal; default temperature prints 0.
- model.training_cutoff is a quoted "YYYY-MM-DD" string into Option<NaiveDate>; an unquoted TOML date is ConfigError::Parse.
- [[stocks]] beyond the empty default stays with R-703.
- R-704 gains "a seed above 9223372036854775807 returns Invalid" (config u64, wire/store i64); lands in config-agent.
- agent_id writes the temperature as its normalised decimal text.

skeleton-store-schema (D61, D62)
- Foreign keys of migration 0007: documents.record_id -> records(id), documents.duplicate_of -> documents(id) only; records.payload_sha256 and fetches.sha256 carry none.
- CHECK constraints: 0/1 on boolean columns, stale NULL/0/1 INTEGER, status >= 0, n_articles >= 0; enumerated text columns of Arch 6.3 get a CHECK on their listed values.
- The trigger text "<table> is append-only" reaches the caller through StoreError::to_string().
- R-711 "row unchanged" is read by a query of the test, not through execute_raw (execute_raw refuses row-returning statements).

skeleton-model (Y01, X03, X04)
- MockModel answers a POST on any path, records every request body including a refused one, sends usage 0 and 0 in the default reply.
- Role {System, User, Assistant, Tool} derives Debug, Clone, Copy, PartialEq, Eq; Message and ToolCallWire derive Debug, Clone, PartialEq, Eq.
- request_json writes temperature as a JSON number from the normalised decimal text; object keys in byte order; no hash over the request text.
- parse_reply: reply role must be assistant; missing/null usage count gives 0; non-integer, negative or above-u32::MAX count, non-string non-null content, non-array tool_calls, tool call without id/function.name/string arguments are Malformed (fail closed).

core-view (A14)
- FeatureName derives Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash; AdjBar and FeaturePoint derive Debug, Clone, PartialEq and keep f64 (statistics only; no order price or cash amount is read from them).

text-terms (T06, T07)
- novelty skips pairs where cosine is None, so an empty doc gives 1.0; identical counts give 0.0 within 1e-15.
- R-870 speed test uses 1000 distinct words to 1,000,000 tokens; wall-clock limit 2 s.

Found outside the gaps file
- Arch 6.9 data_block: every "<<<" in json is written escaped so the end marker occurs once (R-744); the current text is a no-op and is corrected.
- pt-store declares its own pit::RecordKind with the same six variants and lower-case text; pt-sources::extract maps the config value to it.

## Revision 2: build blockers in X02, C22, C25 (2026-12-06)

Goal: "revise: resolve the plan and architecture defects that block X02 (skeleton-model), C22 (config-sources) and C25 (config-agent)".

### Q-R2: How does pt-model use `is_loopback` without reaching pt-gate?

Context: D-159, architecture section 5 and X02's Uses make pt-model call `pt_alpaca::endpoints::is_loopback`. pt-alpaca depends on pt-gate (`crates/alpaca/src/orders_write.rs` uses `pt_gate::gate::OrderPermit`). R-681 / GR-48 (`crates/archtest/tests/boundaries.rs` `agent_and_model_closures_exclude_live_and_gate`) asserts the normal dependency closure of pt-model, and of pt-agent, excludes pt-gate. A probe adding `pt-alpaca` to `crates/model/Cargo.toml` failed that test with `pt-model reaches ["pt-gate"]`.

Answer (owner): **Move `is_loopback` to pt-core.** pt-core does not reach pt-gate. pt-alpaca re-exports it from `pt_alpaca::endpoints`, so its callers are unchanged. pt-model and pt-agent depend on pt-core only for it. R-681 stays strict. One new step moves the function, before X02. D-159 and ST-44 are amended to name the pt-core path as the single copy.

### Plan defects (no owner decision needed)

- `parse` in `crates/config/src/config.rs` returns `ConfigError::Invalid` only through the private `validate(cfg)`, which calls nothing in `sources.rs` or `agent.rs`. A serde hook in those files yields `Parse`, not `Invalid`, and cross-table rules (duplicate names, `of`, `agent.enabled`) need the whole `Config`. C22 and C25 list `config.rs#validate` under Uses only. Fix: each chain's first validation step (C22, C25) gains `crates/config/src/config.rs` in Files and adds one call line (`crate::sources::validate(cfg)?;`, `crate::agent::validate(cfg)?;`) to `validate`; later steps (C23, C24, C26, C27) add checks inside their own files only. Both chains edit adjacent lines of one function: state the merge order or add an After edge.
- Neither implementer has written code; their locked tests stay as they are: `crates/config/tests/validate_sources.rs` (C22), `crates/config/tests/validate_model.rs` (C25), `crates/model/tests/client.rs`, `crates/model/tests/client_timeout.rs` (X02).

### Added to revision 2 during the run

- M23: R-831 and R-832 contradicted each other (pruned expected_run_length 10.492558 vs unpruned 10.493715, difference 1.157e-3 > the 1e-3 tolerance). Sent by the coordinator; resolved in D-179 and D-180.
- The gap file `.devteam/state/gaps/frontier-research.md` (23 lines logged after revision 1) is closed by this revision.

### Q-R3: How does pt-agent read adjusted bars with features without reaching pt-gate?

Context: architecture section 5 and step U21 make pt-data a normal dependency of pt-agent (`tools.rs` uses `pt_data::view::StoreView`). pt-data depends on pt-alpaca, which depends on pt-gate, so R-681 refuses it, as it refused X02.

Answer (owner): **The caller supplies the view (option A).** `propose` and `ToolEnv` take a view loader; pt-cli passes one built on `StoreView::load`; pt-data becomes a dev-dependency of pt-agent only. No landed file moves. Rows U06, U08, U21, U22, R80 and R97 change (none built). R-681 stays strict.

## Revision 3: close the requirement gaps (2026-12-07)

Goal: "revise: close the requirement gaps in .devteam/state/gaps/frontier-research.md" (29 lines at the start of stage 2).

### Q-R4: Which build profile do the T3 wall-clock tests run in?

Context: `t3.yml` job `timing` runs `cargo test --workspace --locked -- --ignored` (debug). The R-870 bocpd test took 0.97 to 1.32 s of its 1 s bound in debug before the `ln_gamma` cache fix; at 9a8db18 it takes 0.25 to 0.30 s in debug and 0.06 to 0.07 s in release on the development machine. T3 reports; it does not gate landing.

Answer (owner): **Release.** `t3.yml` runs `cargo test --workspace --locked --release -- --ignored`. Every bound of Arch 8.3 and of landed GR-24 is a release-profile bound; R-870 and GR-46 name the profile. One `guardrails` step (integrator) edits `t3.yml`. The Proof of each uncommitted `#[ignore]` step gains `--release`.

### Q-R5: Does `ModelClient::new(endpoint: &str, path: &str, timeout: Duration)` get an ST-13 exception?

Context: two adjacent `&str` parameters; the signature is fixed by Arch 6.7 and R-836; X02 is built and its tests are locked. As built, `new` refuses a `path` that is not empty and does not start with `/`, and re-checks the joined URL with `is_loopback`, so swapped arguments return `EndpointNotAllowed`. Precedent: codebase-audit Q8 and Q10.

Answer (owner): **Exception row.** Standards 5.2 gains `ST-13 | pt_model::client::ModelClient::new(endpoint: &str, path: &str, timeout: Duration) | crates/model/src/client.rs`. No code step.

### Q-R6: What does `strip_markup` do with a closing tag that holds white space before `>`?

Context: as built a closing tag matches only the exact text `</name>` (any case). `</table >` is not found, the table counts as unclosed, and the rest of the filing is dropped. HTML allows white space after the tag name of an end tag.

Answer (owner): **Accept white space.** A closing tag is `</name`, zero or more white-space characters, then `>`, for `table`, `script` and `style`. One new T step in a new chain after `text-markup`; R-791 gains the acceptance rows; `SANITIZER_VERSION` stays 1. A bare `<` keeps its as-built behaviour (drops text up to the next `>`, or to the end).

### Q-R7: Must `parse` refuse a `sources[].host` that holds userinfo?

Context: as built (C22) the host is `https://` followed by a non-empty text without `/`, `?`, `#`; `https://user:key@data.example` and `https://data.example:8443` both parse. Error texts reach the append-only `fetches.error`.

Answer (owner): **Refuse userinfo.** A host holding `@`, white space or `\` returns `Invalid` naming `sources[<name>].host`; a port stays unchecked text. One new C step in a new chain after `config-sources` (C22 is not edited); one new requirement row.

### Assumptions (from the questions-mode architect; ratified as built unless stated)

Revision mechanics
- Committed steps and reviewed chains are not edited; a code or test change is a new step with a new ID in a new chain After the built one. New IDs continue at R-896, D-186, GR-54, T15, C34, D64, M27, X08, Z21.
- Every ratified choice is written into architecture.md section 6 and into the acceptance column of the named requirement; a choice no built test asserts gets a test-only step (no red phase).
- Fixes made in review are recorded as built and not reopened: T02 digit share over decoded, tag-stripped table text with strict `>` 15% and nested tables ending at their own `</table>`; M23/M25 cached `ln_gamma` terms and `OutOfDomain` for a non-finite summary; X02 `max_redirects(0)`, so a 3xx reply is `Http { status }`, plus the path and joined-URL checks.

text-markup T02 (R-791, Arch 6.8 "Filing sanitiser")
- Digit share = ASCII digits over non-white-space characters of the table's text after tag removal and entity decoding (`&nbsp;` counts as white space); dropped when `digits * 100 > non_space * 15`, so exactly 15% is kept and an empty table is kept. A table ends at its own `</table>`; a kept outer table has its nested tables judged on their own.
- Each removed tag and each removed table, script or style element leaves one space, which `clean` collapses; the tests compare after `clean`.
- `&nbsp;` decodes to U+00A0; entity names are case-sensitive (`&AMP;` is kept as written); only the six entities of Arch 6.8 decode.
- An opening tag is `<name` followed by `>`, `/`, white space or the end of the text; `<table` with no `>` at the end, an unclosed `<table ...>`, an unclosed `<script` and an unclosed `<style` each drop the rest of the text. One test-only row covers the bare `<table`.
- A bare `<` drops text up to the next `>`, or to the end when none follows (valid HTML writes `&lt;`).
- Order of work in `strip_markup`: numeric tables, then script, then style, then tags, then entities.

config-hash C28 (R-707, D-137)
- R-707 acceptance reads "followed by the four tables `[ingest]`, `[model]`, `[agent]`, `[tools]` with every default value, without `model.training_cutoff`": `[[sources]]` and `[[stocks]]` have no default entry and `training_cutoff` has no default value.
- A non-empty `sources` list writes `sources.len` and every field of every entry in file order, with `fields.len` and the `fields` entries in key order; `stocks` likewise with `stocks.len`; an empty list writes nothing.
- `model.training_cutoff` writes a line only when `Some`; `model.seeds` and `agent.tools` write one line when off the default.

skeleton-store-agent D53 (R-721, Arch 6.3)
- `NewBundle<'a> { sha256: &str, agent_id: &str, session: NaiveDate, cut_at: DateTime<Utc>, created_at: DateTime<Utc>, version: u32, body: &[u8] }`; `BundleRow` holds the same fields owned; both derive `Debug, Clone, PartialEq, Eq`.
- `bundles(None)` and `bundles(Some(agent))` are ordered by `session`, then `sha256`; R-721 gains the `None` order.
- `version` is `u32`, stored `INTEGER`; a stored value outside `u32` is `StoreError::Codec`.
- Every instant written by `crates/store/src/agent.rs`, and by `pit.rs` when built, is RFC 3339 UTC with `Z` and nine fractional digits, through the one helper of its module (ST-03), so text order equals time order (ST-36). `ops.rs` and `trading.rs` are unchanged.

config-sources C22, C24 (R-701, R-703, Arch 6.2)
- Host rule: `https://` plus a non-empty text without `/`, `?`, `#`; a trailing slash is refused; a port is unchecked; userinfo is refused per Q-R7.
- `fields.external_id` and `fields.published_at` are both required for every format except `document`; the error names `sources[<name>].fields.<field>`; R-701 gains the `published_at` case in a test-only step.
- A `}` with no open `{` in `request` is literal text, in `parse` and in `pt_sources::template::expand`.
- A stock error text is `stocks[<symbol>].<key> <rule>` with keys `symbol`, `cik`, `sic` (matches D-182); R-703 and the "Error text" row of Arch 6.2 are amended.
- The check order inside one `[[stocks]]` entry is not specified (as built: symbol in universe, repeated symbol, `cik`, `sic`), the same rule Arch 6.2 gives one `[[sources]]` entry; entries are checked in file order.

config-agent C25, C26 (R-704, R-705, Arch 6.2)
- `[model]` ranges are checked always; `endpoint`, `name`, `weights_sha256`, `training_cutoff` only when `agent.enabled` (C25 as built).
- `[agent]` ranges are checked always, in field order (`max_tool_calls` 0 to 32, `max_bundle_bytes` >= 1000, `max_text_chars` >= 50, `price_sessions` >= 1, `signoff_min_sessions` >= 1, `signoff_max_invalid_fraction` 0 to 1); then, only when enabled: tools non-empty, no repeated ID, each ID 1 to 40 Unicode characters, no character-set rule. Messages read `agent.<key> <rule>`. R-705 gains the untested rows (`max_tool_calls` lower bound, empty tool ID, `signoff_min_sessions` 0, fraction below 0) in a test-only step. (C26 as built.)

skeleton-model X02 (R-836, Arch 6.7)
- `ModelClient::new` returns `EndpointNotAllowed(<joined URL>)` for a `path` that is not empty and does not start with `/`, and for a joined URL that `is_loopback` refuses; Arch 6.7 "ModelClient URL" and R-836 gain the rows. The client follows no redirects (R-838). The signature stays (Q-R5).

stats-changepoint M25, M26 (R-833, R-870)
- An empty slice returns `TooFewObservations` whatever the parameters; when several `OutOfDomain` rules break, the variant is fixed and the message text is not an interface (as built: returns, `lambda`, `a`, `b`, `tail_mass`). R-833 gains "empty slice with `lambda = 0` returns `TooFewObservations`" in a test-only step.
- R-833 gains: a finite input whose summary is not finite returns `OutOfDomain`.
- The R-870 bocpd test uses `lambda = 250`, `a = 1`, `b = 0.0001`, `tail_mass = 1e-4` on 2,520 seeded returns uniform in about +-2%; R-870, Arch 8.3 and standards 5.1 name them. The profile is release (Q-R4).

Outside the gaps file, not changed by this revision
- Named entities other than the six of Arch 6.8 (for example `&rsquo;`, `&mdash;`, `&#160;`) are kept as written by `strip_markup`; S165 states no entity rule.

## Revision 4: close the requirement gaps (2026-12-08)

Source: the 26 lines of `.devteam/state/gaps/frontier-research.md` logged after revision 3.

### Q-R8: Which outbound HTTP clients honour the proxy environment variables?

`ureq` 3.5.2 reads `ALL_PROXY`, `HTTPS_PROXY`, `HTTP_PROXY` (and lower-case forms) and `NO_PROXY` into every agent unless `.proxy(None)` is set. `crates/alpaca/src/http.rs:77` and `crates/ops/src/alert.rs:132` do not set it; `crates/model/src/client.rs` does.

Answer: direct only, everywhere. The Alpaca client, the webhook client and `pt_sources::transport::HttpTransport` set `.proxy(None)`. The archtest `crates/archtest/tests/http_timeouts.rs` is extended to require `.proxy(None)` (and `.max_redirects(0)`) on every `src` agent builder. A host that reaches the internet only through a proxy cannot run `trader`.

### Q-R9: Must `load_api_keys` refuse a secrets file that holds an unknown top-level key?

Answer: strict for both loaders, as built by C29 (`#[serde(deny_unknown_fields)]`). Any top-level key other than `key_id`, `secret_key` and `sources` gives `ConfigError::Parse("secrets file is not valid")`. This is an observable change of the landed `load_api_keys`; R-708 gains the row. The owner confirms the real secrets file holds only those keys before config-hash lands.

### Q-R10: Which fetch starts the clock for `records.backfilled`?

Answer: the first successful fetch (status 200). `backfilled = 1` when `published_at` is strictly before the smallest `started_at` of the source's status-200 rows in `fetches`; a source with no such row gives 0. D66 (any status) is changed by a new step in `skeleton-store-pit`; R-715 gains the row.

### Assumptions (from the questions-mode architect; ratified as built unless stated)

Revision mechanics
- Committed steps and reviewed chains are not edited; each change is a new step with a new ID in a new chain After the built one, or a new step among the uncommitted steps of `skeleton-store-pit`. New IDs continue at R-905, D-194, GR-55, C38, D69, X08, Z22.
- Every ratified choice is written into architecture section 6 and the acceptance column of the named requirement; a choice no built test asserts gets a test-only step with no red phase.

skeleton-model X02 (Alpaca, webhook, mock-alpaca clients)
- `HttpClient::with_timeout` gains `.max_redirects(0)`: `ureq-proto` 0.7.1 strips only `authorization`, `cookie` and `content-length` on a redirect, so the `APCA-API-KEY-ID` and `APCA-API-SECRET-KEY` headers follow up to 10 redirects to any host. A 3xx reply becomes `AlpacaError::Rejected { status, message }`, one request sent, never retried; own requirement row. Precedent: `alert.rs` and `ModelClient` (R-838, D-189).
- `HttpTransport` (S03, unbuilt) also sets `max_redirects(0)`; a 3xx is logged as a fetch with that status and counted in `errors` (a source key in `auth_header` would follow a redirect).
- The 26 agent builders in `crates/mock-alpaca/tests/*.rs` gain `.proxy(None)`: test-only steps, split under STEP_MAX, no shared helper in `src`.
- One guardrails step extends `http_timeouts.rs` to assert `.proxy(None)` and `.max_redirects(0)` on every `src` builder.

skeleton-model X04
- A usage count written `2.0` is `Malformed`, as built (fail closed, D-168). R-883 gains the row; one test-only step.

config-hash C29, C30
- `fred = 3` and every other parse failure of the secrets file is `ConfigError::Parse("secrets file is not valid")`.
- `PT_SECRETS_FILE` unset or empty gives an empty map; set and naming a missing or unreadable file gives `ConfigError::Io`; group- or world-accessible gives `InsecureSecretsFile`. Arch 6.2 "absent file" becomes "no variable".
- `load_source_secrets` does not need `key_id` or `secret_key` in the file; `load_api_keys` from the file needs both (missing: `Parse`, empty: `MissingCredentials`).
- R-709 "equal to the file at `bb699fa`" is tested against the constant `EXAMPLE_AT_BB699FA` in `crates/config/tests/example_sections.rs`; a later intended change of an example value edits that constant in the same step.
- R-709 gains a row for `config/secrets.example.toml`: a mode-600 copy loads through `load_api_keys`; `load_source_secrets` gives an empty map, and one entry with the `# [sources]` block uncommented; only placeholder values. One test-only step.

skeleton-store-agent D54
- `put_proposal(&self, p: &NewProposal) -> Result<bool, StoreError>` and `proposals(&self, agent_id: &str) -> Result<Vec<ProposalRow>, StoreError>`, field types and derives as built (`ProposalRow` has `id: i64` first; `Debug, Clone, PartialEq, Eq`).
- A `status` outside `valid`, `invalid`, `error` returns `StoreError::Sql` (CHECK failure) and stores no row; the message text is not an interface.

skeleton-store-pit D51, D65-D68
- `Store::last_fetch_ok(source: &str, request_key: &str)` gets an ST-13 exception row in standards 5.2, as does the unbuilt `features_known(entity: &str, name: &str, ..)`.
- Derives as built: `NewPayload`, `FetchLog`, `NewRecord`, `RecordRow`, `RecordQuery`: `Debug, Clone, PartialEq, Eq`; `PutStats`, `RecordKind`: also `Copy`.
- `RecordRow` as built: `id: i64`, `source`, `kind: RecordKind`, `external_id`, `entity`, `published_at: Option<DateTime<Utc>>`, `received_at`, `available_at: DateTime<Utc>`, `backfilled: bool`, `payload_sha256`, `content_sha256`, `fields_json: String`.
- Canonical JSON of `fields` is `serde_json::to_string` of the `BTreeMap<String, String>` (keys in byte order, no white space, JSON escapes); `content_sha256` is the lower-case hex SHA-256 of that text; `fields_json` holds the same text. Same rule as the bundle (Arch 6.9).
- An empty `external_id` returns `StoreError::Invalid` and the batch stores nothing; a white-space-only id is accepted (`is_empty`, no trim). An empty `source` or `entity` is accepted.
- A repeat inside one batch counts as a duplicate (`[1a, 1a, 2b]` gives inserted 2, duplicates 1).
- `records_before` ties at one `available_at` are ordered by `id`; R-716 gains the row.
- "First" fetch is the smallest `started_at`, not the lowest `id`; `published_at` equal to it gives 0 (strict `<`). Status per Q-R10.

config-agent C27, C31
- `[tools]` ranges are checked in every config, `agent.enabled` or not (as D-192 for `[model]` and `[agent]`). R-706 gains the row.
- R-890 / C31 is test-only with no red phase: C25-C27 and C33 already run the validators in the R-890 order.

## Revision 5: close the requirement gaps (2026-12-09)

Source: the 17 lines of `.devteam/state/gaps/frontier-research.md` logged after revision 4. The questions-mode architect found no blocking decision; every line pins behaviour as built or follows an existing rule or tested boundary.

### Assumptions (ratified as built unless stated)

Revision mechanics
- Reviewed chains (`text-sestm`) and committed steps (`strategy-trend-a` H22, H23) are not edited. New IDs continue at R-918, D-204, T17, H41.
- Every ratified choice goes into architecture 6.5 / 6.8 and the acceptance column of the named requirement; a choice no built test asserts gets a test-only step with no red phase, in a new chain After the built one.
- A step whose requirement an earlier step of the same chain already satisfies is test-only with no red phase (T10; precedent W15, C31).

text-sestm T08, T09, T10
- `sestm_fit` keeps a private copy of `average_ranks` in `sestm.rs`: architecture section 5 and `crates/archtest/tests/boundaries.rs` forbid `pt-text` depending on a workspace crate. Arch 6.8 reads "by the rule of 6.5 `average_ranks`, private copy". (Owner may overturn.)
- `kappa`: linear interpolation between order statistics at position `q * (m - 1)` over the sorted `k_j` of the m words that occur in at least one article; 0 for no words; candidates `k_j >= kappa`.
- "Article includes word j" is count > 0; `y > 0` is positive (a label of 0 is not).
- `model.words` is in ascending byte order whatever the side; `o_plus[j]`, `o_minus[j]` belong to `words[j]`; a side with fewer candidates than `words_per_side` takes all of them.
- `s_i` is the summed count of the selected words in article i (S167-F24).
- R-797 pre-clip `O` is not a public interface; its acceptance is the in-module unit test of `sestm.rs` (`cargo test -p pt-text --lib`).
- Singular: `|det(W W')| <= 1e-12 * a * c`, with `a`, `c` the diagonal entries of `W W'` over the kept articles.
- R-799 order: (1) non-finite `y`: `NonFinite`; (2) fewer than 10 input articles: `TooFewArticles`; (3) 0 or 1 kept article: `TooFewArticles`; (4) singular `W W'`: `Singular`; (5) fewer than 10 kept articles: `TooFewArticles`. The locked equal-labels test (5 kept) gives `Singular`.
- R-798 values are compared within `1e-5`; `1e-6` is the bracket width of the golden-section search; the score is the midpoint of the final bracket. Architecture section 10 is corrected.
- `sestm_score`: `s` counts every model word in the document, including a word with `O+_j = O-_j = 0` (skipped in the likelihood only); `None` only when no model word occurs; such a document scores 0.5 within `5e-7`. Only a hand-built model holds such a word.
- One test-only step T17 pins: exactly one kept article, the interpolated `kappa`, tied labels sharing a mean rank, `y = 0` not positive, the zero-column word score.

strategy-trend-a H22, H23 and the unbuilt H24, H25
- As built: `combo.rs` has `pub const ID: &str = "tsmom-combo-v1"`, `LOOKBACK_MONTHS: [u32; 3] = [1, 3, 12]`, `TsmomCombo::new(ctx: &ToolContext)`; `sma.rs` has `ID = "sma10-v1"`, `MONTHS: u32 = 10`. Arch 6.5: every new strategy module has `pub const ID: &str`.
- `TsmomCombo` ignores `ToolContext.tsmom_lookbacks` (D-142 fixes 1, 3, 12).
- D-142 amended: `tsmom-combo-v1` is the landed `Tsmom` with lookbacks 1, 3, 12 over the symbols that pass a close guard. A symbol is `non_finite` when a close of the symbol or of the risk-free symbol on `asof` or a month-end anchor 1, 3 or 12 months back is not finite or is `<= 0`; a missing close is left to `Tsmom`; a bad risk-free close makes every symbol `non_finite` with no error. The R-806..R-809 edge-case row wins over the old Arch 6.8 row, which is rewritten.
- `non_finite` per tool: combo as above, checked before `insufficient_history`; `sma10-v1`: any of the ten closes not finite, after `insufficient_history`, a zero or negative close used as a number; `trend-ema-v1` (H24): `insufficient_history`, then `non_finite` for any of the K + 1 closes not finite, then `zero_vol`; `xsmom-v1` (H25): `insufficient_history`, then `non_finite` when `c(e_1)` or `c(e_12)` is not finite or `<= 0`.
- One test-only step H41 pins the unasserted cases (combo: negative close, bad close with a missing close; sma10: zero close gives a signal, missing close with a NaN close).
- In sma10, dropping P_0 from the mean and dividing the nine priors by 9 gives the same signal for every input (P_0 > (P_0 + S)/10 iff P_0 > S/9); that mutant is equivalent and no test can catch it.
- Landed `tsmom-v1` is not changed (decisions Q8 rule 2): a NaN close gives sign 0 and a zero or infinite close gives +1 or -1. Its closes come from `StoreView` (`Price`, strictly positive, checked on read), so the input cannot occur outside tests. Arch 6.8 records "closes finite and positive, guaranteed by `StoreView`" as a precondition of `tsmom-v1`. (Owner may overturn.)

## Revision 6: close the requirement gaps (2026-12-09)

Source: the 14 lines of `.devteam/state/gaps/frontier-research.md` from chains strategy-trend-b (H24, H25), strategy-erc (H26, H27) and strategy-pairs (H28, H29, H30), plus their round-1 review findings.

### Q-R11: which iteration does `erc_weights` use?

The printed update of S147-F106 / Arch 6.8 / D-146 (`x_i = beta_i(x)^-1 / sum_j beta_j(x)^-1` from `1/n`) has period 2 on every diagonal covariance and cannot give R-810's diagonal case (4/7, 2/7, 1/7, `converged == true`). K1561: S147 defers the algorithm to a source not in the digest.

Answer: **A, ratify the damped update as built.** `x_i <- sqrt(x_i / beta_i(x))`, normalised to sum 1; same fixed points (`x_i beta_i(x)` equal, S147-F105, S147-D13). D-146 and the Arch 6.8 `erc-v1` row are rewritten to it, citing S147-F106 for the fixed point and K1561 for the deviation. R-810 and R-811 stay. No code step. Standards section 4 gains the precedence row. Measured: 2,000 random one-factor covariances, n 2 to 12: damped converges 1,595, printed 373.

### Assumptions (ratified)

Revision mechanics
- New IDs continue at R-926, D-214, H42; question Q-R11.
- No committed step is edited; each ratified choice goes into Arch 6.5 / 6.8 and the acceptance column of the named requirement. A choice no committed test asserts gets a test-only step with no red phase in a new chain After the built one (`strategy-trend-b-pins`, `strategy-erc-pins`, `strategy-pairs-pins`).
- Exception, replan: chain `strategy-pairs` gains step H42 after H30 (see below), because the review fixes do not fit in H30.

strategy-trend-b H24 (R-808)
- Floating-point order as built: `r_1 = alpha`, `r_k = r_(k-1) * (1 - alpha)`; `sum r_k`, `sum r_k p_k`, `sum r_k abs(p_(k-1) - p_k)` each summed left to right from k = 1; `ref` and `sigma` are each sum divided once by `sum r_k`. This reproduces `96.42857142857143` and `9.285714285714286`. The `p_0 = ref` case keeps the literal.
- `TrendEma::new(ctx: &ToolContext)` reads `ctx.calendar`, `ctx.params.trend_ema_alpha`, `ctx.params.trend_ema_months`; reasons are the text values of `SignalSet.ineligible`.
- `trend_ema_months = 0` returns `StrategyError::Invalid` before the session check (variant pinned, message not an interface). `trend_ema_alpha` outside (0, 1) has no guard; config enforces the range (R-706).

strategy-trend-b H25 (R-809)
- A zero denominator (all ranks equal) gives signal 0 for every eligible ETF (as built through `demean_unit_gross`).
- `params_canonical` stays `from_month=12;to_month=2` (`FROM_MONTHS_BACK = 12`, `TO_MONTHS_BACK = 1`); labels are the month numbers of S134-D009 "MOM2-12".

strategy-erc H26, H27 (R-810, R-811)
- Empty matrix: empty weights, `converged == true`. Precondition: square, finite, diagonal > 0. Non-square or non-finite entry: inverse-volatility fallback from the diagonal, `converged == false`, `weights.len() == cov.len()`. A bad diagonal entry in the fallback is computed by the formula as is, not an interface; `erc-v1` cannot reach it.
- R-811's two-ETF case names `VolParams { com_days: 1e12, annualization: 261, min_obs: 20, max_obs: 300 }`.
- A covariance pair missing from `estimate_risk` is read as NaN, so `erc_weights` falls back.

strategy-pairs H28, H29 (R-812, R-813)
- `select_pairs` precondition: index vectors of one length, finite values; unequal lengths give SSD over the shorter length. The place of a non-finite SSD is not an interface.
- `pair_position`: the closing element may open the opposite position (`[2.5, -2.6]` gives -1); a NaN spread keeps the position; a NaN `mu` never opens; `sd` not finite or `<= 0` gives 0.
- Standards 5.2 gains `ST-13 | pt_strategy::pairs::pair_position(spreads: &[f64], mu: f64, sd: f64, entry: f64) | crates/strategy/src/pairs.rs` (signature fixed by Arch 6.5 and R-813). (Owner may overturn.)

strategy-pairs H30 (R-814) and replan
- Coverage rule: the formation window `F` is covered when its first session lies in the first calendar month of the window. Otherwise, or when `F` is empty, or when the half-year holds no session through `asof`, every universe ETF is `insufficient_history` and there is no signal. (Owner may overturn; alternative "within 7 calendar days of the window start".)
- A symbol without a close on a session of `F` or on `d0` is `insufficient_history`. A trading-period session where a leg has no close is skipped for that pair. R-814's "returns to B's level" fixture starts B with +0.1%, so `mu > 0`.
- `pairs-ggr-v1` has no `non_finite` reason; precondition closes finite and > 0 (`StoreView`), precedent D-211. `pairs_count = 0` divides by `max(pairs_count, 1)`.
- Replan: H30 keeps the coverage fix, the tolerance helpers and the main tests (about 386 lines). New test-only step H42 after H30 on chain `strategy-pairs`: "Pin the bars-after-asof result with the July half-year boundary", no red phase, Reqs R-814, Files `crates/strategy/tests/pairs_strategy.rs`, Proof `cargo test -p pt-strategy --test pairs_strategy`, about 55 lines.

Shared rules
- The private `close_on` copies (`tsmom.rs`, `combo.rs`, `trend_ema.rs`, `xsmom.rs`, `pairs.rs`) stay; standards section 4 gains the precedence row (ST-15 permits, does not require, a helper). (Owner may overturn.)
- `Erc` and `PairsGgr` keep no session check. The wrapper of `registry::build` (H38, unbuilt) returns `StrategyError::NotASession(asof)` for a non-session `asof` for all sixteen IDs before it calls the wrapped strategy; R-822 gains the acceptance case. (Owner may overturn.)

## Revision 7: close the requirement gaps (2026-12-11)

Source: the 10 lines of `.devteam/state/gaps/frontier-research.md` from chains strategy-alphas (H31, H32, H33) and strategy-features (H34, H35, H47, H36), plus their review notes.

### Q-R12: which report does `lazy-prices-v1` use when the newest report was released inside the trade month T?

Built (H35): only the newest `sim_cosine` point before cut(asof) is read; a release in month T makes the stock `not_in_window` from the release date to the end of the month, even when an older report lies in the window T-1..T-3. S165-X04 / X05: stocks enter in the month after release and are held for 3 months, rebalanced monthly.

Answer: **A, use the newest report released before month T.** The signal is constant within a trade month (S165-X05). One code step with a red phase in a new chain After `strategy-features`: Files `crates/strategy/src/lazy.rs` plus a new test file; implementable with the existing `HistoryView::feature` (repeat the lookup with `before = available_at` of a month-T point). Every committed test of `lazy_prices.rs` stays green unedited; a stock whose only report is in month T stays `not_in_window`. Arch 6.8 row, D-150 and R-819 amended; one new requirement row sourced to a new D-n.

### Assumptions (ratified)

Revision mechanics
- New IDs continue at R-933, D-224, H48, Q-R12.
- No committed step is edited. Each ratified choice goes into Arch 6.5 / 6.8 and the acceptance column of R-815 to R-820. A choice no committed test asserts gets a test-only step with no red phase in new chains `strategy-alphas-pins` (After `strategy-alphas`) and `strategy-features-pins` (After `strategy-features`), in new `*_pins.rs` test files.
- Gap items already asserted at the chain tips get only the requirement text: `non_finite` and the four other formulas through `Alpha`; the sestm tie order and NaN score; NaN `gpa` and NaN `sim_cosine`.
- The wrong comment at `crates/strategy/tests/lazy_prices.rs:164-165` ("October to December 2023") is corrected to "December 2023 to February 2024" by a step of `strategy-features-pins` that lists that file; comment only.
- `cards/research-alpha-mining.md` holds S149-D17..D35, C11, I02, I06 only in its "All items" list; the card is not edited. R-815's acceptance column quotes the definitions from `docs/reference/digest/sources/S149.md`.
- Conflicts K1547, K1551, K1552, K1576, K1686, K1687, K1727 to K1730, K1744 to K1761 stay as resolved; K1729 stays at three months.

strategy-alphas H31 (R-815), as built
- `delay(x, d)`: `None` for `d >= len`; `delay(x, 0)` is the last value; empty series `None`. `delta(x, d)`: `None` for `d >= len`; `delta(x, 0) = 0`.
- `sum`, `ts_min`, `ts_max`, `correlation` with `d = 0`: `None`. `correlation` with `d = 1`: `None`. A constant series gives its value in `sum`, `ts_min`, `ts_max`; the "constant series: `None`" edge row applies to `correlation` only.
- `returns` with fewer than two closes: `None`.
- Precondition: finite inputs, previous close > 0 (`StoreView`, D-211). Outside it, pinned as built and not a guarantee: `returns` with previous close 0 gives inf or NaN; `ts_min` / `ts_max` skip NaN (all-NaN window gives NaN); `sum` and `delta` propagate NaN; `sign(NaN)` is NaN; `sign(-0.0) = 0`.

strategy-alphas H32 (R-816), as built
- Bars needed: `006` 10, `009` 6, `012` 2, `023` 20, `101` 1. `alpha_value` takes the bare formula number (`"006"`); any other text gives `None`. `006` with enough bars and a constant open or volume window is `Some(NaN)`, hence `non_finite`.

strategy-alphas H33 (R-817), as built
- `insufficient_history` when the bars from `adj_bars(symbol, asof, needed)` are fewer than needed or their dates differ from the calendar sessions ending at `asof`.
- `non_finite` is tested on the value only, after `insufficient_history`; no input guard (precondition bar fields finite, D-211). (Owner may overturn; alternative: a guard on every field read.)
- `Alpha::new` with an unknown ID: `StrategyError::Invalid` pinned; text not an interface. `Alpha::signals` holds no kind check (the R-822 wrapper filters stocks) and holds its own `NotASession` check.

strategy-features H34 (R-818 `gpa-v1`), as built
- Every non-finite `gpa` is `no_feature`. Own `NotASession` check; the wrapper check also stays. `session_cut(asof)` of `None`: `StrategyError::Invalid`, unreachable for a real date, no test. A `financial` stock gets no entry and does not count toward the minimum of 5.

strategy-features H35, H47 (R-819 `lazy-prices-v1`), apart from Q-R12
- No session after `asof`: `Err(StrategyError::Invalid)`, variant pinned. Non-session `asof`: `NotASession`, tested before the next-session lookup. No financial skip (S165, D-150 name none). Non-finite `sim_cosine`: `no_feature`, tested before the window. "Fewer than 5" means fewer than 5 eligible stocks.

strategy-features H36 (R-820 `sestm-v1`), as built
- `FeaturePoint.period` is the ISO date `YYYY-MM-DD` (`NaiveDate::to_string`), compared as text with `asof` (R-730).
- Only the newest point before the cut is read; a newer point of another period hides an older point of period `asof`: `no_feature`.
- Non-finite score: `no_feature`, not counted in scored. A score exactly 0.5 (`==`): signal 0, no reason, not counted in scored (D-216: no tolerance band).
- Tie rule, replacing "ties by symbol order": one order, score descending then symbol ascending; the first N long, the last N short; N <= scored / 2, so the sides never overlap.
- Own `NotASession` check; the wrapper check also stays.

## Revision 8: close the requirement gaps (2026-12-11)

Source: the gap lines of `.devteam/state/gaps/frontier-research.md` from chains text-clean-format (T12, T13), model-reply-strict (X05), store-schema-constraints (D63) and store-features (D56 to D59).

### Q-R13: how do the unbuilt readers of documents select documents by record kind, entity and time window?

Built (D56): `documents_before(DocumentQuery { cut, known_by })` returns every document of every kind, entity and sanitizer version before the cut; `DocumentRow` carries `record_id` and no entity, kind or record field. The readers G46, G48 (`data-derive`), G51, G52 (`data-sestm`) and U13 (`agent-bundle`) need the entity or a record field and a bounded window.

Answer: **A, add a scoped read.** New chain `store-document-scope`, After `store-features`: one code step with a red phase; Files `crates/store/src/pit.rs` plus one new test file.
- `Store::documents_of(&self, q: &DocumentScope) -> Result<Vec<ScopedDocument>, StoreError>`.
- `DocumentScope<'a> { kind: RecordKind, entity: Option<&'a str>, available_from: Option<DateTime<Utc>> (inclusive), cut: DateTime<Utc> (strict), known_by: Option<DateTime<Utc>> }`.
- `ScopedDocument { document: DocumentRow, entity: String, external_id: String, fields_json: String }`, ordered `available_at`, `id`.
- The join and the cut live in one SQL statement, as in `records_before`. `documents_before`, `DocumentQuery` and the committed D56 tests stay unedited.
- `data-derive`, `data-sestm` and `agent-bundle` become After the new chain; one new requirement and one new D-n.
- The Uses of the unbuilt steps G46, G51, G52 and U13 are corrected to name the document read (plan defect).

### Assumptions (ratified)

Revision mechanics
- New IDs continue at R-940, D-232, Q-R13, D72, T18.
- No committed step is edited. A choice no committed test asserts gets a test-only step with no red phase in a new chain, in new test files: `store-features-pins` (After `store-features`; four steps, `crates/store/tests/pit_documents_pins.rs`, `pit_features_pins.rs`, `pit_universe_pins.rs`, `pit_text_models_pins.rs`) and `text-clean-format-pins` (After `text-clean-format`; one step, `crates/text/tests/clean_format_ranges.rs`).
- No chain for `model-reply-strict` or `store-schema-constraints`: requirement text only.
- No `conflicts.md` entry affects this revision. No new ST-13 exception.

text-clean-format
- T12 (R-879): every code point of each Arch 6.8 range is dropped (160 in all), as built in `crates/text/src/normalize.rs`. One new requirement row; the pin step loops over the full ranges.
- T13 (R-880): `clean(b"abc def", 6)` gives `abc de`, `truncated == true`; already asserted in `clean_cap.rs`; R-880's acceptance column gains the case; no step.

model-reply-strict X05 (R-882)
- A known role other than `assistant` returns `ModelError::Malformed`; the variant is pinned, the inner text is not an interface. R-882 and Arch 6.7 gain the statement; no step.

store-schema-constraints D63 (R-886)
- Closed at 52c36f4: each refusal compares a row count before and after, counted through `execute_raw` (`INSERT INTO temp.row_probe SELECT 1 FROM <table>`). R-886 names that method; no row-count API on `Store`; no step.

store-features D56 (R-717), as built
- `NewDocument<'a> { record_id: i64, sanitizer_version: u32, text: &'a str, text_sha256: &'a str, truncated: bool, duplicate_of: Option<i64>, stale: Option<bool>, available_at, computed_at: DateTime<Utc> }`; `DocumentRow`: `id: i64` first, then the same fields owned; `DocumentQuery { cut, known_by: Option<DateTime<Utc>> }`; derives `Debug, Clone, PartialEq, Eq`. D-191 (one field per column) extends to the `pit.rs` types.
- The store does not compute or check `text_sha256` or `available_at`; the caller supplies both.
- `records_without_document`: ordered by `id`, records of every kind. `documents_before`: ordered `available_at`, `id`; returns every sanitizer version and duplicates.
- Reader rule (Arch 6.8): per record, the document of the greatest `sanitizer_version` among those passing `known_by`. (Owner may overturn.)

store-features D57 (R-718), as built
- `NewFeature<'a> { entity, name: &'a str, version: u32, period: &'a str, value: f64, available_at, computed_at, inputs_sha256: &'a str }`; `FeatureRow`: `id: i64` first, then owned fields; derives `Debug, Clone, PartialEq`.
- A NaN or infinite value: `StoreError::Invalid`, whole batch refused, earlier rows untouched (precedent `put_records`, D-198).
- "Exact duplicate": equal to a stored row, or an earlier row of the same batch, in the migration 0007 UNIQUE key (`entity`, `name`, `version`, `period`, `inputs_sha256`); not stored, counted in `duplicates`, also when `value` or `available_at` differs. (Owner may overturn; alternative: `StoreError::Invalid` for a same-key row with another value.) Caller rule in Arch 6.3: a corrected value needs another `inputs_sha256` or `version` (S1-R65). Pinned.

store-features D58 (R-719), as built
- `UniverseMember { symbol: String, kind: String, tradable: bool }`; `kind` the text `etf` or `stock` (like `NewProposal.status`, D-200). An enum is not chosen: it would change a built type and a committed test. (Owner may overturn.)
- Empty `rows`: returns 0, stores nothing, the date stays unstored. A duplicate symbol in one batch or a `kind` outside the two: `StoreError::Sql`, whole batch rolled back. All pinned.

store-features D59 (R-720), as built
- `NewTextModel<'a> { name: &'a str, version: u32, fitted_through: NaiveDate, params_json, body_json: &'a str, n_articles: u32, created_at: DateTime<Utc> }`; `TextModelRow`: `id: i64` first, then owned fields; derives `Debug, Clone, PartialEq, Eq`.
- Two versions with one name and `fitted_through`: `text_model_before` returns the highest `version` among those with `created_at <= known_by`; a greater `fitted_through` wins over a higher `version`. Pinned.

## Revision 9: close the requirement gaps (2026-12-12)

Source: the 16 gap lines of `.devteam/state/gaps/frontier-research.md` from chains ops-direct (Q23), strategy-registry (H37, H39), strategy-features-pins (H55), skeleton-sources (S01, S02) and data-view (G54).

### Q-R14: what does `extract` store for a mapped field, other than `external_id` and `published_at`, whose JSON value is an array or an object?

R-730 reads the headline field `symbols` as comma text (`AAPL,MSFT`); a JSON pointer alone cannot produce that text from a JSON array. The digest holds no wire format of any source (Arch 2.3).

Answer: **A, join scalars, reject the rest.** An array whose elements are all scalars (string, number, boolean) is stored as the scalar texts joined with `,`; an empty array gives the empty text. An object, or an array that holds an object, an array or a null, rejects the row with the field name as the reason. A list tag reaches R-730 as `AAPL,MSFT` with no change to G51; an element that itself holds `,` cannot be told from two elements; a mapping that points at an object shows in `rejected=<n>` of `trader ingest tick`.

### Assumptions (ratified)

Revision mechanics
- New IDs continue at R-946, D-240, Q-R14, E46, G55, H57, S21: the highest in use are R-945, D-239, Q-R13, E45, G54, H56, S20.
- No committed step is edited and no step is added to an in-flight chain (`data-view`, `skeleton-sources`, `strategy-registry`, `strategy-features-pins`). Each pin goes in a new single-step, test-only chain After the chain it pins: `alpaca-direct-test` (After `alpaca-direct`), `strategy-registry-pins` (After `strategy-registry`), `sources-instant-pins` (After `skeleton-sources`), `data-view-pins` (After `data-view`). One new step S22 goes at the head of the unbuilt chain `sources-io`. No existing chain gains an After.
- `skeleton-sources` keeps its five steps; only requirement text and the Reqs wording of its uncommitted step S02 change; the locked `crates/sources/tests/extract_rows.rs` stays unedited.
- No `conflicts.md` entry affects this revision: K1746 stays resolved by Q4; K1664 belongs to the later intraday phase. No new ST-13 exception, no new guardrail row.

skeleton-sources S02 (R-772)
- A body that `serde_json::from_slice` refuses, a `rows` pointer that finds nothing, and one that finds a non-array each return `SourcesError::Shape`; R-772 and the shared edge row gain it. The inner text names the pointer or the JSON type found, holds no value of the body, and is not an interface.
- R-772's acceptance is extended to exactly what the locked test asserts (D-130, D-132): `rows = ""` reads a top-level array; an empty array gives no rows and no rejects; the three `Shape` cases; a string with escapes is kept verbatim; two equal rows are both returned (the store collapses them, R-715); the second row with `realtime = "soon"` gives `rejected == [(1, "published_at")]` and keeps `a1`. S02 Reqs stay `R-772`; R-775 (S05) keeps the cases S02 does not reach. The shared edge row "R-772 to R-775" is split per requirement.
- A missing or JSON `null` value of a field other than the two reserved ones: the field is omitted and the row kept (owner may overturn; alternative: reject the row). R-727, R-728 and R-786 presuppose stored records that lack a mapped field; the payload is stored whole (S1-X13).
- Scalars, one rule for every mapped field: a string verbatim, no trim; a number as the `to_string` of the parsed `serde_json::Number` (`7` gives `7`, `3.1` gives `3.1`, `1e2` gives `100.0`); `true` and `false` as those texts (owner may overturn the number text; alternative: the `arbitrary_precision` feature). No record field reaches a money path.
- `external_id`: missing, `null`, an array, an object or the empty text rejects the row with reason `external_id`; a number or boolean is its scalar text (`put_records` refuses a whole batch for an empty ID, Arch 6.3).
- `published_at`: the scalar text goes through `parse_instant`; `None`, missing, `null`, an array or an object rejects the row with reason `published_at` (D-132). No other field is parsed as an instant.
- One reject per row: the first failing check in the order `external_id`, `published_at`, then the other fields by name. `index` is the zero-based position in the row array; `rejected` is in index order; `rows` keeps body order. A row that is not an object is rejected with reason `external_id`.
- A pointer is read by `serde_json::Value::pointer`; one that finds nothing is a missing value.
- `external_id` and `published_at` are not copied into `fields`. `entity` is not reserved in `extract`. `source` is `spec.name`; `kind` is the store kind of `spec.record_kind`; `payload_sha256` and `received_at` are the arguments. `extract` removes no duplicate.
- A format `extract` does not read returns `SourcesError::Shape`: `json_columns` and `csv` until S06 and S07, `document` always.
- `Extracted` and `Rejected` derive `Debug, Clone, PartialEq, Eq`.
- New requirement row (the value rule with the Q-R14 answer) proven by step S22 at the head of `sources-io`, Files `crates/sources/src/extract.rs` and `crates/sources/tests/extract_values.rs`. S05 (R-775) gains the cases: no `id`, `id` an object, `id` the empty text, `id` `null`, `id` a number kept.

R-773 and R-774 (S06, S07, unbuilt)
- `json_columns`: `rows` must find an object, else `Shape`; every mapped pointer must find an array in it, else `Shape`; mapped arrays of unequal length give `Shape`; row `i` holds the `i`-th elements under the value and reject rules above; unmapped arrays are not read; length 0 gives no rows and no rejects.
- `csv`: a body that is not UTF-8 gives `Shape`; lines starting `#` before the header are skipped; the header is the first other line; a mapped column missing from the header, or no header, gives `Shape`; a cell is text verbatim after RFC 4180 unquoting; an empty cell of an ordinary field is kept as the empty text; an empty `external_id` or `published_at` cell rejects the row; a record whose cell count differs from the header's is rejected with reason `columns`; `index` is the zero-based data record.

skeleton-sources S01 (R-771, D-132), as built at a8eb0f8
- Return type `Option<DateTime<Utc>>` (Arch 6.4); tests compare `to_rfc3339` text; `chrono` and `chrono-tz` are already in Arch section 5 and in S01's Files.
- R-771 gains the tested case `2024-07-01` gives 2024-07-02T03:59:59Z.
- Clock changes (S65-X03, late never early): a repeated autumn local time takes the later instant, `2024-11-03T01:30:00` gives 06:30:00Z; a skipped spring local time moves forward one hour, `2024-03-10T02:30:00` gives 07:30:00Z. Date-only: `2024-03-10` gives 2024-03-11T03:59:59Z, `2024-11-03` gives 2024-11-04T04:59:59Z.
- Fractional seconds are optional in both zone-less forms and kept: `2024-03-01T10:00:00.5` gives 15:00:00.5Z. A zone-less value without seconds stays `None`.
- One new requirement row with step S21 in `sources-instant-pins`, Files `crates/sources/tests/parse_instant_pins.rs`: the cases above plus `2024-03-10T01:59:59` (06:59:59Z), `2024-03-10T03:00:00` (07:00:00Z), `2024-11-03T00:59:59` (04:59:59Z), `2024-11-03T02:00:00` (07:00:00Z).

ops-direct Q23 / landed E45 (R-906, Arch 10)
- Step E46 in `alpaca-direct-test`, Files `crates/alpaca/tests/http_direct.rs` only, aligns the landed test with Arch 10: it saves and restores the eight variables and asserts `ErrorKind::WouldBlock`, as `crates/ops/tests/alert_direct.rs` does (owner may overturn; alternative: record E45 as an exception in Arch 10). `crates/alpaca/src/http.rs` is unchanged.

strategy-registry H37, H39 (R-821, R-824)
- The edge row of R-821, R-822, R-824, R-825 is split: `NotASession` from the wrapper belongs to R-822 only; the others state `n/a (R-822)`.
- R-821 names the fixture as built: default `ToolParams`, `tsmom_lookbacks = [1]`, `risk_free` R, ETFs A, B, C, stocks S1, S2, a calendar of 2024-01-31, 02-29, 03-28, 04-01, no store.
- `tsmom-combo-v1` gives `lookback_months=1,3,12;risk_free=<ctx.risk_free>` whatever `ctx.tsmom_lookbacks` holds, as built. R-824 gains the string; one new requirement row with step H57 in `strategy-registry-pins`, Files `crates/strategy/tests/registry_params_pins.rs`.
- With `ctx.tsmom_lookbacks = [1, 3, 12]` the strings of `tsmom-v1` and `tsmom-combo-v1` are equal; the IDs differ. Recorded, no change.

strategy-features-pins H55 (R-939)
- Case (1) is written with full instants: S9's second point is period `2024-03-27` at 2024-03-28T13:00:00Z; S8's first is period `2024-03-27` at 2024-03-28T11:00:00Z. Text only; the committed test is unedited.

data-view G54 (R-725, Arch 6.4), as built at 5b715d1
- `StoreView::load` reads the rows of the three names of Arch 6.4 (`gpa`, `sim_cosine`, `sestm_score`), of every version; any other name gives `None` (owner may overturn; alternative: a new store read that lists an entity's feature names). A step that adds a feature name to `derive` must list `crates/data/src/view.rs`.
- Tie: among rows of equal `available_at` before the cut, the greater store `id` is returned, as `MemoryView` (R-673) (owner may overturn; alternative: greatest `computed_at`).
- One new requirement row with step G55 in `data-view-pins`, Files `crates/data/tests/view_features_pins.rs`: the tie in both load modes; `sim_cosine` and `sestm_score` served; a stored row of a fourth name gives `None`.

## Revision 10: close the requirement gaps (2026-12-13)

Source: the 15 gap lines of `.devteam/state/gaps/frontier-research.md` from chains validate-leak (V30) and skeleton-sources (S03, S04).

### Q-R15: what do `fetches.request_key` and `payloads.request_key` hold once requests carry placeholders?

Built (S04): the `request` text as written, unexpanded, in both tables. `Store::last_fetch_ok(source, request_key)` is the due check of R-781; `{from}` and `{to}` change at each New York date change (Arch 6.2).

Answer: **the request with `{symbol}`, `{cik}`, `{series}` filled and `{from}`, `{to}` left as written.** One key per fan-out value, stable across days; `min_interval_minutes` holds for every source at every interval (R-781). The dates sent are not stored; they follow from `started_at` and `lookback_days` of the config in force. S16 builds the key apart from the sent request (a private function of `crates/sources/src/tick.rs`). A `once` source without a placeholder keeps the key as built; the key of a `for_each = "record"` request is the `document_url` text; a body already stored keeps the key of its first fetch (`ON CONFLICT DO NOTHING`). R-781, R-782, R-785, R-786 and Arch 6.3 / 6.4 gain the rule.

### Q-R16: is the body of a reply with a status other than 200 stored in `payloads`?

Answer: **not stored, as built.** S1-X13 is read as covering bodies that can yield records; the fetch row (status, `sha256` NULL, `error` `unexpected HTTP status <n>`) is the record of the reply. The append-only `payloads` table cannot grow from a failing source. No code change; pinned by a test-only step.

### Q-R17: what does `tick` do when `put_records` fails after the fetch row and the payload are stored?

Answer: **abort as built; the R-782 edge row is amended.** Any store failure (`log_fetch`, `put_payload`, `put_records`) ends the tick with `SourcesError::Store`, whose text reaches the caller. The reachable `put_records` failures are store-wide, so the next source would fail too. R-784 covers reply, transport and shape failures only. No code change; pinned by a test-only step that adds a raising `BEFORE INSERT ON records` trigger through the public `Store::execute_raw` (`crates/store/src/db.rs:59`).

### Assumptions (ratified)

Revision mechanics
- New IDs continue at R-950, D-249, Q-R15, S24: the highest in use are R-949, D-248, Q-R14, S23.
- No committed step is edited; no step is added to `skeleton-sources`, `validate-leak` or `store-document-scope`.
- One new test-only chain `skeleton-sources-pins`, After `skeleton-sources`, no red phase, two steps in new files: S24 `crates/sources/tests/http_transport_pins.rs`, S25 `crates/sources/tests/tick_pins.rs`. Their dev-dependencies are already in `crates/sources/Cargo.toml`. No chain gains an After. Every S25 case uses a `once` source without a placeholder, so it holds before and after S13 to S17.
- Rows of unbuilt steps gain text only: S09 (R-778), S13 (R-781), S15 (R-784), S16 (R-785), S17 (R-786). No chain for `validate-leak`: requirement text only.
- No `conflicts.md` entry affects this revision (K1744 stays resolved by Q4). No new ST-13 exception, no new guardrail row.
- The S04 gap line on the locked `tick_basic.rs` fixture without `[ingest] user_agent` is closed: the committed fixture holds `user_agent = "pt-test/1.0"`; the C23 rule behaved as specified.

validate-leak V30 (R-823), as built at 9258a12
- "The fourteen new IDs" are `registry::IDS` without `tsmom-v1` and `bh-volscaled-v1`: `tsmom-combo-v1`, `sma10-v1`, `trend-ema-v1`, `xsmom-v1`, `erc-v1`, `pairs-ggr-v1`, `alpha101-006-v1`, `alpha101-009-v1`, `alpha101-012-v1`, `alpha101-023-v1`, `alpha101-101-v1`, `gpa-v1`, `lazy-prices-v1`, `sestm-v1` (6 ETF, 8 stock). R-823 lists them.
- The two landed IDs stay outside R-823: R-617 covers `Tsmom::signals` and `estimate_risk` (owner may overturn; alternative: a test-only step V38 in a new chain `validate-leak-pins`).
- R-823 names the fixture as built: 300 weekday sessions from 2023-01-02; `RFR`, 4 ETFs, 12 stocks; `tsmom_lookbacks = [1, 3]`; `asof` at index 270 to 298; features `gpa`, `sim_cosine`, `sestm_score` per stock, 36 points before the cut and one at each session cut from `asof` on, all of period `asof`; signals compared by bits, with `asof` and `ineligible`; every ID gives a signal in at least one case; at least one case has a real replacement.
- `trend_ema_months = 6`, outside the `[tools]` range 12 to 120: `ToolParams` holds no range check and the property does not depend on the window length (owner may overturn; alternative: a longer fixture with the config minimum 12).
- `asof` is never the last session: `lazy-prices-v1` returns `StrategyError::Invalid` without a next session (Revision 7). The R-823 edge row gains both statements.

skeleton-sources S03 (R-777), as built
- Timeout: `SourcesError::Transport(<text of the ureq error>)`; the variant is pinned, the inner text is not an interface and holds no header value.
- `Host(String)`: the refused base URL as given; text not an interface; a base URL is a test-hook value and holds no secret (owner may overturn; alternative: the source name, by the D-187 precedent).
- "The expanded path": the URL sent is the base URL text followed by the request text, unchanged; the transport expands and encodes nothing. R-777 text only.
- A request that does not start with `/`: `HttpTransport::get` returns `SourcesError::Path(<request>)` before the secret lookup and before any request, because `https://host` followed by `@other.example/x` addresses another host. Config already refuses such a `request`; the reachable case is a `document_url` of R-786 (S17), which then counts as a failed fetch. Arch 6.13 gains the second use of `Path`. Pinned by S24, the `@` form included.
- A missing secret: `SourcesError::Secret(<sources[].secret>)`, the key name of the secrets file (Arch 6.13), not the source name; looked up at `get`, not at `new`, so one source without a key does not stop the others. Pinned by S24 with a source `macro` and `secret = "fred"`.
- `sleeper`: `new` and `with_base_urls` accept it and drop it until S09 (R-778) stores it with the limiter of D-165.
- Derives as built: `Fetched` `Debug, Clone, PartialEq, Eq`; `HttpTransport` `Debug` (key redacted by `Secret`).
- One new requirement row (the `Path` refusal and the `Secret` key name) proven by S24, sourced to a new D-n.

skeleton-sources S04 (R-782, R-784), as built
- `SourceReport` derives `Debug, Clone, PartialEq, Eq`; `Transports` derives `Clone, Copy` with a `Debug` that prints presence only. Arch 6.4 gains both.
- `fetched` counts every call of `Transport::get`, whatever its result, including the refusals `Secret` and `Path`. A source whose transport is `None`: `fetched 0, errors 1`. A transport `Err`: `fetched 1, errors 1`. Each writes a `fetches` row of status 0 with `sha256` NULL (owner may overturn; alternative: `fetched` counts replies only). Pinned by S25.
- `fetches.error`: the Display text of the `SourcesError` for a transport `Err`; `unexpected HTTP status <n>` for a status other than 200; a text naming the transport kind for `None` (not an interface); NULL for status 200, also when `extract` fails.
- Order as built: clock reading, `get`, `log_fetch`, `put_payload`, `extract`, `put_records`; `received_at` is the clock reading taken before the request.
- `entity` passed to `extract` is the source name until S16 applies the `once` rule (R-785).
- The shared edge row "R-782 to R-784" is split per requirement.
- One new requirement row proven by S25: the key of a placeholder-free request in both tables; the `None` and `Err` transport counts and rows; the non-200 row (Q-R16); the failed `put_records` through an `execute_raw` trigger (Q-R17).
- A fan-out source whose `request` lacks its fan-out placeholder sends identical requests that share one key; recorded, no config rule added.

## Revision 11: close the requirement gaps (2026-12-13)

Source: the 13 gap lines of `.devteam/state/gaps/frontier-research.md` from chain skeleton-agent (U01, U02, U03). skeleton-agent is parked at U03: Arch 6.6 / 6.9 give no Rust field list for `BundleInputs`.

### Q-R18: how is "at most 4 decimal places" judged for a proposal value, and what decimal text does `to_json` store?

Built (U02, `fraction` in `crates/agent/src/proposal.rs`): the scale as read is tested (`d.scale() > 4`); a JSON string is read by `Decimal::from_str`, then `Decimal::from_scientific`; a JSON number is read through serde_json's f64 print. String "0.60000" is refused, number 0.60000 is accepted; `to_json` keeps the scale read, so equal allocations can store unequal text.

Answer: **value rule.** A value is accepted when, as read, it is a multiple of 0.0001: `fraction` returns `d.normalize()` and tests the scale after it. String "0.60000" and number 0.60000 are both 0.6; "0.33333" stays `too_many_decimals`. `Allocation` holds normalised decimals, so `to_json` text is canonical ("0.6", "1", "0") and equal allocations give equal `allocation_json` and equal `previous_allocation` bytes. A JSON number is still read as serde_json reads it. One code step with a red phase, U29, in chain `agent-proposal` before U10 (file `proposal.rs`, a new test file); no committed step is edited. The R-748 edge row "5 refused" becomes "5 significant places refused".

### Q-R19: which type do bundle prices and scores have (`close`, `sim_cosine`, `gpa`, `sestm`)?

Answer: **`f64`.** R-741 requires "a NaN price is written `null`", Arch 6.9 states floats, the `bars` tool (R-738) and `HistoryView` give `f64`, and standards section 4 row 15 allows floats outside money paths; `bundle.rs` is not in the money-file scan.

### Q-R20: which reason refuses a proposal with no `allocation` key, or an `allocation` that is not an object?

Answer: **`not_json`, as built.** The closed list of eight reasons of Arch 6.9 is kept.

### Q-R21: where does U13 get the `backfilled` flag of a headline row?

Answer: **from the record.** `ScopedDocument` carries no `backfilled`; U13 reads the flag of a headline from its record through `records_before` (kind `Headline`, the same window) matched on `document.record_id`. U13 Uses gains `crates/store/src/pit.rs#records_before`. The landed chain `store-document-scope` is not changed.

### Assumptions (ratified)

Revision mechanics
- New IDs continue at R-952, D-256, Q-R18, U29: the highest in use are R-951, D-255, Q-R17, U28.
- No committed step is edited (U01, U02 stay as committed); rows of the uncommitted U03, U05, U10, U11, U12, U13, U15 gain text or Uses only.
- No `conflicts.md` entry affects this revision; Arch 2.3 gains one gap row; no new ST-13 exception; no new guardrail row.
- Pins of ratified choices that no committed test asserts go in new test files: reason precedence and value cases in U10 (`proposal_invalid.rs`, R-748); one new test-only chain `agent-format-pins`, After `skeleton-agent`, with a known-answer test of `agent_id` and an exact-text test of `to_json` / `from_json`.
- U03 is re-cut in design mode if its estimate exceeds STEP_TARGET (types with identity keys first, record sections second); the split keeps every field in the first step so no later step breaks a struct literal.

U01, agent ID (R-740, Arch 6.6): ratified as built; the format is written into Arch 6.6
- Canonical text: one line per component, each `<name>=<byte length of value>:<value>` and a line feed, in this order: `model_name`, `weights_sha256`, `prompt_sha256`, `bundle_version`, `tools` (the count), one `tool` line per tool in ascending byte order, `temperature` (`normalize().to_string()`, revision 1), `seeds` (the count), one `seed` line per seed in the given order, `max_tokens`, `max_tool_calls`. Integers in base 10. The ID is `agent-` and the first 8 digest bytes in lower-case hex.
- `canonical` stays private; the format is an interface because stored proposals, bundles and the trial registry are keyed by the ID. R-740 gains one known-answer row, proven by the pin chain.
- Text values are hashed as given (no case folding); a repeated tool is hashed twice (config refuses it when the agent is enabled).

U02, proposal (R-747, R-748, Arch 6.9): ratified as built except Q-R18
- A refusal is `AgentError::Proposal(<reason>)` with the bare reason name as the whole field; Display `proposal refused: not_json`; `proposals.reason` holds the bare name.
- `parse` returns `weights` with one entry per allocatable ID, omitted IDs at 0; `from_json` returns the IDs written and applies every other rule of `parse`. `Allocation` derives `Debug, Clone, PartialEq`.
- `to_json`: `{"allocation":{"<id>":"<decimal>",...},"cash":"<decimal>"}`, keys in byte order, no white space, every weight written, zeros included, decimals as JSON strings in the text of Q-R18.
- `not_json` covers: text that is not one JSON object after `str::trim` (a byte-order mark is not white space); text before or after the object; no `allocation` key; an `allocation` that is not an object; a value that is not a string or a number; a string that neither `Decimal::from_str` nor `Decimal::from_scientific` reads.
- Precedence: (1) `not_json` for the parse; (2) top-level keys in written order, per key `duplicate_key` then `unknown_key`; (3) no `allocation`: `not_json`; (4) a repeated ID inside `allocation`: `duplicate_key`; (5) no `cash`: `missing_cash`; (6) an ID that is not allocatable: `unknown_strategy`; (7) per value, allocation entries in written order then `cash`: `not_json`, `out_of_range`, `too_many_decimals`; (8) `sum_not_one`. The first failing test names the reason. R-748 gains one case per adjacent pair.
- Exponent forms are read (`"6e-1"` is 0.6); `"-0"` is accepted as 0.
- R-748 "`NaN`, `1e400` and a nested object give `out_of_range` or `not_json`" is fixed to `not_json` for all three.

U03, bundle (R-741, R-743, Arch 6.6, 6.9): new specification
- Field list in `crates/agent/src/bundle.rs`; every type derives `Debug, Clone, PartialEq`, has public fields and is built by struct literal; no constructor, no `Default`:

      pub const BUNDLE_VERSION: u32 = 1;
      pub struct BundleInputs { pub agent_id: String, pub session: NaiveDate, pub cut_at: DateTime<Utc>, pub created_at: DateTime<Utc>,
          pub universe: Vec<UniverseRow>, pub strategies: Vec<StrategyRow>, pub previous_allocation: Option<Allocation>,
          pub prices: Vec<PriceRow>, pub macro_rows: Vec<MacroRow>, pub events: Vec<EventRow>, pub filings: Vec<FilingRow>,
          pub fundamentals: Vec<FundamentalRow>, pub headlines: Vec<HeadlineRow> }
      pub struct UniverseRow    { pub symbol: String, pub kind: String }
      pub struct StrategyRow    { pub id: String, pub allocatable: bool }
      pub struct PriceRow       { pub symbol: String, pub date: NaiveDate, pub close: f64 }
      pub struct MacroRow       { pub series: String, pub date: String, pub value: String, pub available_at: DateTime<Utc>, pub backfilled: bool }
      pub struct EventRow       { pub name: String, pub scheduled_at: DateTime<Utc>, pub backfilled: bool }
      pub struct FilingRow      { pub symbol: String, pub form: String, pub period_end: String, pub available_at: DateTime<Utc>, pub sim_cosine: Option<f64>, pub backfilled: bool }
      pub struct FundamentalRow { pub symbol: String, pub gpa: f64, pub period_end: String }
      pub struct HeadlineRow    { pub id: i64, pub symbol: String, pub available_at: DateTime<Utc>, pub text: String, pub stale: Option<bool>, pub sestm: Option<f64>, pub backfilled: bool }

- `macro` is a reserved word of Rust: the field is `macro_rows`, the JSON key stays `macro`.
- `Allocation` is `crate::proposal::Allocation`; bundle.rs reads it and never constructs it (ST-38). bundle.rs depends on no workspace crate. U03 adds `chrono` to `crates/agent/Cargo.toml`.
- `version` is written from `BUNDLE_VERSION`, not an input.
- `backfilled` is derived: `build` writes the count of rows with `backfilled == true` among the `macro`, `events`, `filings` and `headlines` rows it writes (after truncation, R-743, the kept rows). The row flag is not written inside a row. `fundamentals` rows carry no flag. R-736 is reworded to the row flags and the written count.
- `macro.date`, `macro.value`, `filings.form`, `filings.period_end`, `fundamentals.period_end` are text as stored, cleaned by `load_inputs`; `build` cleans nothing.
- JSON shapes (keys in byte order inside every object): `version` number; `agent_id` string; `session` `YYYY-MM-DD`; `universe` `[{"kind","symbol"}]`; `strategies` `[{"allocatable","id"}]`; `previous_allocation` `null` or the object `proposal::to_json` writes; `prices` one object keyed by symbol, each value an array of `{"close","date"}`, one key per symbol of `universe` or of a price row, `[]` for a universe symbol without a row; `macro` `[{"available_at","date","series","value"}]`; `events` `[{"name","scheduled_at"}]`; `filings` `[{"available_at","form","period_end","sim_cosine","symbol"}]`; `fundamentals` `[{"gpa","period_end","symbol"}]`; `headlines` `[{"available_at","sestm","stale","symbol","text"}]` (`id` orders and is not written); `backfilled`, `truncated` numbers. `None` and a non-finite float are `null`.
- Instants are RFC 3339 UTC with `Z` and `SecondsFormat::AutoSi`; one writer in bundle.rs, reused by the tool results of U08.
- Order: `build` sorts every section by the Order column of Arch 6.9; rows equal in that key are ordered by their remaining fields (floats by `total_cmp`), so shuffled inputs give equal bytes. Repeated rows are written as given.
- `build` returns `String` and has no failure path. In U03 it writes `truncated` 0 and does not read `max_bytes`; U15 adds the drop rule of R-743.
- `sha256_hex(text)` is the lower-case hex SHA-256 of the UTF-8 bytes; R-741 gains the known answer of the empty text.
- Key byte order must not depend on a serde_json feature (`preserve_order` is not enabled); R-741 asserts nested key order.

Effects on unbuilt steps of `agent-bundle` (text and Uses only)
- U11: `prices` come from `Store::bars_asof(.., Adjustment::All, data.feed, .., Some(created_at))`; the close is converted with `to_f64`. `previous_allocation` is `proposal::from_json` of the stored `allocation_json`.
- U13: see Q-R21.

## Revision 12: close the requirement gaps (2026-12-13)

Source: the 15 gap lines of `.devteam/state/gaps/frontier-research.md` from chain skeleton-agent (U03, U04, U05, U06). Built code read at U03 f6e5c89, U30 efa6a71, U04 68ad431, U05 1805b88, U06 1e287ac.

### Q-R22: among `observation` records of one entity that share one `available_at`, which are "the latest 3" for `macro`?

Built (U05): one `records_before` read walked from the end; the tie falls to the greatest store `id` (payload row order). Every row first stored by one fetch shares one `available_at`, so the tie is the common case.

Answer: **order by `available_at`, then `published_at` (`None` first), then `id`.** Independent of the payload's row order and of the text of the field `date`. One code step with a red phase on `crates/agent/src/store_view.rs`, in chain `agent-bundle` before U11, with a new R row. U05's committed tests stay green (no tie in them); U06 is untouched.

### Q-R23: does the agent ID's prompt hash cover more than `SYSTEM_PROMPT`?

Answer: **no; `prompt_sha256` is `sha256_hex(SYSTEM_PROMPT)`**, for both `model_calls.prompt_sha256` and `AgentSpec.prompt_sha256`, as U06's tests assert. The tool definitions of `toolspec::definitions()` and the framing of `initial_messages` / `data_block` are not in the agent ID; they are covered by known-answer pins (A2, A3).

### Q-R24: is the unbounded `records_before` read of `load_inputs` kept?

Answer: **kept, with a T3 measure.** The single read with `entity = None`, `available_from = None`, `limit = u32::MAX` is ratified (D-262 gives the same limit for U13). Arch 8.3 gains one T3 row: `load_inputs` on 50,000 `observation` records of 20 entities before the cut, under 1 s in release profile, built by one test-only step. No optimisation without a measurement.

### Assumptions (ratified)

Revision mechanics
- New IDs continue after R-958, D-264, Q-R21, U35.
- No committed step is edited: U01 to U06 and U30 stay as committed.
- No `conflicts.md` entry affects this revision. No new guardrail row except the T3 measure of Q-R24.
- New code steps go in `agent-bundle` (After skeleton-agent, file `store_view.rs`, before U11). New test-only pins go in `agent-format-pins` as new test files.

Ratified as built (wording or pins only)
- A1 (U03, R-741 (4)): both offsets are from 2024-03-01T21:00:00Z. R-741 and the Arch 6.9 Instants row are reworded to "1,500 microseconds after 2024-03-01T21:00:00Z" and "1 ns after 2024-03-01T21:00:00Z".
- A2 (U04): the separator between the two blocks is two line feeds. Pinned: `initial_messages("{\"v\":1}", {a})` gives the user content `<<<DATA bundle>>>\n{"v":1}\n<<<END bundle>>>\n\n<<<DATA allocatable>>>\n["a"]\n<<<END allocatable>>>`.
- A3 (U04): the allocatable list is a compact JSON array of strings in byte order, as `serde_json` writes it, passed through `data_block`; the empty set is `[]`. Both messages have empty `tool_calls` and no `tool_call_id`.
- A4 (U04): `SYSTEM_PROMPT` is the text of `crates/agent/prompts/system-v1.txt` at 68ad431: 960 bytes, ASCII, ending in one line feed, SHA-256 `2d91ef9c152bad4e94cfdffbcac372d17ac4a90c0ce25975633217bd61ca2853`. Pinned by that hash plus the schema line. A new wording is a new agent ID (D-128).
- A7 (U05): `load_inputs` returns `universe` in symbol order and `strategies` in id order. The order of `macro_rows` and of the record lists of U11 to U13 is not specified, because `build` sorts every section.
- A8: "latest 3" counts records, not distinct dates. A correction is its own record (S1-R65).
- A10 (D-263): a test-only pin: a `value` of 5,000 characters gives a row `value` of `agent.max_text_chars` characters; `date` likewise.
- A11 (Arch 6.6): `Result<T>` in every `pt-agent` signature of Arch 6.6 reads `Result<T, AgentError>`. No alias is declared.
- A12 (U05): `session_cut` returning `None` gives `AgentError::Invalid("no session cut on <date>")`; a store read failure gives `AgentError::Store(<Display of the StoreError>)`; a `fields_json` that is not a JSON object of strings gives `AgentError::Store("fields of record <id>: ...")`. No message text is an interface.

Not ratified as built (code changes)
- A5 (U05): with no snapshot, kind is `stock` when the symbol is in `[[stocks]]`, else `etf` (R-732). Built by the uncommitted U14 (R-828 amended, with a red case). R-759 is reworded "as built by U05 every configured instrument is `etf`; U14 applies `[[stocks]]`".
- A6 (U05): `entity` is cleaned with `agent.max_text_chars` wherever it is written: `macro.series`, `filings.symbol`, `headlines.symbol`, and `entity` and `external_id` in the `records` tool result. Grouping for "latest 3 per entity" stays on the stored entity. One code step with a red phase for `series` in `agent-bundle` before U11; text only for the unbuilt U12, U13 and U08.

U06 (readings as committed at 1e287ac; R-751 gains text only)
- A14: the bundle hash is `sha256_hex(build(&load_inputs(store, cfg, agent_id, allocatable, session, created_at), cfg.agent.max_bundle_bytes))`; `created_at` is the clock reading cut to whole seconds. `bundles.sha256`, `model_calls.bundle_sha256` and `proposals.bundle_sha256` hold that one hash.
- A15: `created_at` of `model_calls` and `proposals` rows is one reading of the clock when the row is written, not truncated; `latency_ms` is `ChatReply.latency_ms`, never compared in a test. For the unbuilt U25 (R-753): a call that ends in a `ModelError` logs `latency_ms` 0.
- As built by U06 and left to later steps: `tools: []` until U09; a model error or a refused reply returns `Err` and stops at that seed until U25; no reuse of a stored bundle `created_at` until U26; the allowlist is not applied until U27.

## Revision 13: close the requirement gaps (2026-12-13)

Source: the 22 gap lines of `.devteam/state/gaps/frontier-research.md` from chains agent-toolbox (U07 77e591b, U08 ac58777) and skeleton-cli (R79 7408ac4).

### Q-R25: does `parse_call(name: &str, arguments_json: &str, limits: &ToolLimits)` get an ST-13 exception?

Answer: **an exception row.** Standards 5.2 gains `ST-13 | pt_agent::toolspec::parse_call(name: &str, arguments_json: &str, limits: &ToolLimits) | crates/agent/src/toolspec.rs`, reason "a swap is refused": `arguments_json` is parsed first and no tool name is a JSON object, so swapped arguments always return `AgentError::Tool("arguments are not a JSON object")` (the criterion of Q-R5, `ModelClient::new`). No code step, no test change. `BlockLabel` (D-268) stays the rule where a swap is not refused. The row lands before the review of chain agent-toolbox.

### Q-R26: where is the `[[stocks]]` rule of the `features` tool enforced?

Answer: **`ToolLimits` gains `pub stocks: &'a BTreeSet<Symbol>`.** `parse_call` refuses `features` for a symbol outside it with the reason `symbol is not a stock`; every `ToolCall` stays inside the limits of Arch 6.6 (S157-X09). One code step with a red phase at the head of the unbuilt chain `agent-tools` (After agent-toolbox, before U21): Files toolspec.rs, run.rs, the committed tests/toolspec.rs (the one struct literal of its helper gains `stocks`), one new test file. No row of U08 or U09 changes: U09 builds `ToolLimits` with the two fields of Arch 6.6 and the new step adds the third.

### Plan defect (no owner decision)

`toolspec::definitions()` (Arch 6.6) is built by no step; U09 (R-752) needs it and its Files exclude toolspec.rs. One new step in agent-toolbox between U08 and U09, Files toolspec.rs and one new test file, with a new R row; U09 Uses gains `toolspec.rs#definitions`, `toolspec.rs#parse_call`, `toolspec.rs#ToolLimits`, `tools.rs#execute`. Revision 13 writes the eight entries exactly (order, description text, parameter schemas with the bounds of 6.6, the three feature names as an `enum`) and pins them by a known answer (D-266: the text reaches the model and is not in the agent ID).

### Assumptions (ratified)

Revision mechanics
- New IDs continue at R-964, D-272, Q-R25, U41, R105, standards precedence row 48.
- No committed step is edited (U07, U08, R79 stay as committed). No `conflicts.md` entry affects this revision. No new guardrail row.
- Pins of `parse_call` go in a new test-only chain After agent-toolbox, placed after the Q-R26 step so no struct literal breaks later. Pins of `trader ingest tick` go in a new test-only chain `skeleton-cli-pins`, After skeleton-cli, in a new test file.

agent-toolbox U07 (R-745, Arch 6.6)
- Reason texts as built are a closed list written into Arch 6.6 and pinned: `arguments are not a JSON object`; `unknown tool`; `missing argument <key>`; `unknown argument`; `<key> must be a string`; `<key> must be an integer from 1 to <max>` (252, 365, 50); `id is not a configured strategy tool`; `symbol is not in the universe`; `kind is not a readable record kind`; `entity must be at most 32 characters of A-Z a-z 0-9 . _ -`; `name is not a known feature`; and, from Q-R26, `symbol is not a stock`. No reason repeats text taken from the call.
- Precedence as built, pinned: arguments parse, then tool name, then missing key (in the listed order of required keys), then unknown key, then each argument in the order of the code. `("submit_order", "not json")` gives `arguments are not a JSON object`.
- Numbers as built: read with `as_u64`; `5.0`, `1e1`, `"5"`, negative values and values above `u32::MAX` are refused (D-201).
- Feature names: `gpa`, `sim_cosine`, `sestm_score` (Arch 6.4, D-246). The private copy in toolspec.rs stays beside the one in crates/data/src/view.rs (`pt-agent` may not depend on `pt-data`, D-185). D-246 gains "a step that adds a feature name lists toolspec.rs and view.rs". Pins: the three accepted; `close`, `GPA`, `sestm` and the empty text refused.
- `"entity": null` is refused with `entity must be a string`; the schema of `definitions()` gives `entity` type `string`, not nullable.
- Duplicate keys: the last value wins, as `serde_json` reads it; pinned `{"symbol":"QQQ","symbol":"SPY","sessions":5}` gives `Bars` for SPY. The proposal parser keeps `duplicate_key` (money path).
- A non-ASCII entity is refused; an empty entity is accepted as `Some("")` and selects the records of the empty entity.
- Derives as built: `ToolCall` `Debug, Clone, PartialEq`; `ToolLimits` `Debug, Clone, Copy`; public fields.

agent-toolbox U08 (R-746, Arch 6.6), ratified as built
- `UniverseList` calls `store_view::load_inputs` and writes its `universe` rows as `bundle::build` does, so the tool matches the bundle after U14. The cost (the unbounded observation read of R-961 per call; an unparsable observation record gives an error result) is accepted; R-961 measures it.
- `ToolEnv` has a hand-written `Debug` that omits `view` (`dyn HistoryView` is not `Debug`); ST-22 holds.
- Record field names are written as stored; field values, `entity` and `external_id` are cleaned (Revision 12 A6).
- `days` gives `available_from = cut_at - days * 24 h`, inclusive, an exact duration; a clock change inside the window does not move it.
- The `error` text of a tool message, for a refused parse (U09) and an `execute` failure (U08), is one rule: `{"error":"<Display of the AgentError>"}`. The exact texts are pinned by the pin chain.

skeleton-cli R79 (R-767, Arch 6.10)
- Status 500: the line is `fred fetched=1 not_due=0 payloads=0 records=0 duplicates=0 rejected=0 errors=1`, exit 1 (D-253, D-250). Pinned.
- Second tick: `fred fetched=0 not_due=1 payloads=0 records=0 duplicates=0 rejected=0 errors=0`, exit 0, no request (R-781). R-767 gains the text; R104 keeps its row.
- `<NAME>`: the source name in upper case and nothing else; a name holds only `a-z`, `0-9`, `_` (R-701). The variable of every configured source is read, whatever its transport. A refused value exits 1 with empty standard output before the store is opened (order: config, transport, store). Pinned with a source `fred_2`.
- Not ratified as built: a set, empty `PT_SOURCE_URL_<NAME>` is refused with exit 1, as `PT_ALPACA_DATA_URL` is. One code step with a red phase on cmd_ingest.rs in the unbuilt chain cli-ingest.
- Alpaca keys: `trader ingest tick` and `trader ingest probe` load no Alpaca key while no configured source has `transport = "alpaca"`, as built. From R86, with such a source the keys and endpoints are loaded through `wiring::build_client`; a failure exits 1 before any request. R-875 and row R86 gain text only.
- `auth_header` before R-874: an empty secrets map; such a source gives `<name> fetched=1 not_due=0 payloads=0 records=0 duplicates=0 rejected=0 errors=1`, no request, exit 1. R85 replaces the map by `load_source_secrets`. Pinned.
- R-855 (unbuilt R83): after the tick of R-767 on the real clock both records are backfilled (Q-R10), so the line is `fred last_ok=<instant> records=2 backfilled=2`. Text only.

### In-file unit tests of `crates/agent/src/proposal.rs` (recorded for the coordinator; no owner answer)

Source: the coordinator's message to the architect during Revision 13, after the T2 mutation gate (GR-45) reported three surviving mutants of `crates/agent/src/proposal.rs` (U02, chain skeleton-agent). Fix-up `ce401a6`, squashed into U02; chain tip `102455c`, whose tree equals that of `ce401a6`. Not an owner answer: the owner may overturn it.

- `crates/agent/src/proposal.rs` is the second source file allowed to hold a `#[cfg(test)] mod tests`, beside `crates/text/src/sestm.rs` (Revision 5, architecture D-207). The module holds two tests, `the_top_visitor_expects_a_json_object` and `the_entries_visitor_expects_a_json_object`: `serde_json::from_str::<Top>("1")` and `::<Entries>("1")` each fail with the text ``invalid type: integer `1`, expected a JSON object at line 1 column 1``.
- Reason: the `expecting` text of the private visitors `TopVisitor` and `EntriesVisitor` cannot be observed through the public API, because `read` maps every `serde_json` error to the reason `not_json`; a public helper that only a test calls would break ST-15.
- The third mutant (`||` to `&&` in `fraction`) is caught through the public API by the test `a_weight_above_one_is_refused_even_when_the_sum_is_one` of `crates/agent/tests/proposal_valid.rs`: `{"allocation":{"tsmom-v1":"1.5"},"cash":"-0.5"}` is refused with `out_of_range`.
- The two texts are no interface: they are the text of `serde_json` 1.0.157 around the word group `a JSON object`. A `serde_json` upgrade that rewords them changes the two tests in the same commit.
- No other source file gains an in-file test by this entry. The reviewer of chain skeleton-agent does not flag the module. The behaviour that Revision 11 and Revision 12 ratify is unchanged: `ce401a6` adds 29 lines to `proposal.rs`, all inside the test module, and 9 lines to `proposal_valid.rs`.
- No step, no requirement ID and no plan row is added; R-747 gains text.

## Revision 14: close the requirement gaps (2026-12-13)

Source: the 14 gap lines of `.devteam/state/gaps/frontier-research.md` from chains skeleton-cli (R80, uncommitted; R79 b5da60a) and agent-toolbox (U09 efeda6f).

### Q-R27: what does `propose` do with a reply that asks for more tool calls than `agent.max_tool_calls` has left?

Answer: **hard cap, whole reply refused.** A reply whose calls would take the count of the seed above `agent.max_tool_calls` ends the seed with status `error`, reason `tool_limit`; none of its calls runs. D-156 ("at most `agent.max_tool_calls` per seed") holds exactly. One code step with a red phase on `crates/agent/src/run.rs` at the head of the unbuilt chain `agent-loop`, before U25, with one new R row and one new test file. U09 is not edited. No new text reaches the model.

### Plan defect (no owner decision): help_flags.rs

R80's Files gain `crates/cli/tests/help_flags.rs`; R80 adds `--session` to `DESIGNED` (21 to 22 entries) in its own commit, as R67 (39eeabb) did with `--out`; R80's Proof gains `--test help_flags`. New row R-970 (D-280): the allowed flags are the 21 of `DESIGNED` at be771c0 plus `--session`. Standing rule in Arch 10: a step that adds a flag lists help_flags.rs and adds the flag in the same commit. `docs/design/paper-trader-fixes/` is not edited.

### Assumptions (ratified)

All assumptions of the Revision 14 questions report are ratified as listed there, in particular:
- Revision mechanics: new IDs from R-970, D-280, Q-R27, U45, R108; no committed step is edited (U07, U08, U41, U09, R79); rows of uncommitted R80, R90, R107 gain text, Files or Proof only; no new guardrail row, no new ST-13 exception.
- `trader agent propose` (R80): check order stage (exit 4), config, `agent.enabled`, `ModelClient::new`, owner file, store, session checks, `propose`; every refusal exits 1 with empty standard output and one JSON `error` log line on standard error, no request and no row; interface texts `agent is not enabled`, `<date> is not a stored session`, `session not complete: <date>`, `model.endpoint`; not a stored session is tested before completeness; complete means `session_cut(session) <= now` (D-125 kept); `--session` required until R90 (missing or malformed exits 2); no `agent` command loads an Alpaca key; exit 1 when the primary seed is not `valid`; until U25 a refused final reply makes `propose` return `Err` (no line, exit 1). R-859 gains the two session checks; R-876 keeps the default session and `no completed session`.
- Gap 6: a second `propose` prints the stored statuses and applies the same exit rule, no request; proven by R107. Gap 7: closed by replan 8.
- U09 as built: `tool_limit` returns `Ok`, outcome `(seed, "error")`, one proposal row `error`/`tool_limit`, allocation NULL, the limit-meeting reply is a `model_calls` row `ok`, the next seed runs; `max_tool_calls = 0` is the same with reason `tool_limit`; every request carries `tools = definitions()`; the assistant message and tool messages follow Arch 6.7 (content as replied or null, raw arguments, tool_call_id the call's id); call ids echoed as given; a reply with content and calls is a tool reply; `turn` from 0 per request; every call counts toward the limit; `ToolLimits.symbols` from the `[[universe]]` symbols of the config, without the risk-free symbol.
- Pins: R108 in `skeleton-cli-pins` (new `crates/cli/tests/agent_propose_pins.rs`, R-971); one test-only step in `agent-toolbox-pins` for the U09 behaviour above.
- Arch 6.10 row `trader agent propose`: Exit gains "2 on an argument error; 4 below stage `dry_run`".

### Q-R27 placement: the hard cap is built by U09 (recorded for the coordinator; no owner answer)

Source: the coordinator's message to the architect during Revision 14, after the review of chain agent-toolbox returned changes requested on U09 (`efeda6f`). Not an owner answer: the owner may overturn it.

- Review finding: `propose` as built by U09 checks the limit once per reply, so a reply with several calls at the limit runs them all. That breaks D-156 ("at most `agent.max_tool_calls` per seed"), R-752 and `standards.md` section 4 row 52 (the `universe` read "at most `agent.max_tool_calls` times per seed").
- The chain agent-toolbox is reopened for that finding. The hard cap of Q-R27 is built as a fix-up of U09, inside U09's Files: `crates/agent/src/run.rs` and `crates/agent/tests/propose_tools.rs`, which gains the tests of a reply with several calls at the limit.
- This replaces the step placement of the Q-R27 answer ("one code step with a red phase on `crates/agent/src/run.rs` at the head of the unbuilt chain `agent-loop`, before U25, with one new R row and one new test file. U09 is not edited"). The behaviour of the answer is unchanged: a reply whose calls would take the count of the seed above `agent.max_tool_calls` ends the seed with status `error`, reason `tool_limit`, and none of its calls runs.
- No step is added to `agent-loop`. No R row is added for the cap: R-752 is amended. The plan row of U09 is unchanged.
- New IDs, in place of those of the assumptions above: R-970 (`help_flags.rs`), R-971 (R108), R-972 (the pins of the U09 behaviour); U45 is the test-only step of `agent-toolbox-pins`.
- The same review finds the ST-14 loop of U08 in `crates/agent/src/tools.rs` (`for row in rows { push }`). It is fixed as a fix-up of U08 in the same reopening; the open-finding note of `standards.md` and `guardrails.md` "Revision 13" is closed.

## Revision 15: close the requirement gaps (2026-12-13)

Source: the 18 gap lines of `.devteam/state/gaps/frontier-research.md` from chains skeleton-cli (R81 6bd8446) and agent-bundle (U11 93f9569, U12 0ca1f02, U13 3509204), and the Revision 15 questions report.

### Q1 (window with no session before `session`), recorded for the coordinator

Keep Arch 6.8: the locked U13 test was given `put_sessions(&[2024-02-29, 2024-03-01])` before U13 was built (coordinator fixture fix, implementer BLOCKED: locked-test), and U13 is committed as 3509204. An empty calendar (`NotFound`) and a calendar with no session before `session` both give `available_from = None`, no error. R-827 gains "the store holds the sessions 2024-02-29 and 2024-03-01" and the inclusive start instant 2024-02-29T21:00:00Z.

### Q-R28: may a proposal of an earlier session stored after a bundle was built change that bundle on rebuild?

Answer: **no; bound by `created_at`.** `previous_allocation` is the latest `valid` proposal of the primary seed with a session before `session` whose row `created_at` is before the bundle's `created_at` + 1 s, read through `Store::proposals(agent_id)`. One code step with a red phase in agent-bundle after U13 (store_view.rs, one new test file); R-742 amended. `StoredAgent` keeps `effective_allocation` unchanged. Residual: an out-of-order run inside the same second is not detected.

### Q-R29: does `load_inputs` map a record entity to a configured stock?

Answer: **stored entity, no mapping** (as built by U12, D-269). Arch 6.9 gains: a `filing` or `headline` record whose entity is not the stock symbol has `sim_cosine` / `sestm` null and shows its entity as `symbol`. Section 9 gains the owner step: filing and headline sources of stocks use `for_each = "stock"` or `"symbol"`, or map `entity` to the symbol. U13 looks up `sestm_score` by `ScopedDocument.entity` as stored (as built).

### Q-R30: after U14, which symbol set drives `prices` and `fundamentals`?

Answer: **the bundle `universe`.** `prices` per row of `universe`; `fundamentals` per `universe` row of kind `stock`. Built by the uncommitted U14 (same Files); R-828 gains two cases. The committed tests of U11 and U12 store no snapshot and pass unedited. The tools keep the config sets (`ToolLimits.symbols`, `ToolLimits.stocks`).

### Q-R31: is a re-stated `event` or `filing` one row per stored version?

Answer: **every version is a row** (as built, the A8 precedent, S1-R65). No code; R-736 gains the text and one pinned case.

### Assumptions (ratified)

All assumptions of the Revision 15 questions report are ratified as listed there, in particular:
- Revision mechanics: new IDs from R-973, D-285, Q-R28, U46, R109; no committed step is edited (R79, R80, R81, U36, U37, U38, U11, U12, U13); U12 takes no fix-up (399 of 400 lines); new code steps go in agent-bundle after U13, each with its own new test file; pins go in a new test-only chain `agent-bundle-pins`, After agent-bundle, in new test files; no new guardrail row and no new T3 measure.
- R81 (R-864) ratified as built, text only: the seed record and the exact `macro`; "no order row" via `Store::execute_raw("UPDATE orders SET state = state")` returning 0; the stored allocation and `model_calls` texts. Plan row R81 Uses omissions (execute_raw, records_before, bundles, model_calls, put_sessions, MockModel) are recorded.
- U11 (R-742, D-169) as built: the `bars_asof` read from 0001-01-01, last `agent.price_sessions` bars (bars counted, not sessions); "the session before" is strictly before the session via `session - 1 day`, subject to Q-R28; primary-seed edge cases as built.
- U12 (R-736, D-263, D-269) as built: "per stock" is `[[stocks]]` until U14 (then Q-R30); events `cut_at < scheduled_at <= cut_at + 336 h`; filings `cut_at - 720 h <= available_at < cut_at`; `sim_cosine` on the stored entity and `external_id`, last by `available_at` then id; latest `gpa` by `available_at` then id; event name, filing form and period_end cleaned; `scheduled_at` parsed as stored; pinned at the edges.
- U13 (R-827) as built: `sestm` is the `sestm_score` row of the stored entity with `period` the session, `available_at < cut_at`, `computed_at <= created_at`, last by `available_at` then id; the window start inclusive and the cut exclusive.
- Not ratified as built: `FundamentalRow.period_end` is cleaned with `agent.max_text_chars` (6.6 rule, D-158, Revision 12 A6 precedent): one code step with a red phase in agent-bundle after U13, one new test file. The unbuilt `features` tool cleans its `period` likewise.
- The `universe` tool's per-call cost (it calls `load_inputs`) is accepted without a measure.

## Revision 16: close the requirement gaps (2026-12-13)

Source: the 14 gap lines of `.devteam/state/gaps/frontier-research.md` from chains sources-io (S06 c5af824, S07 057fcd9, S08 46384b2, S09 held) and agent-bundle (U16, U17), and the Revision 16 questions report. The full assumption list of that report is recorded below, because the report itself is not stored.

### Q-R32: how does a test of R-778 control the clock of the per-source limiters of `HttpTransport`?

Answer: **a third constructor; the two existing ones unchanged.** `pub fn with_clock(cfg: &IngestCfg, secrets: BTreeMap<String, Secret>, clock: Arc<dyn MonoClock>, sleeper: Arc<dyn Sleeper>, base_urls: BTreeMap<String, String>) -> Result<Self>`. `new` and `with_base_urls` keep their signatures and pass one `pt_alpaca::limiter::SystemClock::new()`. No landed caller and no locked test is edited. S09 keeps its Files; its Uses gain `crates/alpaca/src/limiter.rs#MonoClock` and `#SystemClock`. The test uses one fake that is both clock and sleeper, the sleeper advancing the clock, as `crates/alpaca/tests/limiter.rs` does. The wait is exact: 60 s less the limiter-clock time since the oldest of the last `max_requests_per_minute` requests of the source (`RateLimiter::acquire` as landed). R-778 states: limit 2, three requests of one source at one clock instant record one wait of exactly 60 s and all three are served; requests at 0 s, 10 s, 25 s record one wait of exactly 35 s; three sources record none; a full window of one source records no wait for another. The uncommitted `rate_limit.rs` is rewritten by the tester.

### Assumptions (ratified)

Revision frame
- A1. No row of a committed step is changed; committed tests stay unedited; the requirement text of S06, S08, U16 and U17 is amended to state behaviour as built.
- A2. New test-only chain `sources-io-pins`, After `sources-io`, two steps: S26 (`crates/sources/tests/shape_pins.rs`) and S27 (`crates/sources/tests/extract_order_pins.rs`). No red phase: a failing case is a defect of built code to report.
- A3. One new test-only step U52 at the end of the unstarted chain `agent-bundle-pins` (after U51), file `crates/agent/tests/replay_known_pins.rs`.
- A4. New IDs start at R-979, D-293, S26, U52; the question is Q-R32.
- A5. S09 stays in `sources-io` with its ID; its row gains text only (Uses per Q-R32).

S06 (R-773), ratified as built
- A6. "Arrays of unequal length" means the arrays the mapped pointers find; an array no pointer maps is not read, whatever its length or element type (already asserted by `an_unmapped_fourth_array_changes_nothing`). No step.
- A7. Length is compared against the first mapped array in field-name order; which array the inner text of `Shape` names is not an interface.
- A8. A `fields` pointer of a `json_columns` source is read by `serde_json::Value::pointer` in the object that `rows` finds (Arch 6.4 row `json_columns`).
- A9. Pinned by S27: a pointer written from the body root (`/recent/acc` with `rows = "/recent"`) finds nothing and returns `Shape`; a nested pointer (`/cols/acc`) reads a nested array; `rows = ""` makes the root object the rows object; an empty field pointer finds the object, no array, and returns `Shape`.
- A10. `json_columns` and `csv` rows pass through the same `read_row` as `json_rows`: the first failing check in the order `external_id`, `published_at`, then the other mapped fields in name order; one reject per row. For `csv`, `columns` comes before all three.
- A11. New requirement row, proven by S27: `acc` `[null,"x2"]` with `accepted` `["soon",<valid>]` gives `[(0, "external_id")]`; `accepted` `["soon",<valid>]` with `form` `[{"a":1},"10-Q"]` gives `[(0, "published_at")]`; a `csv` record with an empty `id` cell and the `published` cell `soon` gives `(i, "external_id")`. S27 also holds the cases of A9.

U16 (R-750), ratified as built, plus one pin
- A12. The replay check of R-750 is the cut axis (D-153): the random documents and features of U16 have `available_at >= cut` and `computed_at <= created_at`, so the cut alone must exclude them. R-750 gains that wording; the committed test is unedited.
- A13. The knowledge axis is already stated per reader: features and documents computed at or before `created_at` (Arch 6.9; R-736, R-827); bars fetched at or before `created_at` (R-742, R-975); proposals bound by `created_at + 1 s` (R-973, D-285).
- A14. New requirement row, proven by U52 (architect's reading): on the seeded store of R-750, three fixed seeds insert documents (a newer `sanitizer_version` of a stored headline included) and features of the three names with `available_at` before the cut and `computed_at` after `created_at`, and `valid` proposals of earlier sessions with a row `created_at` at or after `created_at + 1 s`; `load_inputs` and `build` give the same bytes each time. Control: one `sestm_score` row available before the cut and computed at `created_at` changes the bytes.
- A15. Stated in R-750, no step: `records` hold no stored-at instant; `available_at` is the later of `published_at` and `received_at` (`put_records`), and `tick` writes the clock reading as `received_at`, so no tick stores a record available before a cut already passed. A record put by hand with an earlier `received_at` changes a rebuild; residual, accepted.
- A16. No clause for universe snapshots: `universe_snapshots` holds no stored-at instant; by R-732 a snapshot holds the configured symbols with the kinds of `[[stocks]]`, the fallback rows of `load_inputs` (D-287), and `build` orders `universe` by symbol.

U17 (R-870), ratified as built
- A17. The measure of Arch 8.3 and R-870: `bundle::build` from 500 `HeadlineRow` values of 100 ASCII characters, one minute apart, over 40 symbols (`index mod 40`), with 40 `UniverseRow` values of kind `stock` and one `PriceRow` per symbol; every other list empty; no previous allocation. The test also asserts that the parsed text holds 500 headlines. No step.
- A18. `max_bytes = 1,000,000`, the upper bound of `agent.max_bundle_bytes` (6.2), so no headline is dropped. The truncation path is not timed: `build` finds the drop count by bisection, at most 11 writes of the bundle for 500 headlines.

S08 (R-776, `shape`), ratified as built
- A19. R-776 says "the five lines".
- A20. Result: the lines joined by `\n`, no line end after the last; no line gives the empty text.
- A21. Line: `<pointer>: <type>`; types `string`, `number`, `bool`, `null`, `array[<n>]` with `n` the element count.
- A22. Pointer: RFC 6901 from the body root. The root is the empty text: a scalar root gives `: number` (or its type); an array root gives `: array[n]`, then the lines of its first element under `/0`.
- A23. Object: no line of its own, at the root or nested; its members follow in byte order of the key. An empty object gives no line, so `{"a":{}}` gives the empty text.
- A24. Array: its own line, then the lines of its first element under `<pointer>/0`, whatever the element: an array (`/a/0: array[n]`, then `/a/0/0`), a scalar (`/a/0: string`), an object (its members). An empty array gives `<pointer>: array[0]` alone.
- A25. Key order is byte order, not document order: `serde_json` without `preserve_order`. S26 pins it with unsorted keys, so a workspace build that turns `preserve_order` on fails the full check. The committed test name `describes_keys_and_types_in_document_order` is a misnomer and stays.
- A26. Key escaping: `~` as `~0`, `/` as `~1` (RFC 6901), nothing else. The empty key gives the pointer `/`. A repeated key shows its last value, as `serde_json` reads it.
- A27. `Shape` for any body `serde_json::from_slice` refuses: not UTF-8, empty, trailing text.
- A28. New requirement row, proven by S26, one case per rule of A20 to A27: `5`; `[]`; `[1,2]`; `{"a":{"b":1}}`; `{"a":{}}`; `{"a":[[1]]}`; `{"a":["x"]}`; `{"b":1,"a":{"d":true,"c":"x"},"B":null}` giving `/B: null`, `/a/c: string`, `/a/d: bool`, `/b: number`; `{"a/b":1,"m~n":2}` giving `/a~1b: number`, `/m~0n: number`; `{"":1}`; the whole text of the R-776 example with `\n` separators and no final line end. The edge row "R-776, R-788" gains the cases.
- A29. Residual, accepted, not pinned: a key is written as parsed, so a key holding a line feed or another control character reaches the output of `probe` unescaped.

S09 (R-778), readings for unbuilt code
- A30. One `RateLimiter` per source name, created at the first `get` for that name with `source.max_requests_per_minute` and kept for the life of the transport.
- A31. The slot is taken after checks (1) to (3) of Arch 6.4 "`HttpTransport`, exact" and before the request is sent. A request refused with `Path` or `Secret` takes no slot; a reply of any status and a transport error have taken one.
- A32. The lock on the limiter map is released before a limiter waits, so a full window of one source delays no other.
- A33. `max_requests_per_minute = 0` in a hand-built `SourceCfg` (which `parse` refuses): `get` returns `SourcesError::Transport(<Display text of the AlpacaError>)` and sends nothing; the inner text is not an interface. R-778 gains the case.
- A34. `HttpTransport` keeps `Debug`, written by hand in `transport.rs`; it prints no secret value and no limiter state.
- A35. `AlpacaTransport` (S10) and `FileTransport` (S11) take no slot of R-778: the Alpaca client carries the limiter of `data.max_requests_per_minute`.
- A36. The landed transport tests pass unedited under S09: each source there has a limit of 60 and sends fewer requests.
- A37. The wait is the landed rule of `RateLimiter::acquire`; the name `with_clock` and the position of `clock` before `sleeper` (the order of `RateLimiter::new`) are the architect's reading.

Documents changed in design mode: `standards.md` section 4 (A25, A29); `architecture.md` 6.4, 6.9, 8.3, new 6.29 "Revision 16", section 7 from D-293, 8.4, section 11; `requirements.md` R-773, R-776, R-750, R-870, R-778 and edge rows, new rows from R-979 (A11, A14, A28); `plan.md` chain `sources-io-pins` (S26, S27), U52 in `agent-bundle-pins`, row S09.

## Revision 17: close the requirement gaps (2026-12-13)

Source: the 10 gap lines of `.devteam/state/gaps/frontier-research.md` from chain sources-io (S10 4eccc44, S11 615e779), the three items of sources-io review round 2, and the Revision 17 questions report. The full assumption list of that report is recorded below, because the report itself is not stored.

### Q-R33: is the refusal of `AlpacaTransport::get` ratified (a request that does not start with `/` returns `SourcesError::Path(<request>)` before `get_data`)?

Answer: **ratify as built.** Arch 6.13 `Path(String)` gains a third use, with the request text as its field: the same rule and field as check (1) of `HttpTransport::get` (D-252). New Arch 6.4 table "`AlpacaTransport`, exact". R-779 gains the clause; R-786 reads "as `HttpTransport` and `AlpacaTransport` do". Pinned by the new test-only step S28. The refusal sends nothing and takes no slot of the client's limiter; `tick` counts it as `fetched` plus 1 and `errors` plus 1, with a `fetches` row of status 0 and `error` `invalid path: <text>` (D-253). No source file changes. No new `SourcesError` variant (GR-52 unchanged).

### Q-R34: may a `for_each = "record"` source use `transport = "file"`?

Answer: **no; `parse` refuses it.** `ConfigError::Invalid` naming `sources[<name>].transport`. No request text of a `file` source then comes from a fetched body. One new step in a new one-step chain on `pt-config` (step C40), one requirement row sourced D-n for the changed behaviour of the landed `parse`; Arch 6.2 row `sources[].transport` gains the rule. The landed tests `validate_sources.rs` and `validate_sources_keys.rs` parse a `record` source over `http` only and stay unedited. Accepted loss: local documents listed by a local index file.

### Assumptions (ratified)

Revision frame
- A1. No row of a committed step changes. The committed tests `alpaca_transport.rs` (S10) and `file_transport.rs` (S11) stay unedited. R-779 and R-780 are amended to state the behaviour as built by S10 (4eccc44) and S11 (615e779). One committed test is edited by a review fix-up outside this design: `rate_limit.rs` of S09 (A38).
- A2. Two new test-only steps join the unstarted chain `sources-io-pins` after S27: S28 (`crates/sources/tests/alpaca_transport_pins.rs`, new R-982) and S29 (`crates/sources/tests/file_transport_pins.rs`, new R-983). No red phase. No manifest edit (`pt-mock-alpaca`, `tiny_http`, `tempfile` are dev-dependencies since S10 and S11). The Scope of `sources-io-pins` gains the replies of the Alpaca transport and the paths of the file transport.
- A3. New IDs start at R-982, D-300, S28; the questions are Q-R33 and Q-R34; Q-R34 takes C40.
- A4. No `conflicts.md` entry affects this revision; no digest item newly used; no new ST rule and no new guardrail row (`SourcesError` gains no variant, GR-52). `standards.md` section 4 gains rows for A9, A12, A28 and A29.
- A5. Arch 6.4 gains the tables "`AlpacaTransport`, exact" and "`FileTransport`, exact"; Arch 6.13 row `Path` is restated (A16, A24); Arch 6.2 row `sources[].request` gains A25; Arch 6.10 gains A35. The edge-case row "R-779, R-780" is split per requirement.

S10, `AlpacaTransport` (R-779), as built at 4eccc44
- A6. Key headers: the clause "the mock records one request carrying both key headers" is replaced. Against `MockAlpaca`: one recorded `GET` with the path and query of the request text. Against a `tiny_http` server of the test's own: `APCA-API-KEY-ID` equal to `loopback-key` and `APCA-API-SECRET-KEY` equal to `loopback-secret`. `pt_mock_alpaca::server::Recorded` gains no field.
- A7. `MockAlpaca` answers a `reply_next` reply before its auth check, and the check tests only that both key headers are present and not empty. Unchanged; a test that must prove the header values uses its own server (A6). Residual, accepted.
- A8. Reply mapping as built: `Ok(body)` (any 2xx) gives `Fetched { status: 200, body }`; `Rejected { status, message }` (every status that is not 2xx, 429 or 5xx: 3xx by D-195, 401, 403, 404, 422) gives `Fetched { status, body: message bytes }`, one request, not retried; `Server { status }` (a 5xx left after the retries of R-086) gives `Fetched { status, empty }`, five requests; `RateLimited` (a 429 left after the retries of R-085) gives `Fetched { 429, empty }`, five requests; every other `AlpacaError` gives `SourcesError::Transport(<Display text>)`.
- A9. Any 2xx is reported as status 200 (`get_data` returns the body alone); a 201 or 204 is a status-200 fetch for `tick`. Residual, accepted.
- A10. The body of a `Server` and of a `RateLimited` reply is empty in `Fetched`; `tick` stores no body of a non-200 reply (D-250); `probe` returns `SourcesError::Status(n)` (R-788).
- A11. Retries and waits are those of the landed `HttpClient` (Arch 6.11): a 429 again after 15, 30, 45, 60 s; a 5xx after 1, 2, 4, 8 s; each attempt takes one slot of the client's limiter. Tests use `loopback_client`, whose sleeper returns at once and whose limiter never waits (ST-26).
- A12. Not read by `AlpacaTransport`: `ingest.user_agent`, `ingest.timeout_secs`, `ingest.max_body_bytes`. The timeout is the client's 30 s `REQUEST_TIMEOUT` per attempt; the body bound is ureq's 10 MiB default; a larger body is `Transport`, not `TooLarge`. Arch 6.2 states that `ingest.max_body_bytes` bounds an `http` body only.
- A13. The `source` argument is not read: `auth_header`, `secret`, `max_requests_per_minute` and `name` have no effect; no `Secret` error; no slot of R-778 (D-294).
- A14. The URL sent is the data base URL followed by the request text, unchanged.
- A15. Body bytes: the text `get_data` returns, as bytes; a reply that is not UTF-8 is lossy for `text/*` and `Transport` otherwise; not an interface.
- A16. The leading-`/` refusal per Q-R33; the empty request is refused too; field: the request text as given.
- A17. Inner text of `Transport`: the Display text of the `AlpacaError`; not an interface; holds no header value.
- A18. `AlpacaTransport<'a>` holds `&'a HttpClient` and derives `Debug`; the mock import path is `pt_mock_alpaca::server::MockAlpaca`.
- A19. `tick` over an Alpaca source, by D-250 and D-253, unchanged: a status other than 200 gives `errors` plus 1 and a `fetches` row with that status and `error` `unexpected HTTP status <n>`; `Err` gives a row of status 0 with the Display text.
- A20. R-875 (step R86, unbuilt) is amended like A6: the mock records one `GET` of the path; the two key headers are asserted in a second case against a loopback `TcpListener` of the test's own named by `PT_ALPACA_DATA_URL`. R86 keeps its Files.
- A21. R-786 (step S17, unbuilt): a `document_url` that its transport refuses with `Path`, as `HttpTransport`, `AlpacaTransport` and `FileTransport` do, is a `document_url` that fails.
- A22. New R-982, test-only, step S28, every case passes on the code of S10: (1) `reply_next` 422 with `{"message":"bad"}` gives `Fetched { 422, those bytes }`, one request; (2) 401, 404 and 302 with body `moved` give `Fetched` with that status and body, one request each; (3) 201 gives status 200 with the body; (4) `fail_next(5, 500)` gives `Fetched { 500, empty }` after five requests, `fail_next(5, 429)` gives `Fetched { 429, empty }` after five; (5) `fail_next(2, 500)` then a 200 reply gives status 200 after three requests; (6) `v1beta1/x`, `""` and `@127.0.0.1:<port of a second listener kept bound>/x` each give `Path(<request>)`, the mock records nothing and the listener accepts nothing; (7) a client whose base URL is a kept-bound listener that closes each connection without a byte gives `Transport(_)`, holding neither fake key; (8) a `SourceCfg` with `auth_header`, `secret` and `max_requests_per_minute = 1`: three calls give three 200 replies.

S11, `FileTransport` (R-780), as built at 615e779
- A23. Request text: a path relative to the root, read by `std::path::Path`; no decoding and no query part (`?`, `%`, `#` are file-name characters); `.` components and repeated `/` are ignored.
- A24. `Path(<request as given>)` before any file is touched: the empty request; a request of `.` components only; a leading `/`; any `..` component, also one that stays inside the root. After resolution: a path that resolves outside the canonical root through a symlink, to a file or through a linked directory.
- A25. `parse` gains no rule on `request` (C22 and C32 landed; R-891 accepts a `file` source with `request = "/tmp/x.csv"`): such a source parses and fails at each fetch with `Path`.
- A26. Other results as built: a file below the root, an empty one included, gives status 200 with its bytes unchanged; a symlink resolving inside the root is followed; a missing file, a missing directory on the way, a symlink whose target does not exist, and a root that does not exist give `Fetched { 404, empty }`; a directory, a file used as a directory, a NUL byte, and any other read error give `Transport(<io error text>)`.
- A27. Correction of a gap line: a root that does not exist gives 404 for every request; `Transport` from the root is reached only by the empty root path. Step R86 passes `.` when the config path has no directory part (A35).
- A28. A dangling symlink is a missing file (404), also when its link text points outside the root; no byte outside the root is read. Pinned as built, not changed; R-780 is the rule, not the doc comment. A comment-only correction fits a review fix-up of S11.
- A29. No body size limit and no timeout: `FileTransport::new(root: PathBuf)` keeps its signature and reads the whole file. Residuals, accepted: a file larger than the SQLite value limit makes `put_payload` fail each tick (D-251); a FIFO below the root blocks the read.
- A30. The `source` argument is not read; no slot of R-778 (D-294). `FileTransport` derives `Debug, Clone`; nothing is cached.
- A31. Residual, accepted: a symlink swapped between resolution and read by a process that can write below the root is not caught.
- A32. Symlink cases are `#[cfg(unix)]` tests using `std::os::unix::fs::symlink`; a read error other than not-found is pinned by the directory and file-as-directory cases, not by permissions.
- A33. New R-983, test-only, step S29, every case passes on the code of S11: (1) `./events.csv` and `sub/x.csv` give 200 with the bytes; an empty file gives 200, empty; bytes `0xFF 0x00` come back unchanged; (2) `""`, `.`, `./`, `..` give `Path`; (3) `sub/../events.csv` gives `Path`; (4) `sub` and `events.csv/x` give `Transport(_)`; (5) Unix: a link to a file outside gives `Path(<link name>)`, a link to a directory outside requested as `<link>/outside.csv` gives `Path`, a link to `events.csv` gives 200, a link to a missing path outside gives 404; (6) a missing root gives 404, `absent/x.csv` gives 404; (7) a file named `a?b=1` is read by `a?b=1`, and `events.csv?x=1` and `events%2Ecsv` give 404; (8) two calls return equal values, and after the file is rewritten the next call returns the new bytes.
- A34. R-780 keeps its three committed cases and gains A23 to A28 as text; the further cases are R-983.
- A35. R-875 and Arch 6.10 (step R86, unbuilt): the root is the directory part of the config path, or `.` when it has none; a `file` request is relative to it.
- A36. Under Q-R34 a `record` source never reaches `FileTransport`.

Review round 2 items
- A37. No test of the leading-`/` refusal: closed by R-982 case (6) in S28.
- A38. R-778 (6): the clause "a base URL whose port no listener holds (a `TcpListener` bound to port 0 whose port is read before it is dropped)" is replaced by: a base URL of a `TcpListener` bound to `127.0.0.1:0` that the test keeps bound until its last assertion, a thread of which accepts every connection and closes it without writing a byte. Two `get` calls at 0 s return `Transport(_)` twice, and the waits are `[60 s]`. No test frees a port for a later connection. Built by the S09 review fix-up (fixup 5652237, `rate_limit.rs` only).
- A39. Recorded, outside this revision: the landed test `closed_port_is_transport_error` of `crates/model/tests/client.rs` (R-838) frees a port the same way; R-838 and R-763 say "a closed port". Not changed here.
- A40. Symlink outside the root untested, and the dangling link: closed by A28 and R-983 case (5).

Documents changed in design mode: `standards.md` section 4 (A9, A12, A28, A29); `architecture.md` 6.2, 6.4 (two new tables), 6.10, 6.13, new 6.30 "Revision 17", section 7 from D-300, section 11; `requirements.md` R-778 (6), R-779, R-780, R-786, R-875, the split edge row, new R-982, R-983 and the C40 row; `plan.md` chain `sources-io-pins` (S28, S29), a new one-step chain for C40; `guardrails.md` a revision note only.

## Revision 18: close the requirement gaps (2026-12-13)

Source: the 29 gap lines of `.devteam/state/gaps/frontier-research.md` from chains sources-tick (S12 to S19) and data-derive (G44 to G48), the sources-tick review round 1, and the Revision 18 questions report with its addendum. The full assumption list is recorded below, because the report is not stored. Code read: sources-tick at 3cb501f (S12 1b3fe11, S13 e2914dc, S14 b23f3b6, S15 1d164d6, S16 fad51d0, S17 6abbc0d, S18 d9bf5e4, S19 3cb501f; rebased onto main 75b0abf with the review fixups squashed); data-derive at 8773ad0 (G44 to G47), G48 e7685c2 built after the report.

### Q-R35: is the record read of `tick_documents` (S17) ratified as built?

As built: `Store::records_before` with cut = clock reading + 1 ns, the whole kind, `limit = u32::MAX`, filtered by source in Rust.

Answer: **ratify as built, with a T3 measure.** No source file changes. standards.md section 4 gains a precedence row: the read is an ingestion worklist, not a decision read; the store compares strictly and the caller passes reading + 1 ns; ST-36 applies to decision reads. One new non-functional requirement and one new guardrail row (GR-59, precedent Q-R24 and GR-58), built by a test-only `#[ignore]` step in `sources-tick-pins`: a tick of one record source over 20,000 records of `of`, each with a stored document, nothing due, under 1 s in release. Cost stays linear in the stored records of the kind, per tick, per record source.

### Q-R36: how does a `fundamental` record get its `concept`?

Answer: **ratify `concept` and `value` as the field names, and add a literal mapping inside `sources[].fields`.** A mapping value that starts with `=` stores the text after it for every record of the source (`fields = { concept = "=revenue" }`); not allowed for `external_id` or `published_at`. One source per concept; several tags may map to one concept. `SourceCfg` keeps its fields, so no committed test with a `SourceCfg` literal changes and the config hash format is unchanged. One red-phase step on the landed `crates/sources/src/extract.rs` in a new chain, one new requirement, Arch 6.2 and 6.4 rows. Accepted loss: a CSV column whose name starts with `=` can no longer be mapped.

### Q-R37: what `stale` does a headline get when its counting session cannot be found?

Answer: **`stale = None` (NULL), "not judged".** The case: no stored calendar, or `available_at` at or after the cut of the last stored session. The bundle prints `null` (Arch 6.9). The duplicate mark is unchanged. One red-phase step on `crates/data/src/derive.rs` at the end of chain `data-derive` (after G50), one new requirement. The committed tests of G44 and G46 stay unedited.

### Assumptions (ratified)

Revision frame
- A1. Revision 18. New IDs start at R-985, D-306, Q-R35, S30, G56; standards.md section 4 rows from 68; guardrail row GR-59 (Q-R35).
- A2. No row of a committed step changes and no committed test is edited (S12 to S19, G44 to G48). R-770, R-783, R-784, R-785, R-786, R-788, R-726, R-727, R-728, R-729 and R-735 are amended to state behaviour as built; the edge rows "R-770", "R-783", "R-785, R-786", "R-776, R-788" and "R-726 to R-730, R-733, R-734, R-735" are amended.
- A3. Two new test-only chains, no red phase (a failing case is a defect of built code to report): `sources-tick-pins`, After `sources-tick` (template, fan-out, documents and probe pins, each in a new test file, plus the T3 step of Q-R35); `data-derive-pins`, After `data-derive` (headline, duplicate/stale, gpa and sim_cosine pins, each in a new test file).
- A4. A pin of `derive` asserts no `features` count in a case that stores headlines, so it holds before and after G51 (`sestm_score`); a gpa pin stores no headline.
- A5. A red-phase step from Q-R36 or Q-R37 gets its own requirement row sourced D-n. The Q-R37 step joins `data-derive` after G50, because `data-sestm` also edits derive.rs and parallel chains share no file.
- A6. No conflicts.md entry is newly affected. K1761 (novelty prior) stays resolved as Arch 2.2 states (prior = the five sessions before the headline's, its own session excluded); K1686 and K1687 stay resolved by D-149. No digest item is newly used. No new ST rule.
- A7. S14 and S15 were committed test-only with no red phase: R-783 and R-784 were already met by the landed tick. Recorded; their plan rows keep tick.rs in Files.

S12, `expand` (R-770), as built
- A8. The inner text of `SourcesError::Template` is not an interface; tests pin the variant only. As built: `a { is not closed in <template>` and `unknown placeholder {<name>} in <template>`. From `tick` the template is `sources[].request`, config text that holds no secret.
- A9. Encoding: the unreserved characters of RFC 3986 (`A-Z a-z 0-9 - . _ ~`) are kept; every other byte of the UTF-8 value is `%XX` with upper-case hex. Pinned: `a-b.c_d~e` unchanged; `é` gives `%C3%A9`.
- A10. `{}` is an unknown placeholder (`Template`), as `parse` refuses it. An empty value removes the placeholder. A `{` inside an open placeholder (`{a{b}`) is `Template`. Pinned.

S14, S15 (R-783, R-784), as built
- A11. R-783: the second version of `a1` carries the `received_at` of the second tick's reading; its `available_at` is the later of `published_at` and that reading; the first version is unchanged.
- A12. R-784: "the Display text of the error" is the full Display of the `SourcesError` (for example `transport error: <inner>`), as Arch 6.4 "`tick`, exact" states.

S16, fan-out (R-785), as built
- A13. The `once` rule is applied by `tick` after `extract` (Arch 6.4 "Reserved names"): for a `once` source whose `fields` maps `entity`, each record takes the text of its own field `entity`, and the field stays in `fields`. The S16 review fixup (folded into fad51d0) adds the committed test `a_once_source_that_maps_entity_gives_its_records_the_mapped_entity`. Pinned in `sources-tick-pins`: a row without a value for `entity` keeps the source name; an empty text is stored as the empty entity; a fan-out source that maps `entity` keeps its fan-out value; the field stays in `fields`.
- A14. The R-785 edge cell "encoding and escaping" (edge row "R-785, R-786") is replaced by: "Not reachable for `{symbol}` and `{cik}`: `parse` limits a symbol to `A-Z`, `0-9`, `.` (`Symbol::new`, crates/core/src/types.rs:23-26, applied at crates/config/src/config.rs:474; a `[[stocks]]` symbol must be a `[[universe]]` symbol, crates/config/src/sources.rs:263-264) and a CIK to 1 to 10 ASCII digits (crates/config/src/sources.rs:269-272), all unreserved characters that `expand` keeps, so both are written as given in the request and in the key. The encoding of a fan-out value is proven by `{series}`: `series = ["A B"]` gives `A%20B` in the request sent and in the key (R-785; test `a_series_value_is_percent_encoded_in_the_request_and_in_the_key`). The encoder itself is R-770 and its pins." No acceptance text of R-785 changes; no step or test is added for this cell. This closes the sources-tick review round 1 finding on cell C.
- A15. A request that cannot be built counts `errors` plus 1 per request and per tick, with `fetched` unchanged, no `fetches` row and nothing sent: a placeholder its `for_each` does not fill (`parse` accepts `{symbol}` in a `once` source, D-182), or a `lookback_days` that leaves the date range of `chrono`. `probe` of such a source returns `Template` with the reason. `parse` gains no rule. Pinned.
- A16. One clock reading per request, taken before the due check; it is `started_at`, the `received_at` of the records, and the instant of `{from}`/`{to}`.

S17, documents (R-786), as built; the read itself is Q-R35
- A17. "No stored body" means: no `document` record of this source with that `external_id`. One request per `external_id`: the latest version of the `of` record (greatest `available_at`, then `id`). Requests go in byte order of `external_id`.
- A18. The document record: `source` this source, kind `document`, the `external_id`, `entity` and `published_at` of that latest version, `received_at` the reading taken before its request, `payload_sha256` the lower-case hex SHA-256 of the body, `fields` empty (`document_url` is not copied; D-237 reads `form` and `period_end` from the filing record). `available_at` and `backfilled` are what `put_records` derives.
- A19. Further rules as built, pinned unless marked:
  - The request and the request key are the `document_url` text as stored: no placeholder is expanded and nothing is percent-encoded; the text comes from a fetched body, not from config.
  - A record without `document_url` counts in `rejected` of the record source at every tick; `fetched` unchanged. An empty `document_url` is a request the transport refuses with `Path` (a failed fetch, each tick).
  - The due check is per `document_url`: a failed document is due at once; `not_due` plus 1 arises when a second record shares a `document_url` fetched inside `min_interval_minutes`, or after a failed `put_records` (D-251).
  - A new version of the `of` record after its document is stored causes no request, also when its `document_url` differs.
  - An `of` source listed after the record source: its records of a tick are read at the next tick.
  - Of a record source `tick` reads `transport`, `host`, `of`, `min_interval_minutes`, the auth keys and the limiter; not `request`, `rows`, `fields`, `series`, `lookback_days`.
  - Not pinned (not reachable from a parsed config or through `put_records`): an `of` that names no source, and stored fields that are not a JSON object of strings, each count `errors` plus 1 per tick.
- A20. `store_kind` exists as a private function in both extract.rs and tick.rs: kept as two private copies (precedent standards.md section 4 row 27, the `close_on` copies); no shared helper. Closes the review nit.

S18, `probe` (R-788), as built
- A21. No new `SourcesError` variant (GR-52 and Arch 6.13 unchanged, precedent Q-R33). A source with no first request (a `record` source; a `stock` source without `[[stocks]]`; an empty fan-out) returns `SourcesError::Template("source <name> has no first request")`; a window that cannot be computed returns `Template("source <name> has no request window")`. Arch 6.13 row `Template` gains these uses; the inner text is not an interface.
- A22. A source whose transport is `None` returns `SourcesError::Transport(<text naming the kind>)`, inner text not an interface. A transport `Err` is returned unchanged. A status other than 200 is `Status(n)`.
- A23. `probe` takes no store: `min_interval_minutes` does not apply and the request is sent whether or not it is due; the limiter of the transport applies. The first request is the first fan-out value in config order, with `{from}` and `{to}` filled as `tick` fills them.
- A24. A body that is not JSON (a `csv` or a `document` source) returns `Shape`: `shape` reads JSON only (R-981). Residual, accepted.

G44, G45, documents (R-726, R-727), as built
- A25. Details:
  - R-727 "the report is `documents 1, duplicates 0, features 0, skipped 0`" names the four fields of `DeriveReport`; the type has no `Display`; the line of Arch 6.10 is written by pt-cli. `DeriveReport` derives `Debug, Clone, PartialEq, Eq`.
  - `text_sha256` is the lower-case hex SHA-256 of the UTF-8 bytes of the stored text (after `clean` and the cut), the form of `payloads.sha256`. Arch 6.3 and 6.8 gain it.
  - A headline whose cleaned text is empty gets a document with the empty text (`documents` plus 1, `truncated` 0); a later empty headline of the same entity is its duplicate. Pinned.
  - A headline record without a field `text`, or whose stored fields are not a JSON object of strings (not reachable through `put_records`), counts in `skipped` at every run.
  - A `document` record whose payload hash is not stored counts in `skipped` (R-733; pinned by G50, no new step).

G46, duplicate and stale (R-735), as built except Q-R37
- A26. Stale of a duplicate: the stale rule of Arch 6.8 is applied to every headline document, duplicates included. A duplicate has `stale` 1 when its original lies in its five-session prior (novelty 0), else 0. No reader uses the `stale` of a duplicate (the bundle and `sestm_score` drop duplicates). Pinned.
- A27. Order: `derive` processes records in `id` order (`records_without_document`), and derives a headline whether or not its `available_at` is before `now`. A headline with a greater `id` and an earlier `available_at` is not seen as "earlier" by the lower `id` when both are derived in one run, so that duplicate or stale mark is missed. No look-ahead: each headline reads only documents available strictly before its own `available_at`. Residual, accepted and pinned.
- A28. Further rules as built, pinned:
  - A duplicate counts in `documents` and in `duplicates`; `duplicates` is a part of `documents`.
  - `duplicate_of` is the id of the first earlier document (order `available_at`, `id`) of the same entity and `text_sha256`, with no window; two headlines of one `available_at` are not duplicates of each other (D-237).
  - A headline with a counting session and no prior has `stale` 0 (R-735 states it for h1).
  - With fewer than five stored sessions before the counting session, the prior uses those there are.
  - A prior document with no counting session is not in the prior.
  - A `document`-kind document keeps `duplicate_of` NULL and `stale` NULL.
  - Under Q-R37, a headline with no counting session gets `stale` NULL (new step).

G47, `gpa` (R-728), as built at 8773ad0; the source of `concept` is Q-R36
- A29. Record fields read: `fiscal_period`, `concept`, `value`, `period_end`. `value` is decimal text read by `Decimal::from_str`: exponent form and more digits than `Decimal` holds are "not a number". `period_end` is a text key, not parsed as a date.
- A30. Read: per `[[stocks]]` symbol, in config order, `records_before` with kind `fundamental`, that symbol as entity, `cut = now` (strict, ST-36), `limit = u32::MAX`. "Per stock" is per `[[stocks]]` symbol with the entity equal to the symbol; the CIK mapping is G49 (R-734).
- A31. Only a record with `fiscal_period = "FY"` and one of the three concepts is an input. Such a record without a decimal `value` or without `period_end` counts in `skipped`; every other fundamental record is not counted. A source mapped without `concept` gives no feature and no count.
- A32. Per period and concept the value is that of the valid record with the greatest `available_at`, then `id`. A later record whose value is not a number does not replace an earlier valid one and does not block the row of its period.
- A33. One row per stock and period per run, from the latest values available before `now`; `available_at` is the latest of the three inputs. R-728 "adds a row, the first stays" needs a `derive` run before and after the later record; one run over all records stores only the latest row.
- A34. `inputs_sha256` is the lower-case hex SHA-256 of `assets=<a>\ncost_of_revenue=<c>\nrevenue=<r>`, each value written by `Decimal::normalize`. Residual, accepted: a value restated and later restated back gives the hash of the first row, so no third row is stored.
- A35. The rows of one stock are put in one batch in ascending byte order of `period_end`, so among rows of one `available_at` the later period has the greater `id` (tie rule of D-246 and D-289). Pinned.
- A36. No row, and no count, when a concept is missing, `assets <= 0`, or the subtraction, the division or the conversion to `f64` fails.
- A37. `skipped` is counted again at every run for every record that still cannot be derived (headlines, documents, fundamentals); `skipped=<n>` of `trader ingest derive` is a count per run. `documents` and `features` count rows stored by the run.

G48, `sim_cosine` (R-729), as built at e7685c2 (after the questions report; recorded for design mode)
- A38. `inputs_sha256` is the SHA-256 of `<D_1 text_sha256>\n<D_2 text_sha256>`; the filing-record read uses `cut = now`; the 350 and 380 day bounds are inclusive; a missing `form` or `period_end`, a `period_end` that is not YYYY-MM-DD, no filing record, or a `cosine` of None gives no row and no count; if two filing records share one `external_id`, the later is used; entities are the `[[stocks]]` symbols. Pinned in `data-derive-pins`.

Outside the gap lines, recorded, not closed by this revision
- O1. R-786 takes the request from one record field `document_url`, which must be a path that starts with `/`. A source whose index gives the parts of the path in separate fields cannot be mapped by pointers. Not verified.
- O2. The first tick of a record source requests every stored record of `of` without a document in that one tick; the only bound is the limiter of R-778, which sleeps. `tick` is step (a) of `trader run`. Unmeasured.
- O3. The headline sanitiser reads, per derived headline, every earlier headline document of the entity. The cost grows with the square of an entity's headline count on a first derive. Unmeasured.
- O4. A `fundamental` record carries no period start, so an annual and a quarterly amount with one `period_end` and `fiscal_period = "FY"` cannot be told apart by `derive_gpa`. Not verified.

Documents changed in design mode: standards.md section 4 (rows for A20, A27, and ST-36 under Q-R35); architecture.md 6.2 and 6.4 (Q-R36; new tables "`tick` documents, exact" and "`probe`, exact"; `expand`), 6.3 and 6.8 (`text_sha256`; rows Headline sanitiser, Feature `gpa`, Feature `sim_cosine`; new table "`derive`, exact"), 6.13 (row `Template`), 8.3 (Q-R35), new 6.31 "Revision 18", section 7 from D-306, section 11; requirements.md (the amended rows of A2, new rows from R-985, edge rows including A14); guardrails.md (GR-59); plan.md (the two pin chains, the Q-R36 chain, the Q-R37 step).

## Revision 19: close the requirement gaps (2026-12-14)

Source: the 23 lines of `.devteam/state/gaps/frontier-research.md` at main `e52e241`, the lines appended after it (data-sestm G52, agent-blend U20 nit), and the too-big report of step G52.

### Questions

Q-R38: Where is the stored calendar read for the running strategy, and what is `start` of `StoredAgent::new`?
Answer: Ratify U20 as built; `running_strategy` reads the calendar per call. R88 builds one wrapper in `crates/cli/src/strategies.rs` that, on each `signals` call, reads the stored calendar and builds `registry::build(id, &tool_context(..))` or `StoredAgent::new(..)`, as `StoredTsmom` does. `start` is not read; R88 passes `cfg.data.start`. No built code changes. R-756 states `new` as built; R-765 and the R88 row (uncommitted) gain two cases: a store without a calendar, and a session synced after the strategy was built. One pin of `new` on a store without a calendar.

Q-R39: Does `StoredAgent` build and run a tool whose stored weight is 0?
Answer: Drop the parts of weight 0 before `registry::build`. An allocation of 1 to one tool gives exactly that tool's `SignalSet`; a tool without weight cannot stop or slow a decision; no part of positive weight gives every universe symbol signal 0 without building an ID. One red-phase step on `crates/agent/src/stored.rs` in a new chain After `agent-blend`, one new test file, one new requirement; `cli-strategy` After it; `crates/agent/tests/stored_agent.rs` passes unedited.

### Assumptions (ratified by the owner with the answers above)

- A1. New IDs start at R-1000, D-316, Q-R38, G64, U53; standards.md section 4 rows from 72; next guardrail GR-60.
- A2. No row of a committed step changes and no committed test is edited. Requirements of committed steps are amended to state behaviour as built; a choice no built test asserts gets a test-only step with no red phase.
- A3. New test-only chains with new test files only: `data-entity-pins` After `data-derive`; `data-snapshot-pins` After `data-snapshot`; `agent-blend-pins` After `agent-blend`. `data-derive-pins` (G56 to G59) stays as planned. A data pin that stores a headline asserts no `features` count.
- A4. Gap lines 1 and 10 (body) to 15 are closed by Revision 18 and replan 9 (R-729, R-995, R-730 rules (a) to (k), R-731, R-997 to R-999). Lines appended after the questions report are read again in design mode. `requirements.md` gains a `## Defaults` table for steps committed after it (error inner text is not an interface; order `available_at` then `id`; a repeated run stores nothing; `skipped` counts per run; `f64` text by `{}`; instants in UTC; refuse and propagate, no retry). A requirement row overrides it.
- A5. R-734 is ratified as built by G49: `fundamental`, `filing` and `document` records map by `stock_symbol` (the symbol byte for byte; else an entity of ASCII digits equals a `cik` with leading zeros removed on both sides); a symbol match beats a CIK match; among stocks of one CIK the first `[[stocks]]` entry wins; an empty entity and a symbol-style entity of no stock map to nothing; headline documents keep the stored entity. `skipped` counts every unmapped `fundamental` record once per record per run; an unmapped `filing` or `document` record is not counted. `D_2` of `sim_cosine` is a document of the same mapped stock.
- A6. Q-R29 stands (bundle rows use the stored entity). Residual: a filing whose record entity is a CIK gets its `sim_cosine` row under the stock symbol, and its bundle row shows the CIK with `sim_cosine` null.
- A7. The three missed mutants of data-derive get one test-only case each: a ten-character `period_end` that `%Y-%m-%d` reads and that is not `YYYY-MM-DD` gives no `sim_cosine` row; with a stock of `cik = "0"`, a `fundamental` record of the empty entity gives no feature and counts in `skipped`, and entity `0` maps to that stock; a headline whose novelty is exactly 0.75 has `stale` 0 (S167-C033).
- A8. R-732 is ratified as built by G53: `tradable` is that of the latest stored asset snapshot when the row is written, whatever its `fetched_at`. Residual: a call for an earlier date reads later snapshots. One pin. The G53 Refs defect is recorded in plan.md Conventions; the pin step names `cards/research-llm-agents-eval.md`.
- A9. R-826 is ratified as built by U18: `tool_context` returns `AgentError::Invalid(_)` for a symbol `Symbol::new` refuses, a count that does not fit `usize`, a decimal without an `f64`; none is reachable from a parsed config. `etfs` is the universe symbols `[[stocks]]` does not name; the risk-free symbol is in neither set. One pin of the refused-symbol path.
- A10. `params_json` of a `sestm` model is ratified as G52 commits it and stated in Arch 6.4, with one pin; `derive` reads no key of it.
- A11. R-749 is ratified as built by U19: stable sort by `id()`; `params_canonical` is `<id>=<weight>` joined by `;`, weight by `{}` of `f64`; two parts of one id are both kept, listed and summed; ineligible reasons joined by `;` in part order; the first failing part's error in id order. Pinned except the non-finite clause.
- A12. R-756, apart from Q-R38 and Q-R39, is ratified as built by U20: primary seed `model.seeds[0]`; `new` returns `AgentError::Invalid(_)` for an empty `model.seeds` or a seed that does not fit `i64`; `params_canonical` is `seed=<primary seed>`; no stored allocation, a NULL `allocation_json`, and `cash = 1` give every universe symbol signal 0; a refused stored text and a store failure give `StrategyError::Invalid("stored allocation: ...")`; weights by `Decimal::to_f64`. Pinned, including the all-cash branch.
- A13. No `conflicts.md` entry is newly affected; no new digest item; no new ST rule.

### Step G52 too big

The G52 implementer reported `too-big`: the locked `fit_sestm.rs` is 276 lines and the smallest correct `sestm_fit.rs` is 192 lines, about 468 changed lines against STEP_MAX 400. About 45 code lines copy private helpers of `derive.rs` (`tagged_stock`, `stock_symbol`, `latest_versions`). G52 is not committed; the revision re-cuts it. The work is saved at `/tmp/claude-1000/s/495562026936/scratchpad/g52_sestm_fit.rs` and `g52_fit_sestm.rs`. The G52 implementer also reported as built: the training set includes duplicate headlines (the locked test needs it); label closes from `bars_asof(.., Adjustment::All, cfg.data.feed, ..)` with `known_by` None; the latest model is the one with `fitted_through <= session`; `params_json` "{}"; version 1; `Singular` and `NonFinite` give `DataError::Invalid`, only `TooFewArticles` gives false; an article without a close on `t-2` or `t+1` is left out.

### Outside the gap lines (recorded, owner may overturn)

- O1. Two `[[stocks]]` entries of one CIK: CIK-entity records reach only the first entry.
- O2. `inputs_sha256` of `sestm_score` does not hold `tools.sestm_lambda`: a changed lambda stores no new row for an already scored session.
- O3. A `once` source keyed by CIK for all filers makes `derive` count every unmapped `fundamental` record in `skipped` at every run. Unmeasured.

## Revision 20: close the requirement gaps (2026-12-14)

Source: the 14 lines of `.devteam/state/gaps/frontier-research.md` at main `ebe9b49` (cli-ingest R83 to R85; validate-registry V28, V29).

### Questions

Q-R40: Does `trial_hash` cover `[[stocks]]`?
Answer: Hash `[[stocks]]` when it is non-empty. `trial_hash` gains `stocks.len` and per-entry `symbol` and `sic` lines only when `[[stocks]]` holds an entry. Every landed hash and the R-367 literal are unchanged, and no committed test is edited. One red-phase step on `crates/validate/src/runner.rs` with a new test file, one new requirement, one new chain After `validate-registry`; the pins of gap lines 11, 13 and 14 go After it. Digest items S1-R32 and S1-R28 are cited.

Q-R41: Is a bad `PT_SECRETS_FILE` an error for `trader ingest tick` and `trader ingest probe` when no configured source names a `secret`?
Answer: Ratify as built. Both commands call `load_source_secrets` before the store is opened and before any request; a file with group or other access, a missing file, invalid TOML and an unknown top-level key each exit 1 with empty stdout and stderr `source keys could not be loaded from PT_SECRETS_FILE: <error>`. An unset or empty variable gives an empty map. `ingest status` and `ingest derive` do not read the file. R-874 and R-856 state it; one test-only pin; no code change.

### Assumptions (ratified by the owner with the answers above)

- A1. New IDs start at R-1012, D-329, Q-R40, R110, V38; `standards.md` section 4 rows from 78; next guardrail GR-60.
- A2. No row of a committed step changes and no committed test is edited; requirements of committed steps are amended to state behaviour as built; a choice no built test asserts gets a test-only step with no red phase.
- A3. New test-only chain `cli-ingest-pins`, After `cli-ingest`, new files under `crates/cli/tests/` only: a missing `--source` is refused by clap with a usage error and no request; the stderr `message` texts `unknown source: <name>` and `unexpected HTTP status <n>`; a body of `{}` gives empty stdout and exit 0. R-856 is amended to the form `trader ingest probe --source <name>` with `--source` required, and to these texts.
- A4. The same chain pins the two untested clauses of R-855 (b): two stored versions of one `external_id` print `records=2`; a record whose `available_at` is after the command's clock reading is not counted. It also holds the pin of Q-R41.
- A5. The three private `store_kind` copies stay (`extract.rs`, `tick.rs`, `cmd_ingest.rs`); `standards.md` section 4 gains row 78. Each copy is an exhaustive `match`.
- A6. New test-only chain `validate-registry-pins`, After the Q-R40 chain: the literal 64-hex `trial_hash` and literal metrics of `tsmom` and `benchmark` on the common fixture with no `[[stocks]]`, equal at `bb699fa` and at the chain tip.
- A7. One pin runs each of the sixteen registry IDs once through `run_and_record` on the stock fixture and asserts the family: plain for the eight `Etf` IDs, `<id>+survivorship-biased` for the eight `Stock` IDs. An ID that fails is a defect, not patched in the pin step.
- A8. R-846 amended: "the same `trial_hash` and metrics as at `bb699fa`" applies to a config with no `[[stocks]]`. With `[[stocks]]`, `tsmom` and `benchmark` are `tsmom-v1` and `bh-volscaled-v1` over the universe symbols `[[stocks]]` does not name (R-822, D-140). One pin of `tsmom` on the stock fixture.
- A9. R-847 amended as built by V29: the label is in the family of the `backtest_runs` row and the trial row only; `trial_hash` holds neither the family nor the label. One pin.
- A10. Gap lines 1, 2, 3 and 5 are closed by replan 10 at `ebe9b49` (R-855 (a), (c), (d); R-1010; R-1011; D-328).
- A11. `requirements.md` `## Defaults` is unchanged; the stderr texts of A3 are quoted in R-856 and compared exactly.
- A12. No `conflicts.md` entry is newly affected; no new ST rule beyond section 4 row 78.
- A13. Recorded, owner may overturn: `req.strategy` is hashed as given, so `--strategy tsmom` and `--strategy tsmom-v1` register two trials in family `tsmom-v1` for one result series. Conservative for the deflated Sharpe ratio.

## Revision 21: close the requirement gaps (2026-12-14)

Source: the 11 lines of `.devteam/state/gaps/frontier-research.md` at main `271ad89` (cli-ingest R106; agent-tools U21, U22, U23), with the built code of `chain/frontier-research/agent-tools` at `ca5b78a` and U24 at `a09bc7d`.

### Questions

- Q-R42. Which URL overrides refuse a set value that is not UTF-8? Today `PT_SOURCE_URL_<NAME>` (`crates/cli/src/cmd_ingest.rs:224`), `PT_ALPACA_TRADING_URL` and `PT_ALPACA_DATA_URL` (`crates/cli/src/wiring.rs`, `endpoints`) read such a value as unset, so the request goes to the configured or production host.
  Answer: all three URL hooks. `PT_SOURCE_URL_<NAME>`, `PT_ALPACA_TRADING_URL` and `PT_ALPACA_DATA_URL` set to a value that is not UTF-8 exit 1 before any request. One new chain After `cli-ingest`, with two red-phase steps (`cmd_ingest.rs`, `wiring.rs`); `cli-strategy` is ordered After it.
- Q-R43. What does a `features` tool result hold when a period has several stored rows, and is it capped?
  Answer: one row per period, the latest 252 rows. Per stored `period`, the row latest by `available_at` then `id`; then the latest 252 rows by the same order (the bound of `bars`), written oldest first. One red-phase step in a new chain After `agent-tools`.

### Assumptions (the architect's, accepted with the answers)

- A1. New IDs start at R-1020, D-335, Q-R42, U58, R113; `standards.md` section 4 rows from 80; the next guardrail ID follows the highest in `guardrails.md`.
- A2. No row of a committed step changes and no committed test is edited. R-737, R-738, R-739 and R-758 are amended to state behaviour as built. Each as-built choice that no committed test asserts gets a test-only step with no red phase in a new chain `agent-tools-pins`, After `agent-tools`, with new files under `crates/agent/tests/` only (precedent Revision 19 A2, Revision 20 A2).
- A3. Number text (gap line 2), ratified as built by U21 and U57: every number of a `bars` or `features` result is an `f64` written by `serde_json` (`3.5`, not `3.50`; `1000.0`, not `1000`; NaN and an infinity as `null`); `volume` is an `f64` written the same way. Same writer as the bundle (`bundle::push_float`). The `## Defaults` row "an `f64` written as text is written by `{}`" is amended to except the JSON of a bundle and of a tool result. One pin.
- A4. `kind` text (gap line 4): `etf` or `stock`, the texts of D-235 and D-269, mapped from `registry::kind`; ratified as built by U22; one pin.
- A5. Strategy error text (gap line 5): the answer is `{"error":"<Display of the AgentError>"}` (D-274, D-275), so the prefix `strategy error: ` appears. A day that is no session gives `strategy error: <date> is not a trading session`; `strategy_signals` of an id outside the registry gives `strategy error: invalid strategy input: unknown strategy "<id>"`. The prefix is the interface; the two texts are quoted in R-739 and pinned.
- A6. `execute` without `parse_call` (gap line 6), ratified as built: `execute` checks no limit of `ToolLimits`; `StrategySignals` with an id in `registry::IDS` and not in `agent.tools` is answered with that strategy's signals. `parse_call` is the only gate and `propose` always calls it first (precedent D-275). One pin.
- A7. `list_strategies` with an unregistered id (gap line 7), ratified as built: the whole answer is `{"error":"strategy error: unknown strategy \"<id>\""}` for the first such id in id order; no partial list. Arch 6.6 "never refused" is restated as "`parse_call` never refuses it". The text differs from A5 (no `invalid strategy input: `); both stay as built. One pin. Recorded outside the gap lines: `parse` accepts an unregistered id (R-705), the bundle `strategies` section lists it, and only `trader agent id` refuses it (R-857).
- A8. `vol_state`, no bars, as built by U23: no close of the symbol in `env.view` on or before the session gives exactly `{"error":"no bars"}`, with no `AgentError` prefix, as R-758 quotes it.
- A9. `vol_state`, the month (gap line 9): the calendar month before the month of the session, also when the session is the last trading day of its month; a return belongs to the month of its own date (the later close), so the first return of the month uses the last close of the month before (S82-F05). J = 2 gives a figure, J < 2 gives `null`. On the last session of a month the figure is one month older than S82-F24 would use for the next month; information only (D-141). One pin for the last-trading-day case.
- A10. `vol_state`, `ewma` (gap line 8): when `estimate_risk` lists the symbol as ineligible though bars exist, `ewma` and `scale_target` are `null`; the answer is no error. As built; pinned.
- A11. `vol_state`, zero month (gap line 10): all returns zero gives `rv_month` `0.0` and `scale_inverse_variance` `null`. As built; pinned.
- A12. `vol_state`, `scale_target` (gap line 11): `null` when `ewma` is `null` or 0. As built; pinned.
- A13. `vol_state`, non-finite: any figure that is not finite is written `null`; the four keys are always present in an answer that is no error. As built.
- A14. `VolParams` mapping: the three copies stay (`crates/agent/src/context.rs` `tool_context`, `crates/engine/src/decision.rs`, the private `vol_params` of `crates/agent/src/tools.rs`); `standards.md` section 4 gains a row under ST-15, as row 78 did for `store_kind`. One pin runs `vol_state` under non-default `[strategy] vol_*` values and compares `ewma` with `estimate_risk` on `tool_context(..).vol`. No refactor step: `tool_context` needs the stored calendar.
- A15. Non-UTF-8 override, the refusal: a set value that is not UTF-8 is refused as a value that is not loopback (D-277 extended): exit 1, empty standard output, no request, the file of `run.db_path` not created, one JSON `error` line on standard error whose `message` names the variable and never the value. Read with `std::env::var_os`; the tests set the variable with `std::os::unix::ffi::OsStringExt` and are `#[cfg(unix)]`. `ingest probe` follows the same rule through the same function.
- A16. Chains: the override fix is a new chain (`cli-url-utf8`), After `cli-ingest`, red phase. `cli-ingest` is not held back: the defect predates it (R79). `agent-tools-pins` and `agent-features-cap` are After `agent-tools`.
- A17. No `conflicts.md` entry is newly affected; K24, K25 and K30 are already answered by Q8 rule 2 and D-141.
- A18. No new digest item is cited beyond those of R-737, R-738, R-739 and R-758; S82-F05 is cited for A9.

### Added by the coordinator (U24, `a09bc7d`, reported after the questions)

- A19. `regime`, a `bocpd` error (for example a non-finite return from a zero close) gives `{"error":"invalid input: <StatsError>"}` through `AgentError::Invalid`. Ratified as built; one pin in `agent-tools-pins`.
- A20. Every tool result object is written with its keys in byte order (the `serde_json` default without `preserve_order`), for all tools. Ratified as built; stated once in architecture 6.6.
- A21. U24 removed the `_ => tool not available` arm of `execute`: every `ToolCall` variant is now answered. Architecture 6.6 "Left to later steps" is restated as closed.

## Revision 22: close the requirement gaps (2026-12-15)

Goal: close the 14 lines of `.devteam/state/gaps/frontier-research.md` from chains `agent-loop` (U25 to U28) and `cli-strategy` (R87 to R89), and the open `agent-loop` review finding on `ModelError::Transport`. Built state read at `chain/frontier-research/agent-loop` `c3b9fa1` and `chain/frontier-research/cli-strategy` `f9ecef8`.

### Questions

- Q-R44. When a model request fails in transport (`ModelError::Transport`: closed port, refused or reset connection, failed body read), what does `propose` do? Built: `propose` returns `Err(AgentError::Model(_))`; the bundle row is stored, no `model_calls` and no proposal row for the seed, later seeds do not run, the next `propose` sends the seed again. The `model_calls.status` CHECK (migration 0008) allows `ok`, `http_error`, `timeout`, `malformed`.
  - Answer: record it, no schema change. A `model_calls` row with status `http_error`, `response_json` NULL, tokens 0, `latency_ms` 0 and the request sent; a proposal `error` with reason `transport`; `propose` returns `Ok`; the next seed runs; the seed is not sent again (R-754). The proposal reason is the only place that tells a transport failure from an HTTP status. A model server that is down at the first run after the cut leaves that session with `error` proposals; the effective allocation stays the earlier one. One red-phase step on `crates/agent/src/run.rs` appended to chain `agent-loop`; it closes the review finding, and R-753 is met as written.
- Q-R45. When some seeds of a session have a stored proposal and others do not, which bundle do the missing seeds get? Built (U26): rebuild from the current store, config and allowlist with the earliest stored `created_at`; different bytes store a second `bundles` row for the session.
  - Answer: send the stored bundle. The missing seeds get the stored body byte for byte and its hash; the allocatable set is read from the `strategies` flags of that body, as `verify_bundles` reads it. `propose` writes at most one bundle row per (agent, session); every seed of a session is judged on one input and one allocatable set (D-129). A changed allowlist or config applies from the next session. With several stored rows of one session (inserted by hand), the row of the earliest `created_at`, then the lowest `sha256`, is used. One red-phase step on `run.rs`; the committed `propose_repeat.rs` passes unedited.

### Assumptions (from the architect, questions mode)

- A1. New IDs start at R-1030, D-340, Q-R44, U64, R115; `standards.md` section 4 rows from 84; the next guardrail ID follows the highest in `guardrails.md`.
- A2. No row of a committed step changes and no committed test is edited. R-753, R-754, R-755, R-757, R-764, R-765 and R-766 are amended to state behaviour as built. Each as-built choice that no committed test asserts gets a test-only step with no red phase: chain `agent-loop-pins` After `agent-loop` (new files under `crates/agent/tests/`), chain `cli-strategy-pins` After `cli-strategy` (new files under `crates/cli/tests/`). Precedent: Revision 19 A2, Revision 20 A2, Revision 21 A2.
- A3. The code changes that Q-R44 and Q-R45 ask for are new red-phase steps appended to chain `agent-loop` (it owns `crates/agent/src/run.rs` and its review is open), each with a new test file and a new requirement row.
- A4. `Timeout` (gap lines 1, 3): ratified as built: `model_calls.status` `timeout`, proposal `error`, reason `timeout`, `propose` returns `Ok`, the next seed runs. One pin with `MockModel::stall_next` and a short client timeout.
- A5. `EndpointNotAllowed` (gap line 3): `chat` cannot return it; the `Err(AgentError::Model(_))` arm stays, stated in Arch 6.9, no test.
- A6. Gap line 2: ratified as built: the `model_calls` row of a call that ends in a `ModelError` has `response_json` NULL, `prompt_tokens` 0, `completion_tokens` 0, `latency_ms` 0 (D-270) and `request_json` of the request sent. `turn` is the turn of the failed request: 0 for the first request of the seed, `n` after `n` answered tool replies; the rows of the earlier turns stay `ok`. One pin: a tool reply, then a 500, gives turns 0 `ok` and 1 `http_error`.
- A7. Gap line 5: ratified as built: the `strategies` array of the stored bundle carries `allocatable` true only for `agent.tools` that the allowlist holds. R-755 names it. Pin: allowlist `["tsmom-v1"]` stores a body with `bh-volscaled-v1` false and `tsmom-v1` true, and `verify_bundles` on that store returns an empty list.
- A8. Gap line 8: ratified as built: `verify_bundles` returns the hashes in the order of `Store::bundles` (`session`, then `sha256`), and reads only rows of the current agent ID; R-757 states both. One pin of the order with two differing rows.
- A9. Gap line 10: ratified as built: a stored body that is not JSON, is no object, or has no `strategies` array of objects with a string `id` and a boolean `allocatable` is listed as differing; no error is returned and the other rows are still checked. One pin.
- A10. Gap line 6: one builder. `pt-agent` gains one public function that returns the agent ID of a `Config`. `propose`, `verify_bundles`, `wiring::require_running_strategy` and the unbuilt R91 (`trader agent id`) call it. An archtest row in `crates/archtest/tests/single_definitions.rs` asserts that `AgentSpec {` occurs under `crates/*/src` only in `pt-agent`. Steps: one in `pt-agent` after the agent-loop steps; one on `crates/cli/src/wiring.rs` in a chain After `cli-strategy` and after that step; `cli-agent` is ordered After it. No behaviour changes; committed tests pass unedited.
- A11. Gap line 7: ratified as built: with `strategy.id` the agent ID and no stored proposal, `outputs_json.weights` holds one entry per universe symbol with a signal, each `"0.000000"`, and `orders` is empty. Not an empty map. One pin. This settles the open `cli-strategy` review finding on the key set of the zero-weights case.
- A12. Gap line 9: the kill switch must not refuse any `strategy.id` (landed R-590 and `config_check_and_flatten_accept_a_foreign_strategy_id`); `cancel-open` follows the same function. For an ID outside the registry `running_strategy` takes the agent path, reads no store and cannot fail on a parsed config; the kill switch never reads `ctx.strategy`. R-764 and R-765 state it. Pin: `cancel-open --yes` and `flatten --yes` with `strategy.id = "nope"` exit 0.
- A13. Gap line 11: ratified as built: `backtest run` prints no family line; "with family `sma10-v1`" means the family of the stored `backtest_runs` row and of the trial row. The output is the thirteen landed lines.
- A14. Gap line 12: the `message` of the error line is `invalid validation input: unknown strategy "nope"` (landed Display of `ValidateError::Invalid`); the check compares the suffix `unknown strategy "nope"`.
- A15. Gap line 13: ratified as built: the line is exactly `survivorship_biased`, the fourteenth and last line, after `trials`. One pin of the position.
- A16. `## Defaults` is unchanged. No new digest item is cited. No `conflicts.md` entry is newly affected.
- O1. For the unbuilt R98 (`agent propose`): the error line is written when `propose` returns `Err`, or when the run stored a proposal of the primary seed that is not `valid`; a later run that only reads stored statuses writes none.
- O2. `verify_bundles` rebuilds with the current config; a change of a bundle-shaping key that is not part of the agent ID lists every earlier bundle of that agent ID as differing. Not changed here.
- O3. `verify_bundles` compares the stored body with the rebuilt bytes and does not hash the stored body. Not changed here.

## Revision 23: close the requirement gaps (2026-12-15)

Goal: close the 13 lines of `.devteam/state/gaps/frontier-research.md` from chains `cli-propose-loop` (R107) and `validate-agent-eval` (V31, V32), including the sizing defect found at V32. Built state read at `chain/frontier-research/validate-agent-eval` `73e4c0c` (V31; V32 not committed, chain parked), `chain/frontier-research/cli-strategy` `eaaa104` and `chain/frontier-research/cli-propose-loop`. The V32 work in progress was undone; its patch and locked test are kept outside the repo for reference only.

### Defect

`target_weights` (`crates/portfolio/src/weights.rs`) is vol-target sizing: `u_i = signal_i / vol_i`, `w = u * target_vol / sqrt(u'Cu)`, then the `max_weight` clamp and the `max_gross` shrink. A common factor on every signal cancels: the sizing is homogeneous of degree 0 in the signals, not linear as the D-126 reason states. `StoredAgent` passes the stored fractions as blend weights and uses `cash` only when it is 1, so `{bh-volscaled-v1 0.5, cash 0.5}` trades exactly as `{bh-volscaled-v1 1, cash 0}` on every path (`pt_engine::decision::decide` for `pt-live` and `pt-shadow`, `pt_engine::schedule::weights_schedule` for the backtest runner). The system prompt (`system-v1.txt`) tells the model the rest of capital stays in cash.

### Questions

- Q-R46. What does the cash fraction of a stored allocation do to the traded weights?
  - Answer: scale the sized weights by `(1 - cash)` on the paper path and in the evaluation. `Strategy` gains one provided method, the exposure at a date, default 1; `decide` and `weights_schedule` multiply each sized weight by it after the caps and round to 6 places; `StoredAgent` returns `1 - cash` of the effective allocation; `RunningStrategy` forwards it. Every landed strategy keeps its weights byte for byte (factor 1). Signals of `Blend` and `StoredAgent` do not change, so their requirements and committed tests stand unedited. Tool fractions keep acting on signals: `{tsmom 0.3, bh 0.2, cash 0.5}` trades half of the vol-targeted portfolio of the 60/40 signal mix. The section 3 constraint is lifted for `crates/engine/src/decision.rs` and `crates/engine/src/schedule.rs`, and Q6 "unchanged path" is narrowed to match. The system prompt and every agent ID stay unchanged. The locked V32 case `half_cash_proposals_differ_from_both_extremes` holds as written.
- Q-R47. Which sessions does `evaluate_agent` score between the start (later of cutoff and first proposal session) and the last session that holds a primary-seed proposal row?
  - Answer: every stored calendar session in that range. A session without a primary-seed row holds the previous effective allocation, as an invalid one does and as the paper path does (D-125, `Store::effective_allocation`). The return series is contiguous, one return per scored session, so `n_obs` of the trial (R-852) equals `scored_sessions`. A scored session without a primary-seed row counts as not valid in `invalid_fraction` (A9). One red-phase step on `crates/validate/src/agent_eval.rs` before the simulation steps; the eight committed tests of `agent_eval_sessions.rs` pass unedited.
- Q-R48. Which returns does `AgentEval.sharpe` use?
  - Answer: the per-period (not annualised) Sharpe of the daily excess returns over `strategy.risk_free_symbol`, `pt_stats::perf::sharpe(excess_returns(..))`: the definition of the landed `trials.sharpe` rows that R-852 writes it beside. `Some(0.0)` for a series without variation or with one return; `None` only when no session is scored. An all-cash agent has raw returns exactly 0 and a Sharpe that is not 0.

### Assumptions (from the architect, questions mode)

- A1. New IDs start at R-1042, D-349, Q-R46, V43, R119, U71, H58; a `pt-engine` step takes the first K number unused in any plan under `docs/design/`; `standards.md` section 4 rows from 90; the next guardrail ID follows the highest in `guardrails.md`.
- A2. No row of a committed step changes and no committed test is edited. V31 (`73e4c0c`) keeps its row and its test file; a change to code V31 built is a new red-phase step in `validate-agent-eval` (not landed, review not started; precedent Revision 22 A3). Rows of the uncommitted V32 to V37 may change. No landed, integrated or in-review chain gains a step.
- A3. The V32 work in progress and its locked test are not kept as written. V32 is split into new-ID steps (agent series; baselines; Sharpe), each under `STEP_TARGET`.
- A4. Gap line 1 (R-859): exit rule ratified as built in `crates/cli/src/cmd_agent.rs` and D-283: exit 1 when the stored status of the primary seed (`model.seeds[0]`) for the session is not `valid`, else 0; other seeds never change the exit code; the rule is the same on a first run and on a run that only reads stored statuses. Both seeds refused: two lines, exit 1. One test-only pin (both seeds `invalid`, then a second run) in a new chain `cli-propose-loop-pins` After `cli-propose-loop`.
- A5. `first_session` is the earliest session of any stored proposal of the agent ID, any seed, any status (D-153); ratified as built. It is reported also when no session is scored. Proposals of non-primary seeds count toward `first_session` and never toward the scored sessions.
- A6. The scored range ends at the last session that holds a primary-seed proposal row of any status, further bounded by A12; never at the end of the stored calendar.
- A7. An unset `model.training_cutoff` gives start = `first_session`; ratified as built.
- A8. With no primary-seed row after the start, `scored_sessions == 0` and every statistic is `None`.
- A9. A scored session without a primary-seed row counts as not valid in `invalid_fraction` (numerator: scored sessions whose primary-seed proposal is absent or not `valid`; denominator: `scored_sessions`; 0 when none is scored).
- A10. The agent is simulated as the landed `StoredAgent` of the primary seed through `pt_engine::schedule::run_backtest` with one `Rebalance { signal_date: s, trade_date: next_session(s) }` per scored session.
- A11. Previous allocation: the latest `valid` primary-seed proposal with session on or before `s` (`Store::effective_allocation`). The valid proposal of the unscored `first_session` counts. With no earlier valid proposal every weight is 0 (R-756).
- A12. A session is scored only when `next_session(s)` is in the stored calendar and every universe symbol and `strategy.risk_free_symbol` has a stored bar of `data.feed` on it; a later session is neither scored nor counted (`simulate` returns `MissingBar` otherwise).
- A13. Window and capital: `SimConfig.start` = the first scored session, `end` = `next_session` of the last scored session; `initial_capital` = `cfg.backtest.initial_capital`; `cost` = `cfg.cost.shadow`; limits and sizing from `params_from_config(cfg)`; adjusted prices as `Setup::build`. Daily returns are `returns_from_equity` of the equity points.
- A14. See Q-R48.
- A15. The regressions of R-850 read the raw simulated returns, as its row states.
- A16. Architecture 6.12 gains one public function that returns the dated daily return series of the agent and of both baselines for the scored sessions; `evaluate_agent` calls it; `AgentEval` keeps its fields. Checks assert on the series: all cash is exactly 0 on every date; 100% `bh-volscaled-v1` equals the benchmark series within 1e-12; the first date is `next_session` of the first scored session; an allocation change at `s` first changes the return of `next_session(s)`.
- A17. Baselines use the schedule, window, capital and cost of the agent. `bh-volscaled-v1`: `registry::build` of that ID with `tool_context(cfg, stored calendar)`. `static-blend` at session `s`: `Blend` with equal fractions over the IDs of `allocatable_json` of the primary-seed row in force at `s`, no cash; an empty set gives weight 0. An ID that `registry::build` refuses propagates as `ValidateError`.
- A18. R-850's case "exactly 0.5 times the baseline" is checked on a public pure regression function over given series, not through stored proposals.
- A19. (Q-R46) The exposure is a fraction in [0, 1]; `decide_with` takes no strategy and stays unscaled; with no effective allocation the exposure is 1. Each changed observable gets a requirement row: the weights and orders of a decision whose effective allocation has `0 < cash < 1`; nothing else changes, proven by the landed and committed tests of `pt-engine`, `pt-live`, `pt-shadow`, `pt-validate` and `pt-cli` passing unedited. D-126 is amended (reason corrected; `pt-engine` changes in two files), the section 3 constraint row is amended, and a `standards.md` section 4 row records Q-R46 against that constraint. Chain order: `pt-strategy` trait, then `pt-engine`, then `pt-agent` `stored.rs`, then `validate-agent-eval`; the `pt-cli` wrapper chain is After `cli-strategy` and the `pt-agent` chain, and `cli-agent` is After it.
- A22. `## Defaults` is unchanged. No new digest item is cited; R-849 keeps S155-X08. No `conflicts.md` entry is newly affected.

## Revision 24: close the requirement gaps (2026-12-15)

Source: the 13 lines of `.devteam/state/gaps/frontier-research.md` logged by steps K34 and K36 of chain `engine-exposure`, R115 of `cli-agent-id`, R119 of `cli-strategy-exposure`, and V43, V44, V45, V47 and V48 of `validate-agent-eval` (at `87c5e07`). Questions pass by the architect; answer by the owner through AskUserQuestion.

### Q-R49. The private copies of `runner.rs` rules in `crates/validate/src/agent_eval.rs`

Question: `agent_eval.rs` at `fed1388` holds private copies of five rules of `runner.rs` (`Setup::build`): (i) `symbol`, (ii) `universe_symbols`, (iii) `bound_symbols`, (iv) `shortable_symbols`, (v) the error prefixes `tool context: ` and `strategy "<id>": `. No compiler check and no test ties them to `runner.rs`. Keep them, share them in a later chain, share them inside `validate-agent-eval`, or split `Setup`?

Answer: Keep the private copies (recommended). `standards.md` section 4 gains a row against ST-15 for copies (i) to (v), citing rows 27, 69 and 78, and records the missing compiler guard as a residual. Architecture gains D-360. No step is added; V48 to V51 and V33 to V37 are unchanged.

### Assumptions

- A1. New IDs start at R-1059, D-360, Q-R49 and V52; a `pt-engine` step takes K37; new `standards.md` section 4 rows start at row 97; no new guardrail is expected.
- A2. No row of a committed step changes and no committed test is edited. R-1038, R-1043, R-1045, R-1047, R-1049, R-1050, R-1053 and Arch 6.12 are amended to state behaviour as built. An as-built choice that a test can reach and no committed test asserts gets a test-only pin step; a path no test can reach is stated in the architecture with no pin. No landed or reviewed chain gains a step.
- A3. Gap K34: R-1043 case (5) is amended to `Err(EngineError::DataNotReady { symbol: "A", date: 2024-01-02 })` (R-196); the committed `decide_exposure.rs` asserts it.
- A4. Gap R115: ratified as built. When `config_agent_id` fails, `require_running_strategy` refuses with exactly the R-764 text; a parsed config cannot reach the path (`seeds_fit_i64`); no pin.
- A5. Gap K36: ratified as built. Per rebalance in schedule order: signals, exposure, the 0-to-1 check, risk and sizing, scaling; the first error ends the call. R-1045 states the order. Pin: test-only step K37 in a new chain `engine-exposure-pins`, After `engine-exposure`, file `crates/engine/tests/schedule_exposure_order_pins.rs`.
- A6. Gap V43: ratified as built. The stored calendar is read before the scored range is chosen; a store with no stored session gives `Err(ValidateError::Store(_))` for any agent ID with a row. R-1049 case (10) gains the seed-2-only case. Pin: A11.
- A7. Gap V44, source of the bars: ratified as built. `Scored::load` loads one `StoreView` (adjusted, `data.feed`, no as-of cut, universe in config order then the risk-free symbol unless held); the bar bound and every simulation of `agent_returns` read it. D-352 and Arch 6.12 state this.
- A8. Gap V44, errors and their order: ratified as built: (1) `Store::proposals` fails: Store; (2) no row: Invalid `agent "<id>" has no stored proposal`; (3) empty seeds or `seeds[0]` above i64::MAX: Invalid; (4) no stored session: Store; (5) a refused universe symbol, first in config order: Invalid `symbol "<s>": <e>`; (6) a refused risk-free symbol: the same; (7) `StoreView::load` fails: Data. Every check runs whether or not a session is scored.
- A9. Gaps V45, V47 and V48 (builds with an empty scored range, texts and order of build failures): ratified as built, as `agent_eval.rs` holds them at the end of V48 (`87c5e07`): the tool context and the allocatable sets are built before `StoredAgent::new`; builds run whether or not a session is scored. Arch 6.12 states the order and the texts. Build failures no test can reach after `Scored::load` succeeds get no pin; the static-blend failures that can be reached keep R-1055.
- A10. Gap R119: ratified as built. `RunningStrategy::exposure` builds its own `StoredAgent` per call (one more calendar read and tool context per decision); no measurement asks for a shared build. The residual of two reads of `effective_allocation` within one decision is recorded in D-350; the exposure stays within 0 to 1.
- A11. Pins of `validate-agent-eval`: test-only step V52 in a new chain `validate-agent-eval-pins`, After `validate-agent-eval`, file `crates/validate/tests/agent_eval_errors_pins.rs`, requirement R-1059: (a) seed-2 rows only, no calendar: Store; (b) a universe symbol made invalid after parse: Invalid starting `invalid validation input: symbol "`; (c) the risk-free symbol made invalid after parse: the same; (d) no stored session and a refused symbol: Store.
- A12. The shortable set of the evaluation is `[[universe]].shortable` alone, the backtest runner's rule; broker flags of past sessions are not stored. D-353 states this.
- A13. `## Defaults` gains two sentences: under "Error behaviour", "With two failing inputs, which error is returned is not an interface unless a requirement or Arch 6 states the order; a test provokes one failure at a time."; under "Limits and sizes", "How often a call reads the store or loads a view is not an interface unless a non-functional requirement names it."
- A14. Gap V48 (an allocatable set with duplicate IDs, the text for a set that is not a JSON array of strings, `params_canonical` of the private static blend): stated as built in Arch 6.12 (each entry gets 1/n; Invalid `allocatable set of <session>: <serde error>`; `seed=<primary seed>`, which `run_backtest` does not read); no pin unless the design pass finds a reachable case no test asserts. No new digest item is cited, and no `conflicts.md` entry is newly affected.

## Revision 25: close the requirement gaps (2026-12-15)

Source: the 11 lines of `.devteam/state/gaps/frontier-research.md` logged by steps V50, V51, V34 and V36 of chain `validate-agent-eval` (V36 as first built at `abf8cc0`, undone for size and replanned as V36, V53 and V54 by replan 12), and two questions the architect found while reading R-853 against the code at `81b3625`. Questions pass by the architect; answers by the owner through AskUserQuestion.

### Q-R50. The error of `write_agent_report` on an I/O failure

Question: `ValidateError` has no I/O variant. When `write_agent_report` cannot create `out_dir` or write a report file, return `ValidateError::Invalid` as built, or add `ValidateError::Io(String)`?

Answer: `ValidateError::Invalid` (recommended), with the texts `create <dir>: <io error>` and `write <path>: <io error>`, which are not an interface. Precedent: `crates/data/src/capture.rs#replace_file`. `crates/validate/src/error.rs` does not change.

### Q-R51. The private copies `replace_file`, `text` and `decimal_f64` in `crates/validate/src/agent_eval.rs`

Question: keep the three private copies (the fourth copy of the tmp-then-rename rule, a copy of `crates/ops/src/report.rs#text`, a copy of the private `to_f64` of `runner.rs`), or share them through one public helper in a new chain?

Answer: keep the private copies (recommended). `standards.md` section 4 gains row 99 after rows 27, 69, 78 and 97, and accepts as a residual that no compiler check and no test ties the copies together. No step is added.

### Q-R52. The source of `AgentEval.bundle_mismatches`

Question: it is 0 as built, so the `fidelity` criterion of D-166 always passes. Set it in R94, in `evaluate_agent` through a new chain, or keep 0?

Answer: set in R94 (recommended). Step R94 of chain `cli-agent` (`trader agent report`, not built) sets `eval.bundle_mismatches = verify_bundles(&store, &cfg)?.len()` before it calls `write_agent_report`; `crates/agent/src/run.rs#verify_bundles` joins R94's Uses. R-861 gains a case: one stored bundle body with a byte changed gives `signoff.fidelity.pass` false and verdict `fail`, and an error from `verify_bundles` gives exit 1. `evaluate_agent` keeps 0; `write_agent_report` judges the field as given.

### Q-R53. The source of `AgentEval.backfilled_records`

Question: it is 0 as built and no requirement defines it. Sum it in R94 from the stored bundles, or keep 0?

Answer: sum in R94 (recommended). R94 sets it to the sum of the top-level `backfilled` counts of the stored bundles of the config's agent ID (`Store::bundles`), together with Q-R52; a body that cannot be read adds 0 (`verify_bundles` already counts it as a mismatch). R-861 gains a case.

### Assumptions

The architect's assumptions A1 to A16 of the Revision 25 questions pass are adopted as written in the questions report, in summary:

- A1. Gap V50: D-356 is restated as built: `excess[i] = agent[i] - (c(d_i)/c(s_i) - 1)` from `runner::risk_free_closes`; `runner::excess_returns` is not called. No step.
- A2. Gap V50: with no scored session `evaluate_agent` runs checks (1) to (7) of Arch 6.12 and returns `Ok` with the four statistics `None`, calling neither `agent_returns` nor `risk_free_closes`. Pinned per A13.
- A3. Gap V51: standards section 4 row 92 reads "within 1e-9 (R-1057 case (4))". No step.
- A4. Gap V34: the other seeds are those of the stored rows of the agent ID, any seed other than `model.seeds[0]` with a valid row on the session. Pinned per A13.
- A5. Gap V34: a valid row with an absent or refused allocation gives `ValidateError::Invalid` and is not counted in `seed_missing`; reading rules as built. Pinned per A13.
- A6. Gap V34: the L1 distance over the union of strategy IDs (absent = 0) plus the cash difference, in Decimal; mean per session over the valid other seeds, then over the sessions, each weighted 1; one conversion to f64. Pinned per A13.
- A7. Gap V36: the JSON is one object written by `serde_json::to_string_pretty`, keys in byte order; 23 top-level keys named as the `AgentEval` fields plus `signoff`; counts as integers, fractions and statistics as numbers or null, a regression as `{alpha, beta, alpha_t, n}` or null, dates as `YYYY-MM-DD`, an unset `training_cutoff` as null.
- A8. Gaps V36 and V53: `signoff` holds `sessions`, `fidelity`, `validity` (each `{value, limit, pass}` after `crates/shadow/src/signoff.rs`, validity compared in Decimal and passing at equality) and `verdict` (`pass` or `fail`; `fail` with 0 scored sessions).
- A9. Gap V36: `agent-report.md` as the V54 plan row and the undone V36 describe (verdict line in upper case, 20 keys in a fixed order, the regression and sign-off tables, `-` for null, the closing line); the tests check the verdict line, the three criterion rows and `-` for an absent regression.
- A10. Gap V36: a missing `out_dir` and its parents are created; the JSON is built and checked before any file action.
- A11. Gap V36: `proposals > scored_sessions` gives `Invalid "<p> proposals exceed <n> scored sessions"` before any file action.
- A12. Gap V36: each file is atomic on its own (tmp then rename); the JSON is renamed first, then the markdown; the pair is not atomic; V37 registers the trial after both renames.
- A13. The as-built statements of A2, A4, A5 and A6 that no committed test proves get test-only pin steps from V55 and requirements from R-1061, appended to the unbuilt chain `validate-agent-eval-pins`. No step is added to `validate-agent-eval` or to a landed chain.
- A14. R-853 and the Arch 6.12 rows that name V36 are restated per replan 12: V36 proves the JSON keys, the write, `invalid_fraction`, A10 and A11; V53 proves `signoff`; V54 proves the markdown and the second file.
- A15. `conflicts.md` K1602 and K1605 are settled by D-161 and do not affect this revision.
- A16. Numbering continues at Q-R54, D-362, R-1061 and standards section 4 row 99. No digest item is newly cited.

## Revision 26: close the requirement gaps (2026-12-16)

Source: the 10 lines of `.devteam/state/gaps/frontier-research.md` logged by steps V37 and V51 of chain `validate-agent-eval` (landed, main `d754b41`) and R90 to R93 of the active chain `cli-agent` (R90 `1fc7b3b`, R91 `00b9687`, R92 `4579678`, R93 `f35f3dd`). Questions pass by the architect; the answer by the owner through AskUserQuestion.

### Q-R54. A complete `[model]` for `agent id`, `agent verify` and `agent report` with the agent disabled

Question: config validation requires `model.name`, `model.weights_sha256` and `model.training_cutoff` only when `agent.enabled = true`. With the agent disabled, `trader agent id` prints an ID built from the empty name and weights (exit 0) and `trader agent verify` prints `bundles=0 mismatches=0` (exit 0). Ratify, refuse an incomplete model identity whatever `agent.enabled` is, or require `agent.enabled = true` as `propose` does?

Answer: ratify as built (recommended). R-857 and Arch 6.10 say an incomplete `[model]` exits 1 when `agent.enabled = true`. `id`, `verify` and `report` read the config as given and need no `agent.enabled`; `report` keeps working after the agent is disabled at the end of a trial. Nothing is stored under an ID of empty fields, because `propose` refuses a disabled agent. Only test-only pins are added.

### Assumptions

The architect's assumptions A1 to A12 of the Revision 26 questions pass are adopted as written, in summary:

- A1. Numbering continues at Q-R55, D-368, R-1070, V60, R121, standards section 4 row 101 and GR-61.
- A2. No committed step row changes and no committed test is edited; no step is added to a landed chain or to `cli-agent` before R94. Ratified behaviour gets test-only pins: V37 and report pins appended to `validate-agent-report-pins`; the `regress` pin appended to `validate-agent-eval-pins`; CLI pins in a new chain `cli-agent-pins` (R121 onward), After `cli-agent`. A path no test can reach through the public API is stated in Arch 6.10 or 6.12 without a pin.
- A3. Gap V37 baselines: `write_agent_report` registers one trial row, family `agent`; no baseline is registered under any family (D-154). R-852 restated. Pin: after one report `trials("agent")` has one row and `trials("bh-volscaled-v1")`, `trials("static-blend")`, `trials("benchmark")` are empty.
- A4. Gap V37 failures: the trial is registered after both renames; a failed `register_trial` leaves both files and returns `ValidateError::Store`, and a retry rewrites both and registers one run; `scored_sessions` above `u32::MAX` gives `ValidateError::Invalid` `<n> scored sessions do not fit in u32` before any file action; `scored_sessions > 0` with `sharpe` None registers nothing (unreachable from `evaluate_agent`). D-362 and Arch 6.12 state these. Pin: the u32 overflow case. The failed-registration path gets no pin.
- A5. Gap V51: the baseline has no variation when `sxx <= n * f64::EPSILON * sum(x_i^2)` or `sxx` is not finite; `regress` returns None. R-1057, D-357 and Arch 6.12 state the formula. Pin: a constant inexact-mean baseline gives None, and a baseline above the bound gives Some.
- A6. Gap R90: an empty stored calendar and a calendar with no completed session both exit 1 with empty stdout and one JSON error log line `no completed session in the stored calendar`; any other `Store::calendar` error propagates with context `calendar`. R-876 restated. Pin: the full message for a store with no session.
- A7. Gap R91 temperature and model: `temperature=` prints `Decimal::normalize` of the value (`0`, `0.7`, `2`); an incomplete `[model]` with `agent.enabled = true` exits 1 with empty stdout and one JSON error log line holding `model.<key>`. Pins: 0.7 and a missing `weights_sha256`.
- A8. Gap R91 unknown tool: the refusal is one plain stderr line `agent.tools: unknown strategy "<id>"`, exit 1, empty stdout, no JSON log (precedent `backtest run --capital`); every other error of the `agent` commands is a JSON log line. Arch 6.10 states this. Pin: stderr equals exactly that line.
- A9. Gaps R92: `trader agent doctor` as built; Arch 6.10 gains "`trader agent doctor`, exact": one stdout line among `ok`, `no tool call`, `no final reply`, `endpoint not allowed`, `timeout`, `http status <n>`, `malformed reply`, `transport error`; exit 0 only on `ok`; request 1 offers only `universe` with seed `model.seeds[0]` and the user message `Call the universe tool once, then reply with the text ok.`; request 2 appends the assistant message and one tool message per call holding the JSON array of the `[[universe]]` symbols; `agent.enabled` not required; minimum stage `ingest`, stage `backtest` exits 4 with no request; a config error exits 1 with empty stdout and a JSON log line. Pins as listed in the questions report.
- A10. Gap R93: an empty store prints `bundles=0 mismatches=0`, exit 0 (R-860 gains the case); an unreadable or invalid config exits 1 with empty stdout and a JSON log line; no minimum stage, no request; the disabled or incomplete model follows Q-R54. Pin: a missing config file.
- A11. The R94 plan row is unchanged.
- A12. `## Defaults` unchanged; no digest item newly cited; no `conflicts.md` entry newly affected.

## Revision 27: close the requirement gaps (2026-12-16)

Source: the 10 lines of `.devteam/state/gaps/frontier-research.md` logged by steps R93 and R94 of chain `cli-agent` (landed, main `c207ddc`) and R96 to R98 of chain `cli-run` (reviewed, tip `698ab0b`, integrated on `integration/frontier-research` `5cf1d6c`, landing). The cli-run review round 1 fixes closed part of them (gap status G1 to G10 in the questions pass). Questions pass by the architect; the answers by the owner through AskUserQuestion.

### Q-R55. The primary seed gate of `trader run` step (c)

Question: step (c) skips `propose` when the primary seed (`model.seeds[0]`) already has a stored proposal for the decision session, so a secondary seed that an earlier `propose` error left missing is never filled by later runs. Keep this, or fill every configured seed with no stored proposal?

Answer: keep as built (recommended). The gate is the primary seed only, as Arch 6.10 step (c) and R-762 say. An operator fills a missing secondary seed with `trader agent propose`, which sends only the seeds that are not stored; `seed_missing` in the report counts the gap. A pin test only, in a new chain `cli-run-pins`. `cli-run` is not changed.

### Q-R56. `trader agent verify` on a missing store file

Question: `trader agent verify` with a `run.db_path` that does not exist creates an empty store through `wiring::open_store`, prints `bundles=0 mismatches=0` and exits 0. Keep this, or refuse a missing store file?

Answer: keep as built (recommended). Every command opens the store through `wiring::open_store`, which creates it when absent; `trader agent report` on that path refuses with `no proposals for <agent_id>`. A pin test only, in a new chain `cli-agent-store-pins`.

### Assumptions

The architect's assumptions A1 to A12 of the Revision 27 questions pass are adopted as written, in summary:

- A1. Numbering continues at Q-R57, D-374, R-1084, step R127, standards section 4 row 106 and the next free GR number. No new guardrail.
- A2. No step is added to `cli-agent`, `cli-agent-pins` or `cli-run`, and no committed test is edited. Amended rows of committed steps (R-761, R-762, R-763, R-860, R-861) state the behaviour as built.
- A3. Pins go in two new chains, prefix R, sharing no files: `cli-agent-store-pins` After `cli-agent`; `cli-run-pins` After `cli-run`.
- A4. G1(b) and G2 kept as built. Arch 6.10 "`trader agent report`, exact" Order gains step (3a), `Store::proposals(<agent ID>)`; an empty result is a refusal holding `no proposals for <agent_id>`. `report` and `verify` have no minimum stage. Pins in `cli-agent-store-pins`: verify with an unknown `agent.tools` entry gives `bundles=0 mismatches=0`, exit 0, empty stderr; report at stage `backtest` with stored proposals exits 0; `backfilled` summing above `u64::MAX` gives exit 1, empty stdout, no `agent-report.json`, no trial row. The overflow text is not an interface.
- A5. G3 and G4 kept as built. Arch 6.10 step (b) is restated: `now` read once; the session is `decision_session(calendar, now)` for the snapshot and the fit; derive gets the same `now`; each of snapshot, derive and fit runs and logs its own failure; with no completed session one line `derive failed: snapshotting the universe: no completed session in the stored calendar`, derive still runs, the fit is skipped with no line; texts `derive failed: snapshotting the universe: <e>`, `derive failed: <e>`, `derive failed: fitting the sestm model: <e>`. R-761 gains the stored `sestm` model fitted through the decision session as its fit observable. Pins in `cli-run-pins`: a `text_models` trigger gives one `derive failed: fitting the sestm model: ` line with the same output line and exit code; the no-session case; triggers on `universe_snapshots` and `documents` together give two lines, snapshot first.
- A6. G5 kept as built. R-762 states that step (c) does not read `ingest.enabled` and does not depend on step (b). No pin.
- A7. G6: the recomputed session of step (c) is kept and stated in Arch 6.10 (c); which session (b) and (c) pick across a session cut is not an interface. No pin.
- A8. G7: the private `ModelClient` construction in `cmd_run.rs` is kept; a new `standards.md` section 4 row records it against ST-15 as a residual copy (precedent Q-R49, Q-R51).
- A9. G8, G9 and G10 kept as built. R-763 states the texts of A5 and `the ingest tick failed for sources: <names>` (one line per run naming every source with `errors > 0` in config order, joined by `,`), `the ingest tick failed: <e>` for a tick `Err`, `agent propose stored the primary seed as <status>`, `agent propose failed: <e>`. Pins in `cli-run-pins`: two failing sources give one line naming both; a not-due run with a failing source gives one line, empty stdout, exit 0; a non-loopback `PT_SOURCE_URL_WIRE` gives one line starting `the ingest tick failed: `, no source request, and the same output line and exit code. Empty `model.seeds` is unreachable (`pt-config` requires 1 to 8 seeds); stated with no pin.
- A10. Q-R55 pin in `cli-run-pins`: a proposal of only the primary seed stored through `Store`, then a due run sends no model request.
- A11. Q-R56 pin in `cli-agent-store-pins`: `verify` on a missing `run.db_path` prints `bundles=0 mismatches=0`, exit 0, and the file then exists.
- A12. `## Defaults` unchanged; no digest item newly cited; no `conflicts.md` entry affected.
- A13 (added by the orchestrator). The integration mutation report of `cli-run` (report-only, `crates/cli/src/**`) missed three mutants in `propose_session`: `crates/cli/src/cmd_run.rs:242:39` `&&` to `||`, `cmd_run.rs:242:55` `==` to `!=`, `cmd_run.rs:254:39` `==` to `!=`. `cli-run-pins` pins the conditions these lines decide, through the binary, so that each mutant fails a test.

## Revision 28: documents and features computed in the bundle's second (2026-12-17)

Source: chain `cli-final`, step R102 (R-877). The end-to-end test found that `headline_rows` drops a document that `ingest derive` computed earlier in the same wall-clock second as the first `agent propose`. The bundle's `created_at` is cut to whole seconds (D-270, A14; `crates/agent/src/run.rs:122`); `computed_at` keeps nanoseconds (R-726, R-727); readers keep `computed_at <= created_at` (D-297; `crates/store/src/pit.rs` `documents_of`). In `trader run`, step (b) derive and step (c) propose run in one process, usually in the same second, so the session's bundle misses its fresh headlines for every seed (D-341 reuses the stored bundle). Replan 1 of `cli-final` reported CAUSE: architecture; the question went to the owner through AskUserQuestion.

### Q-cli-final-1. Documents and features computed in the bundle's own second

Question: how should a document or feature computed in the bundle's own second, before the bundle, be treated by `load_inputs` and the `features` tool? (A) read rows with `computed_at < created_at + 1 s`, the D-285 bound for proposals; (B) keep as built and make R-877's test wait for the next whole second; (C) store `created_at` untruncated; (D) cut `computed_at` to whole seconds in derive.

Answer: A (recommended). Documents and features use the D-285 bound: a row is read when `computed_at < created_at + 1 s` (`known_by = created_at + 1 s - 1 ns`), in every reader of `crates/agent/src/store_view.rs` (`headline_rows`, the feature and filing readers) and in the `features` call of `crates/agent/src/tools.rs`. D-297 and Arch 6.9 "Knowledge axis, per reader" change; R-736, R-827, R-977, R-978 and R-980 (edge "`created_at` to the second") are restated. The D-285 residual is accepted: a row computed later in the bundle's second than the bundle itself is read on rebuild. R-980's "Late" draws at `created_at + 1 s` stay excluded; check that U52's generator draws no late row less than one second after `created_at`.

### Plan constraints

- `cli-final` has R99 (`877c1c9`), R100 (`d4f3e03`) and R101 (`2c877aa`) committed; R102 and R103 are not started. The test written for R102 (`crates/cli/tests/e2e_agent_full.rs`, 179 lines) is kept as written and must pass once the fix lands.
- The fix is one agent-crate step with a red test, in a new chain. R102 must not start before the fix has landed: re-cut `cli-final` so that R102 and R103 move to a chain After the fix chain (or another cut that keeps R99 to R101 as committed and keeps every commit passing CHECK_T0).
- No step is added to a landed chain; no committed test is edited.

## Revision 29: the R102 test reads the tool message through its data fence (2026-12-17)

Source: the review of chain `cli-final-e2e` (tip `e0b384d`, changes-requested). R-877 (Revision 28) and D-385 say R102 commits the test saved for it (179 lines) unedited. The saved test parses the tool message content directly as JSON (lines 154-155). As built and as specified (Arch 6.9 "Prompt", R-744, R-752; `crates/agent/src/run.rs:275`), every tool result is wrapped in `data_block`: `<<<DATA tool>>>\n<json>\n<<<END tool>>>`. The saved test therefore cannot pass, and the Revision 28 claim that it passes once U72 lands is wrong. The committed R102 test (`aed15dd`, 183 lines) replaces those two lines with a strip of the exact fence and then parses the JSON; no other line differs. No owner question: this corrects a statement of fact, and the code is unchanged.

### Correction

- R-877 and D-385 are restated: R102 commits the saved test with one change, the tool message read through its data fence (strip `<<<DATA tool>>>\n` and `\n<<<END tool>>>`, each asserted, then parse the JSON), as committed in `aed15dd`. The plan row "Re-cut of R102, revision 28" says the same.
- No step, chain or test changes. `cli-final-e2e` R102 and R103 stay as committed.

## Revision 30: close the requirement gaps of 2026-12-17 (2026-12-17)

Source: `.devteam/state/gaps/frontier-research.md` (5 lines, after Revision 29 closed the R102 line). Every chain has landed; new steps go in new chains only.

### Questions

- **Q-R57 (D-383): which bound do bar versions and the market view use?** `price_rows` (`crates/agent/src/store_view.rs:381-401`) and `view_loader` (`crates/cli/src/cmd_agent.rs:342`, one `asof` for `bars_asof` and the `features_known` rows of `gpa`, `sim_cosine`, `sestm_score`) read up to `created_at`, while documents and features read up to `created_at + 1 s` (Revision 28). Step (a) of `trader run` stores bars with `fetched_at = now` (`crates/live/src/cycle.rs:135`), and step (c) proposes with `created_at` cut to whole seconds, so the session bar fetched in that second is missed by the bundle and every seed.
  - **Answer: A, one bound for everything.** `price_rows` and `view_loader` both pass `known_by(created_at)` (`created_at + 1 s - 1 ns`). `bars`, `vol_state`, `regime` and `strategy_signals` and the bundle `prices` read bar versions fetched before `created_at + 1 s`; `strategy_signals` reads the view's features to the same bound. `known_by` becomes `pub` in `pt-agent`. One agent chain (U73, `price_rows`), then one cli chain (R133, `view_loader`, After the agent chain). Stored bundles are neither migrated nor versioned (D-384 precedent); `trader agent verify` may now report a stored bundle whose second holds a later-fetched bar version. D-383 is replaced.
- **Q-R58 (R101): does the cron.example comment state the step (c) conditions?**
  - **Answer: add one comment line** naming both conditions (stage `dry_run`, `first_order` or `paper`; nothing proposed when the primary seed already has a stored proposal for the session), then pin the five comment lines verbatim. The line must not contain "source" in any case (R-666).

### Assumptions

- Numbering: D-386, R-1099, agent steps from U73, cli steps from R133, standards section 4 row 109.
- Gap line 1 (R99, R-862) is settled by the built code: lines in `registry::IDS` order (the Arch 6.5 table order), each `<id> <kind>` with kind `etf` or `stock`. A new test-only pin asserts the literal 16 lines. The branch `registry ID <id> has no kind` is unreachable and goes into Arch 8.4.
- Gap line 2 (R101 wording): R-863 is amended to fix the exact comment text (the four built lines plus the Q-R58 line), pinned verbatim in a new chain.
- Gap line 5 (U72, where `known_by` is computed): Arch 6.9 "Knowledge bound, exact" states it as built (once in `load_inputs`, once in `headline_rows`, once in `features`); no refactor step.
- Gap line 5 (U72, overflow): pinned in a new test-only agent chain: `load_inputs` with `created_at = DateTime::<Utc>::MAX_UTC` returns `AgentError::Invalid` starting `no bound one second after `; the `features` tool with `ToolEnv.created_at = MAX_UTC` answers `{"error": ...}` with that text (D-274); `MAX_UTC - 1 s` does not overflow. The Arch 8.4 row for `known_by` is removed; the `previous_allocation` overflow becomes an equivalent mutant. A `view_loader` overflow is reachable only through a stored bundle within one second of chrono's maximum and is listed in 8.4 with no pin.
- `BUNDLE_VERSION` stays 1. No committed test is edited. `## Defaults` unchanged; no digest item newly cited.

## Revision 31: the bar fixtures of the agent report tests sit inside the bundle's second (2026-12-17)

Source: CHECK_T1 of chain `agent-known-prices` at U73 (`0cd6849`). `crates/cli/tests/agent_report.rs` fails 4 of 6 tests: `bundle_mismatches` is 3 more than expected, one per stored bundle. Its fixture `proposed()` runs three `agent propose` calls, then stores the bars with `upsert_bars(.., Utc::now())` (line 97), on the premise "stored before the bars so no bundle holds a bar". All of it happens within the second of the bundles' `created_at`, so under the Q-R57 bound (`created_at + 1 s`, U73) the rebuild reads those bars and every stored bundle mismatches: the D-388 residual, now hit by a committed test. `agent_report_pins.rs:68` and `agent_report_store_pins.rs:72` have the same pattern and pass only by timing. Revision 30 checked only the fixed fetch instants and missed these wall-clock fixtures. No owner question: this follows from the Q-R57 answer.

### Correction

- The Revision 30 assumption "No committed test is edited" is narrowed: the bar fixtures of `crates/cli/tests/agent_report.rs`, `agent_report_pins.rs` and `agent_report_store_pins.rs` store their bars with a `fetched_at` at least one second after the last `created_at` of the stored bundles (for example `Utc::now() + Duration::seconds(2)`), so the premise "no bundle holds a bar" holds under the one-second bound. No assertion of those tests changes.
- These three fixture edits belong to U73, the step that moves the bound, so that U73 leaves CHECK_T1 passing. U73's Files gain the three test files.
