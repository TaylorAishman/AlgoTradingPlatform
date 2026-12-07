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
