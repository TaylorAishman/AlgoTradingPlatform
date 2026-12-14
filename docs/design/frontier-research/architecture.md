# frontier-research: architecture

Stage 3 of the design. Extends `docs/design/paper-trader/`, `docs/design/paper-trader-fixes/` and `docs/design/codebase-audit/`. Anything not listed here is unchanged. Code state: `main` at `bb699fa`. Inputs: the digest (S1 to S169, K01 to K1778), `standards.md`, `decisions.md` (Q1 to Q8 and "Assumptions").

Revision 1 (2026-12-06, `decisions.md` "Revision 1"): closes the 44 logged requirement gaps of chains `skeleton`, `skeleton-text`, `skeleton-config`, `skeleton-store-schema`, `skeleton-model`, `core-view`, `text-terms` and one plan defect of steps X02 and S03. Changed: 3 (budget), 6.1 to 6.4, 6.6, 6.7, 6.8 (`clean`, `novelty`), 6.9 (`data_block`), 6.13 and 6.14 (new), D-136, D-167 to D-176 (new), 8.3. Code state of the built chains: branches `chain/frontier-research/<chain>` at 2026-12-06.

Revision 2 (2026-12-06, `decisions.md` "Revision 2", with the M23 defect of R-831 against R-832 added by the coordinator during the revision): resolves the defects that stopped steps X02, C22, C25 and M23. Changed: 5 (rows A, E; the dependency table), 6.1 (`loopback`), 6.2 (`tools.bocpd_lambda`; the validation functions), 6.5 (derives of the changepoint types), 6.8 (`regime`), 6.11, 6.15 (new), D-152, D-159, D-177 to D-180 (new), 11 (Q-R3, answered by the owner: option A), 5, 6.6, 6.9, 6.10 (the view loader, D-185). It also closes the 23 lines of `.devteam/state/gaps/frontier-research.md` logged after revision 1 (steps D50, C22, C25, M23, X02, H21): 6.2 (source key rules, error text, `model.endpoint`, `model.path`), 6.3 (`bundles.body`), 6.5 (`quintile`, `demean_unit_gross`), D-181 to D-184 (new). Code state: `chain/frontier-research/skeleton-model` at `94b7427`, `chain/frontier-research/config-sources` at `11c357d`.

Revision 3 (2026-12-07, `decisions.md` "Revision 3"): closes the 29 lines of `.devteam/state/gaps/frontier-research.md` logged after revision 2 (steps T02, C22, C24, C26, C28, D53, M25, M26, X02). Three behaviours change (6.16): the closing tag of `strip_markup` (Q-R6), the host rule of `[[sources]]` (Q-R7), the build profile of the scheduled timing job (Q-R4). Every other statement added describes the code as built and reviewed. Changed: 6.2 (host, request, fields, stocks, agent rows; the validation table; `config_hash`), 6.3 (the bundle types, the field rule, stored instants, order of `bundles`), 6.4 (`expand`), 6.7 (`ModelClient`), 6.8 (filing sanitiser, `regime`), 6.16 (new), D-137, D-186 to D-193 (new), 8.3, 11. Code state: `chain/frontier-research/text-markup` at `5b0b500`, `config-sources` at `2e61a02`, `config-agent` at `9f7b6a3`, `config-hash` at `6142d7a`, `skeleton-store-agent` at `bd28427`, `skeleton-model` at `542019c`, `stats-changepoint` at `9a8db18`.

Revision 4 (2026-12-08, `decisions.md` "Revision 4"): closes the 26 lines of `.devteam/state/gaps/frontier-research.md` logged after revision 3 (steps X02, X04, C27, C29, C30, C31, D51, D52 with its replacements D65 to D68, D54). Six behaviours change (6.17): redirects and proxy variables in `pt_alpaca::http::HttpClient` and proxy variables in the webhook client of `pt-ops` (Q-R8), the fetch that starts the clock of `records.backfilled` (Q-R10), the direct-connection scan of `http_timeouts.rs`, the test agents of `pt-mock-alpaca`. Q-R9 keeps the secrets file strict as built by C29, which changes the landed `load_api_keys` (6.11). Every other statement added describes the code as built. Changed: 3, 5 (rows E, F, Q, Z), 6.2 (the secrets file; `[tools]`), 6.3 (the record types, the record rules, `put_proposal`), 6.4 (`HttpTransport`), 6.7 (token counts), 6.11, 6.17 (new), D-134, D-194 to D-203 (new), 8.1, 9, 10, 11. Code state: `main` at `f7f499a`; `chain/frontier-research/skeleton-store-pit` at `56bf3da` (D51, D65 to D68 committed), `config-hash` at `88902cd`, `config-agent` at `0a9e14f`, `skeleton-store-agent` at `bd74d9b`; `ureq` 3.5.2, `ureq-proto` 0.7.1.

Revision 5 (2026-12-09, `decisions.md` "Revision 5"): closes the 17 lines of `.devteam/state/gaps/frontier-research.md` logged after revision 4 (steps T08, T09, T10, H22). No built behaviour changes (6.18): every statement added for `crates/text/src/sestm.rs`, `crates/strategy/src/combo.rs` and `crates/strategy/src/sma.rs` describes the code as built, and the landed `tsmom-v1` is unchanged. The `non_finite` rules of `trend-ema-v1` and `xsmom-v1` and the `ID` constants of the unbuilt strategy modules specify code not yet written (H24 to H36). Changed: 2.3, 5 (the boundary sentence), 6.4 (the SESTM types), 6.5 (`combo.rs`, `sma.rs`, the `ID` constants), 6.8 (rows `tsmom-v1`, `tsmom-combo-v1`, `sma10-v1`, `trend-ema-v1`, `xsmom-v1`, `sestm_fit`, `sestm_score`; the new tables "`sestm_fit`, exact", "`sestm_score`, exact", "`non_finite`, exact"), 6.18 (new), D-142, D-204 to D-213 (new), 8.1, 8.4 (new), 10, 11. Code state: `main` at `e8e3ee8`; `chain/frontier-research/text-sestm` at `028aad9` (T08, T09, T10; reviewed), `strategy-trend-a` at `0cfbaa2` (H22, H23; in review).

Revision 6 (2026-12-09, `decisions.md` "Revision 6"): closes the 14 lines of `.devteam/state/gaps/frontier-research.md` logged after revision 5 (steps H24 to H30, with the findings of their first review round). One built behaviour changes (6.19): `pairs-ggr-v1` refuses a formation window that is not covered (D-219; the review fix of H30). Q-R11 is answered: the damped update of `erc_weights` is ratified as built, and D-146 and the 6.8 row `erc-v1` are rewritten to it. Every other statement added for `crates/strategy/src/trend_ema.rs`, `xsmom.rs`, `erc.rs` and `pairs.rs` describes the code as built. The session check of the wrapper of `registry::build` specifies code not yet written (H38, D-222). Changed: 2.1 (row S147), 2.3, 6.5 (`trend_ema.rs`, `xsmom.rs`, `erc.rs`, `pairs.rs`; the wrapper), 6.8 (rows `trend-ema-v1`, `xsmom-v1`, `erc-v1`, `pairs-ggr-v1`; the new tables "`trend-ema-v1` and `xsmom-v1`, exact", "`erc_weights` and `erc-v1`, exact", "`select_pairs`, `pair_position` and `pairs-ggr-v1`, exact"; the session sentence), 6.19 (new), D-146, D-214 to D-223 (new), 8.4, 10, 11. Code state: `main` at `bbec655` (holds `strategy-trend-a`); `chain/frontier-research/strategy-trend-b` at `c515d74` (H24, H25; in review), `strategy-erc` at `2ebb112` (H26, H27; in review), `strategy-pairs` at `79ae9aa` (H28, H29, H30; in review, the fix of H30 not committed).

Revision 7 (2026-12-11, `decisions.md` "Revision 7"): closes the 10 lines of `.devteam/state/gaps/frontier-research.md` logged after revision 6 (steps H31 to H36 and H47). One built behaviour changes (6.20): `lazy-prices-v1` reads the newest `sim_cosine` point released before the trade month (Q-R12, D-224; step H48 in the new chain `strategy-lazy-month`). Every other statement added for `crates/strategy/src/alpha_ops.rs`, `alphas.rs`, `gpa.rs`, `lazy.rs` and `sestm_signal.rs` describes the code as built. Changed: 2.3, 6.5 (`alpha_ops.rs`, `alphas.rs`, `gpa.rs`, `lazy.rs`, `sestm_signal.rs`; the session sentence), 6.8 (rows All `alpha101-*`, `gpa-v1`, `lazy-prices-v1`, `sestm-v1`; the new tables "The alpha operators, `alpha_value` and `Alpha`, exact" and "`gpa-v1`, `lazy-prices-v1` and `sestm-v1`, exact"), 6.20 (new), D-150, D-224 to D-231 (new), 8.4, 10, 11. The conflicts K1547, K1551, K1552, K1576, K1686, K1687, K1727 to K1730, K1744 to K1746, K1749, K1750, K1752 and K1761 stay as resolved (2.2); K1729 stays at three months. Code state: `main` at `69ace80` (holds `strategy-trend-a`, `strategy-trend-b`, `strategy-erc`); `integration/frontier-research` at `86278d1` (holds `strategy-pairs` and `strategy-features`: H34, H35, H47, H36 at `9e66b9e`; reviewed); `chain/frontier-research/strategy-alphas` at `f132434` (H31, H32, H33; in review).

Revision 8 (2026-12-11, `decisions.md` "Revision 8"): closes the 13 lines of `.devteam/state/gaps/frontier-research.md` logged after revision 7 (steps T12, T13, X05, D63, D56 to D59). No built behaviour changes (6.21). One interface is new: `Store::documents_of` with `DocumentScope` and `ScopedDocument` (Q-R13, D-232; step D72 in the new chain `store-document-scope`), and the document readers of `derive`, `fit_sestm_if_due` and `load_inputs` are specified on it (6.8 "Document readers, exact", D-237). Every other statement added for `crates/store/src/pit.rs`, `crates/text/src/normalize.rs`, `crates/model/src/wire.rs` and `crates/store/tests/migrate_0007_constraints.rs` describes the code as built. Changed: 2.3, 6.3 (the types of the document, feature, universe and text model repositories; `documents_of`; the row count of a test; the new tables "Documents, exact", "Features, exact", "Universe snapshots, exact", "Text models, exact", "Scoped document read, exact"), 6.7 (`parse_reply`, message), 6.8 (rows Headline sanitiser, Feature `sim_cosine`, `clean`, Feature `sestm_score`, SESTM training set; the new table "Document readers, exact"), 6.9 (row `headlines`), 6.21 (new), D-232 to D-239 (new), 10, 11. No `conflicts.md` entry affects the revision; K1761 stays as resolved (2.2). Code state: `main` at `4ccac3c` (holds `text-clean-format`: T11, T12, T13); `integration/frontier-research` at `ab46097` (holds `model-reply-strict` with X05 at `0ce4211` and `store-schema-constraints` with D63 at `52c36f4`; reviewed); `chain/frontier-research/store-features` at `7e9a3bb` (D56 at `1114b1f`, D57 at `20ad3c4`, D58 at `86b7ad8`, D59 at `7e9a3bb`; in review).

Revision 9 (2026-12-12, `decisions.md` "Revision 9"): closes the 16 lines of `.devteam/state/gaps/frontier-research.md` logged after revision 8 (steps Q23 with the landed E45, H37, H39, H55, S01, S02, G54). No behaviour of a built or landed source file changes (6.22). One landed test file is aligned with section 10: `crates/alpaca/tests/http_direct.rs` (D-244; step E46 in the new chain `alpaca-direct-test`). The value rule of `extract` is specified for code not yet written (Q-R14, D-240 to D-242; steps S02, S22, S05, S06, S07). Every other statement added for `parse_instant` of `crates/sources/src/extract.rs`, for `crates/strategy/src/registry.rs`, `crates/strategy/src/combo.rs` and `crates/data/src/view.rs` describes the code as built. Changed: 2.3, 5 (row E), 6.4 (the derives of `Extracted` and `Rejected`; `parse_instant`; `StoreView::load`; the new tables "`parse_instant`, exact", "`extract`, exact", "`StoreView` features, exact"), 6.5 (`params_canonical` of `TsmomCombo`; the refused ID), 6.22 (new), D-240 to D-248 (new), 8.4, 10, 11. No `conflicts.md` entry affects the revision: K1746 stays as resolved by Q4 (2.2); K1664 belongs to the later phase (section 12). Code state: `main` at `26130c4` (holds `alpaca-direct` with E45 at `8165c39` and `ops-direct` with Q23 at `d33bf44`); `chain/frontier-research/skeleton-sources` at `a8eb0f8` (S01; the locked test of S02 in its worktree, uncommitted), `strategy-registry` at `606ce3b` (H37 at `ca21eb5`, H38 at `746c29b`, H39 at `606ce3b`), `strategy-features-pins` at `09b9711` (H52 to H55; integrated at `b9ee03e`), `data-view` at `5b715d1` (G54).

Revision 10 (2026-12-13, `decisions.md` "Revision 10"): closes the 15 lines of `.devteam/state/gaps/frontier-research.md` logged after revision 9 (steps V30, S03, S04). No behaviour of a built or landed source file changes, and no test file of a committed step changes (6.23). Three questions are answered: the request key of `fetches` and `payloads` (Q-R15, D-249; as built by S04 for a request without a placeholder, and code not yet written for the steps S13, S16, S17), the body of a reply whose status is not 200 (Q-R16, D-250; as built), a store failure inside a tick (Q-R17, D-251; as built). Every other statement added for `crates/sources/src/transport.rs`, `crates/sources/src/tick.rs` and `crates/validate/tests/strategy_no_lookahead.rs` describes the code as built. One new test-only chain, `skeleton-sources-pins`, pins the transport and the tick as built (S24, S25; D-255). Changed: 2.3, 6.3 (the `request_key` columns), 6.4 (the derives of `Fetched`, `HttpTransport`, `Transports`, `SourceReport`; the new tables "`HttpTransport`, exact", "`tick`, exact", "Request key, exact"), 6.13 (`Secret`, `Host`, `Path`, `Transport`, `Store`), 6.23 (new), D-249 to D-255 (new), 8.1, 10, 11. No `conflicts.md` entry affects the revision: K1744 stays as resolved by Q4 (2.2). Code state: `main` at `675d90c`; `chain/frontier-research/skeleton-sources` at `26e0c6a` (S01 at `a8eb0f8`, S02 at `d117adf`, S03 at `0213297`, S23 at `483e56f`, S20 at `0e1a1b7`, S04 at `26e0c6a`); `validate-leak` at `9258a12` (V30; merged into `integration/frontier-research` at `339e660`).

Revision 11 (2026-12-13, `decisions.md` "Revision 11"): closes the 13 lines of `.devteam/state/gaps/frontier-research.md` logged after revision 10 (steps U01, U02, U03 of chain `skeleton-agent`, which is parked at U03). One built behaviour changes (6.24): `proposal::parse` and `from_json` judge "at most 4 decimal places" on the value read and hold normalised decimals (Q-R18, D-256; step U29 in chain `agent-proposal`, with a red phase). Three more questions are answered: `f64` for the prices and scores of the bundle (Q-R19, D-257; code not yet written); `not_json` for a missing `allocation` and for one that is not an object (Q-R20, D-258; as built); the `backfilled` flag of a headline row, read from its record (Q-R21, D-262; code not yet written). The bundle is specified for code not yet written: the field list of `BundleInputs` and its row types, the JSON shapes, the instants, the order (6.6; 6.9 "Bundle, exact"; D-261), and where `load_inputs` takes each field (6.9 "`BundleInputs`, filled"; D-263). Every other statement added for `crates/agent/src/agent_id.rs` and `crates/agent/src/proposal.rs` describes the code as built (6.6 "Agent ID, exact", D-260; 6.9 "Proposal, exact", D-259). Step U03 is re-cut by estimated size (D-264): U03 and the new U30 in `skeleton-agent`; U31, U32, U33 in the new chain `agent-bundle-sections`. One new test-only chain, `agent-format-pins`, pins the agent ID and the stored text of an allocation as built (U34, U35). Changed: 2.3, 6.6 (the derives and the field lists of the code block; `instant_text`; the new table "Agent ID, exact"; the instants of a tool result), 6.8 (row Bundle `headlines` of "Document readers, exact"), 6.9 (rows `previous_allocation`, `prices`, `backfilled`; the new tables "Bundle, exact", "`BundleInputs`, filled", "Proposal, exact"), 6.13 (`Proposal`), 6.24 (new), D-256 to D-264 (new), 8.1, 10, 11. No `conflicts.md` entry affects the revision. Code state: `main` at `bc5da85`; `integration/frontier-research` at `eb77935` (holds `skeleton-sources`); `chain/frontier-research/skeleton-agent` at `45123f7` (U01 at `ece3880`, U02 at `45123f7`; `crates/agent/src/bundle.rs` is the stub of W14); `rust_decimal` 1.43.0, `serde_json` 1.0.157, `chrono` 0.4.45 and `sha2` 0.11.1 of the chain's `Cargo.lock`.

Revision 12 (2026-12-13, `decisions.md` "Revision 12"): closes the 15 lines of `.devteam/state/gaps/frontier-research.md` logged after revision 11 (steps U03, U04, U05, U06 of chain `skeleton-agent`, which holds U01 to U06 and U30 committed). Three behaviours of the built `crates/agent/src/store_view.rs` change (6.25): the latest three `observation` records of an entity are chosen by `available_at`, then `published_at` with `None` first, then `id` (Q-R22, D-265; step U36, red phase); `MacroRow.series` is the cleaned entity (D-269; step U37, red phase); without a stored snapshot a configured instrument that `[[stocks]]` names has kind `stock` (D-269; the uncommitted step U14, R-828). Two more questions are answered: `prompt_sha256` is `sha256_hex(SYSTEM_PROMPT)` and covers nothing else (Q-R23, D-266; as built by U06); the unbounded record read of `load_inputs` is kept and measured at T3 (Q-R24, D-267; test-only step U38). Ratified as built: the initial messages and the system prompt (6.9 "Prompt, exact", D-268; pinned by the test-only step U39), the readings of `load_inputs` (6.9 "`BundleInputs`, filled", D-269; pinned by the test-only step U40), the rows that `propose` writes (6.9 "`propose`, as built by U06", D-270; no step). `data_block` takes the label as `BlockLabel`, as built by U04 after the review of the chain (6.6, D-268). No row of a committed step and no committed test file changes (D-271). Changed: 2.3, 6.6, 6.9, 6.13, 6.25 (new), D-265 to D-271 (new), 8.1, 8.3, 10, 11. Code state: `chain/frontier-research/skeleton-agent` at `0c7c183` (U03 at `7fda9ee`, U30 at `4686a41`, U04 at `db412d5`, U05 at `3e830c0`, U06 at `0c7c183`; `decisions.md` "Revision 12" names these steps by their hashes before the review fix-ups were squashed into them, and `store_view.rs`, `run.rs` and `prompts/system-v1.txt` are unchanged by the fix-ups); `main` at `19fc494`.

Revision 13 (2026-12-13, `decisions.md` "Revision 13"): closes the 22 lines of `.devteam/state/gaps/frontier-research.md` logged after revision 12 (steps U07 and U08 of chain `agent-toolbox`, step R79 of chain `skeleton-cli`), one plan defect, and one item recorded for the coordinator. Two behaviours of built code change (6.26): `parse_call` refuses a `features` call for a universe symbol that `[[stocks]]` does not name, through the new field `ToolLimits.stocks` (Q-R26, D-272; step U42 at the head of chain `agent-tools`, red phase); `trader ingest tick` refuses a set, empty `PT_SOURCE_URL_<NAME>` (D-277; step R106 at the head of chain `cli-ingest`, red phase). One more question is answered: `parse_call` keeps its two adjacent `&str` parameters under an ST-13 exception (Q-R25, D-274). The plan defect: `toolspec::definitions()` was built by no step; 6.6 "Tool definitions, exact" writes its eight entries, and step U41 builds it between U08 and U09 (D-273). Ratified as built: the refusal reasons of `parse_call`, their order and its readings (6.6 "Tool calls, exact", D-274; pinned by the test-only step U43); `execute` for `records` and `universe` (6.6 "`execute`, as built by U08", D-275; pinned by the test-only step U44); `trader ingest tick` except the empty override (6.10 "`trader ingest tick`, exact", D-276; pinned by the test-only step R105). `crates/agent/src/proposal.rs` is the second source file that holds an in-file unit test (D-279; 8.1). No row of a committed step changes, and no committed test file changes except one struct literal of `crates/agent/tests/toolspec.rs`, which step U42 extends by one line (D-278). Changed: 2.3, 6.4 (row Names loaded), 6.6, 6.10, 6.13, 6.26 (new), D-246, D-272 to D-279 (new), 8.1, 8.4, 10, 11. No `conflicts.md` entry affects the revision. Code state: `main` at `a28a011`; `integration/frontier-research` at `5a9dac7`; `chain/frontier-research/agent-toolbox` at `ac58777` (U07 at `77e591b`, U08 at `ac58777`); `chain/frontier-research/skeleton-cli` at `7408ac4` (R79); `chain/frontier-research/skeleton-agent` at `102455c` (U02 at `b459e3c`, with the fix-up `ce401a6` squashed into it; the tree differs from `0c7c183`, which revision 12 names, by the test module of `proposal.rs` and one test of `proposal_valid.rs`); `serde_json` 1.0.157 of the chains' `Cargo.lock`.

Revision 14 (2026-12-13, `decisions.md` "Revision 14"): closes the 14 lines of `.devteam/state/gaps/frontier-research.md` logged after revision 13 (step U09 of chain `agent-toolbox`, step R80 of chain `skeleton-cli`) and one plan defect. One behaviour of built code changes (6.27): `propose` ends a seed with status `error`, reason `tool_limit`, when the calls of a reply would take the count of the seed above `agent.max_tool_calls`, and runs none of them (Q-R27, D-281). The fix-up of U09 builds it in the reopened chain `agent-toolbox`, in place of the step that the answer placed at the head of `agent-loop` (`decisions.md` "Revision 14", last entry; recorded for the coordinator, no owner answer). The plan defect: the landed `crates/cli/tests/help_flags.rs` accepts 21 flags and `--session` is not among them; R80 lists the file and adds the flag (D-280, R-970), and section 10 holds the standing rule. Ratified as built: the tool turns of `propose` except the cap (6.9 "`propose`, tool turns", D-282; pinned by the test-only step U45). Specified for the uncommitted R80, as its work behaves: the order of the checks, the refusals, the four word groups and the exit codes of `trader agent propose` (6.10 "`trader agent propose`, exact", D-283; pinned by the test-only step R108); the two checks of a given session move from R-876 to R-859. Gap line 6 (a second `propose`) is stated in R-859 and proven by R107; gap line 7 was closed by replan 8. No row of a committed step changes (D-284). Changed: 2.3, 6.6, 6.9, 6.10, 6.11, 6.13, 6.27 (new), D-280 to D-284 (new), 8.1, 8.4, 10, 11.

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
| S147-D12, S147-D13, S147-F101, S147-F103, S147-F105, S147-F106 | `erc-v1` |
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
| S167 states no quantile rule for `kappa`, no tie rule for the label ranks, no order of the word list, no singularity tolerance, no refusal and no search tolerance | D-205, D-206: ratified as built (6.8 "`sestm_fit`, exact", "`sestm_score`, exact") |
| S5, S13, S132 and S134 state no rule for a close that is not finite or not positive | D-208, D-209, D-211 (6.8 "`non_finite`, exact") |
| S147-F106 prints an update that returns to `1/n` every second step on a diagonal covariance of unequal variances, and S147 defers the algorithm to a source outside the digest (K1561) | D-146 (revision 6; `decisions.md` Q-R11): the damped update as built, with the fixed points of S147-F105 |
| S132 states no order of the floating-point sums; S134 states no result for a zero denominator of S134-F04; S169 states no rule for a formation window the stored history does not cover, for a missing close, or for a spread that crosses the mean and the opposite band in one session | D-216 to D-220: ratified as built (6.8, the three "exact" tables of revision 6); the coverage rule is D-219 |
| S149 defines each operator in one line (S149-D17 to S149-D35) and states no result for a window of 0, a window longer than the series, a constant series, a value that is not finite, and no count of bars per formula | D-225 to D-227: ratified as built (6.8 "The alpha operators, `alpha_value` and `Alpha`, exact") |
| S163, S165 and S167 state no rule for a feature value that is not finite, for fewer than five ranked stocks, or for equal scores at the count N. S165-X04 and S165-X05 state the entry month and the holding period, and not which report counts when a newer one is released inside the trade month | D-228 to D-230: ratified as built (6.8 "`gpa-v1`, `lazy-prices-v1` and `sestm-v1`, exact"); the report read is D-224 (`decisions.md` Q-R12) |
| `cards/research-alpha-mining.md` holds S149-D17 to S149-D35, S149-C11, S149-I02 and S149-I06 in its "All items" list only, without their text | D-231: the card is not edited; R-815 quotes the definitions from `docs/reference/digest/sources/S149.md`, and the steps H49 to H51 cite that file under Refs |
| S1-R65 states that a correction is a new record with its own timestamps and names no key by which two derived values are one value. S65-X02 states the strict rule at the decision moment and no lower bound of a window. The digest states no rule for which of two sanitiser versions of one record a reader uses | D-234 (the key of migration 0007, the caller rule), D-232 (`available_from` inclusive, the cut strict), D-237 (the greatest `sanitizer_version` per record): 6.3 "Features, exact", "Scoped document read, exact"; 6.8 "Document readers, exact" |
| D-130 leaves the wire format to the mapping, and the digest states no rule for the value of a mapped field that is not a string, for a row that lacks a mapped field, or for a New York local time at a clock change (S65-X03 states the end of the day for a date alone and New York time for a time without a zone) | D-240 (`decisions.md` Q-R14), D-241, D-242: 6.4 "`extract`, exact"; D-243: 6.4 "`parse_instant`, exact", as built by S01 |
| S1-X13 ("store what you received, when you received it, and never overwrite it") states no rule for the body of a reply that failed, no key by which the requests of two days are one request, and no rule for a store failure inside a tick. D-130 states no check of a request by the transport and no name by which a missing key is reported | D-249 (`decisions.md` Q-R15), D-250 (Q-R16), D-251 (Q-R17): 6.4 "Request key, exact" and "`tick`, exact"; D-252: 6.4 "`HttpTransport`, exact", as built by S03 |
| The digest asks for a data interface restricted by date, instrument and field (S157-X09), for independent modules that can override the output of the model (S154-X27) and for an action contract (S9-X20). It states no byte format of an agent identity (D-128 names its components), no Rust field, JSON shape, instant form or tie order of an input bundle (6.9 names its keys), and for a proposed allocation no reading of "decimal places", no precedence among the refusal reasons and no stored text (D-157) | D-260: 6.6 "Agent ID, exact", as built by U01. D-256 (`decisions.md` Q-R18), D-258 (Q-R20), D-259: 6.9 "Proposal, exact", as built by U02 except the value rule. D-257 (Q-R19), D-261: 6.6 and 6.9 "Bundle, exact". D-262 (Q-R21), D-263: 6.9 "`BundleInputs`, filled" |
| The digest states the strict rule at the decision moment (S65-X02) and that a correction is a new record with its own timestamps (S1-R65). It states no order among records that share one `available_at`, no text of a system prompt, no frame of the data given to a model beyond the delimiter of D-158, and no content of the prompt hash of an agent identity (D-128 names the component) | D-265 (`decisions.md` Q-R22): 6.9 "`BundleInputs`, filled", row `macro_rows`. D-266 (Q-R23), D-268: 6.9 "Prompt, exact", as built by U04. D-267 (Q-R24): 8.3. D-269, D-270: 6.9, as built by U05 and U06 except the three changes of 6.25 |
| The digest asks for a data interface restricted by date, instrument and field (S157-X09), and D-156 names eight tools with limits. The digest states no text of a refusal, no order among the checks of a call, no reading of a JSON number, of a repeated key or of a `null`, and no text of a tool definition (D-131 defines the wire format, not its content). D-130 names the test hook of a source host, and no rule for the form of its name, for an empty value or for the place of its check | D-272 (`decisions.md` Q-R26), D-274 (Q-R25): 6.6 "Tool calls, exact", as built by U07 except the stock rule. D-273: 6.6 "Tool definitions, exact". D-275: 6.6 "`execute`, as built by U08". D-276, D-277: 6.10 "`trader ingest tick`, exact", as built by R79 except the empty override |
| D-156 states "at most `agent.max_tool_calls` per seed" and names no rule for a reply that asks for more calls than the limit has left, no status, reason or return value of a seed that ends at the limit, and no content of the messages that answer a tool reply (D-131 defines the wire format, not its use). D-125 names the decision session; no item states an order of the checks of `trader agent propose`, a text of a refusal or an exit code of an argument error. R-550 of `docs/design/paper-trader-fixes` lists the flags of the landed commands only | D-281 (`decisions.md` Q-R27), D-282: 6.9 "`propose`, tool turns", as built by U09 with its fix-up. D-283: 6.10 "`trader agent propose`, exact", for R80. D-280: 6.11 and section 10 |

## 3. Constraints

| Constraint | Source |
| --- | --- |
| Rust only; no Python; no ML runtime; no async runtime; SQLite only; no Parquet | S2-R02, S2-R05, S1-R57; `decisions.md` Q2, Q5; ST-37 |
| Alpaca paper only; whole shares; gross at most 1.0; the five stages and the first-order flow unchanged | S2-X03; `decisions.md` "Assumptions" |
| No source file of `pt-live`, `pt-gate`, `pt-risk`, `pt-portfolio`, `pt-engine`, `pt-vector`, `pt-shadow` or `pt-mock-alpaca` changes. Of `pt-ops` only `crates/ops/src/alert.rs` changes, by the one call `.proxy(None)` (revision 4) | D-126, D-194 |
| The run tick stays `trader run --if-due` every fifteen minutes; no daemon | `decisions.md` Q2 |
| With `[ingest] enabled = false` and `[agent] enabled = false` (the defaults) every landed command sends the same requests, writes the same rows and prints the same text as at `bb699fa` | `decisions.md` "Assumptions" |
| A config file without the new sections keeps its `config_hash` | D-137 |
| Model endpoint on loopback only; every HTTP client has a total timeout; every outbound host is in config | `decisions.md` Q5; ST-29, ST-35, ST-44 |
| Every HTTP client connects directly and follows no redirect: the proxy environment variables (`ALL_PROXY`, `HTTPS_PROXY`, `HTTP_PROXY`, their lower-case forms, `NO_PROXY`) are ignored by the Alpaca client, the webhook client, the model client and `HttpTransport`. A host that reaches the internet only through a proxy cannot run `trader` (revision 4) | `decisions.md` Q-R8; ST-47; D-194, D-195 |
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
| E | `pt-alpaca` | effectful | `is_loopback` made public (E42); from revision 2 it is a re-export of `pt_core::loopback::is_loopback` (E43); from revision 4 the agent of `HttpClient` follows no redirect (E44) and ignores the proxy variables (E45); revision 9: the proxy test of E45 is aligned with section 10 (E46), and no file under `src` changes | `crates/alpaca/src/{endpoints,http}.rs`, `crates/alpaca/Cargo.toml`, `crates/alpaca/tests/` |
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
| Z | Guardrails | effectful | Archtests of ST-33 to ST-35, ST-38 to ST-40, ST-44 to ST-46; `deny.toml` bans; mutation file list; the release profile of the scheduled timing job (revision 3, Z21); the direct-connection scan of ST-47 (revision 4, Z22) | `crates/archtest/tests/`, `deny.toml`, `.cargo/mutants.toml`, `.github/workflows/t3.yml` |
| F | `pt-mock-alpaca` | effectful (test double) | Revision 4: the 25 agent builders of its 24 test files gain `.proxy(None)`; a scan test pins it (F25). No file under `src` changes | `crates/mock-alpaca/tests/` |
| Q | `pt-ops` | effectful | Revision 4: the webhook agent ignores the proxy variables (Q23) | `crates/ops/src/alert.rs`, `crates/ops/tests/` |
| I, J, K, L, N, O, P | `pt-portfolio`, `pt-risk`, `pt-engine`, `pt-vector`, `pt-gate`, `pt-live`, `pt-shadow` | as landed | None | none |

Dependencies of the new crates (normal edges):

| Crate | Workspace crates | External crates |
| --- | --- | --- |
| `pt-sources` | `pt-core`, `pt-config`, `pt-store`, `pt-alpaca` | `ureq`, `serde_json`, `sha2`, `chrono`, `chrono-tz`, `csv`, `thiserror`; dev: `tiny_http`, `tempfile`, `pt-mock-alpaca` |
| `pt-text` | none | `thiserror` |
| `pt-model` | `pt-core` (`loopback::is_loopback` only; D-177) | `ureq`, `serde_json`, `rust_decimal`, `thiserror`; dev: `pt-mock-model` |
| `pt-mock-model` | none | `tiny_http`, `serde_json` |
| `pt-agent` | `pt-core`, `pt-calendar`, `pt-config`, `pt-store`, `pt-text`, `pt-strategy`, `pt-stats`, `pt-model`. Not `pt-data` (D-185) | `serde_json`, `sha2`, `rust_decimal`, `chrono`, `thiserror`; dev: `pt-mock-model`, `pt-data` (from step U21, under `[dev-dependencies]` only) |

Added edges of landed crates: `pt-alpaca` to `pt-core` (revision 2, E43); `pt-data` to `pt-text`, `pt-calendar`; `pt-store` to `sha2`, `serde_json`; `pt-validate` to `pt-agent`, `serde_json`; `pt-cli` to `pt-sources`, `pt-agent`, `pt-model`; `pt-calendar` to `chrono-tz`. Tested boundaries (`crates/archtest/tests/boundaries.rs`): `pt-text` depends on no workspace crate, so `crates/text/src/sestm.rs` holds a private copy of `average_ranks` (revision 5, D-204); `pt-agent` and `pt-model` cannot reach `pt-live` or `pt-gate`; `pt-strategy` keeps its landed rule; `pt-sources` cannot reach `pt-agent`, `pt-model`, `pt-strategy`.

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
| `sources[].host` | string | `""` | Required for `http`: the text `https://` (as written; `HTTPS://` is refused) followed by a non-empty host text that holds none of `/`, `?`, `#`, so a trailing slash is refused (as built by C22). From step C34 the host text also holds no `@`, no `\` and no white-space character (`char::is_whitespace`), so userinfo is refused (D-187). A port is unchecked text (`https://h.example:8443` parses). Forbidden for `alpaca` and `file` |
| `sources[].request` | string | none | Path and query for `http` and `alpaca`: starts with `/`. A file path for `file`: not empty. Placeholders: `{symbol}`, `{cik}`, `{series}`, `{from}`, `{to}`; any of the five may occur in any source, more than once; a `{` that does not open one of the five names closed by `}` is refused (D-182); a `}` with no open `{` before it is literal text (`/x?a}b` and `/x?{series}}` parse; D-192) |
| `sources[].for_each` | `"once"`, `"symbol"`, `"stock"`, `"series"`, `"record"` | `"once"` | `record` fetches one body per stored record of `sources[].of` that has none |
| `sources[].of` | string | `""` | Required for `for_each = "record"`: the name of another source of the file, earlier or later, not the source itself; its field `document_url` gives the request |
| `sources[].series` | list of strings | `[]` | Required non-empty for `for_each = "series"` |
| `sources[].format` | `"json_rows"`, `"json_columns"`, `"csv"`, `"document"` | none | |
| `sources[].record_kind` | `"observation"`, `"filing"`, `"fundamental"`, `"headline"`, `"event"`, `"document"` | none | `document` only with `format = "document"` |
| `sources[].rows` | string | `""` | JSON pointer (RFC 6901) to the row array (`json_rows`) or to the object of parallel arrays (`json_columns`): empty (the whole body) or starting with `/`, for every format |
| `sources[].fields` | table of string to string | `{}` | Normalised field name to JSON pointer relative to a row, or to a CSV column name. `external_id` and `published_at` are both required for every format except `document`; the error names `sources[<name>].fields.<field>`, `external_id` when both are missing |
| `sources[].min_interval_minutes` | integer | `60` | At least 15 |
| `sources[].max_requests_per_minute` | integer | `60` | At least 1 |
| `sources[].auth_header`, `sources[].secret` | string | `""` | Both or neither: the error names the missing one; `secret` names a key of `[sources]` in the secrets file |
| `sources[].lookback_days` | integer | `7` | Fills `{from}`; `{to}` is the tick's New York date |
| `stocks[].symbol`, `stocks[].cik`, `stocks[].sic` | string, string, integer | none | `symbol` must be in `[[universe]]`; unique symbols; `cik` 1 to 10 ASCII digits; `sic` 0 to 9999 |
| `model.endpoint` | string | `""` | Required (not empty) when `agent.enabled`. `parse` does not check the host: `ModelClient::new` refuses an endpoint that is not loopback (R-836, D-181) |
| `model.path` | string | `"/v1/chat/completions"` | Starts with `/`, so the empty text is refused |
| `model.name`, `model.weights_sha256` | string | `""` | Required when `agent.enabled`; the hash is 64 hex characters |
| `model.training_cutoff` | string `"YYYY-MM-DD"` | none | Required when `agent.enabled`; an unquoted TOML date or a text that is not a calendar date is `ConfigError::Parse` (D-169) |
| `model.temperature` | decimal | `0` | 0 to 2 |
| `model.seeds` | list of integers | `[1, 2, 3]` | 1 to 8 distinct values, each from 0 to 9223372036854775807; the first is the primary seed (D-169) |
| `model.max_tokens` | integer | `1024` | 1 to 8192 |
| `model.timeout_secs` | integer | `120` | 1 to 600 |
| `agent.enabled` | bool | `false` | |
| `agent.tools` | list of strings | `[]` | Each a registry ID (6.5). Checked only when `agent.enabled`: non-empty; no repeated ID; each ID 1 to 40 characters (`chars().count()`, so the empty ID is refused). No character-set rule and no registry lookup in `parse` (`["not-registered"]` and `["a b"]` parse) |
| `agent.max_tool_calls` | integer | `8` | 0 to 32; 0 is accepted |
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
pub fn load_source_secrets(env: &BTreeMap<String, String>) -> Result<BTreeMap<String, Secret>, ConfigError>;   // table [sources] of PT_SECRETS_FILE; no variable or no table gives an empty map (table "The secrets file" below)
```

The secrets file (D-197; as built by C29 at `88902cd`). `load_api_keys` is the landed function; `load_source_secrets` is new. Both read the file named by `PT_SECRETS_FILE` into one private struct with `#[serde(deny_unknown_fields)]`.

| Item | Rule |
| --- | --- |
| Top-level keys | `key_id` (string), `secret_key` (string), `sources` (table of string to string). Any other top-level key is refused by both loaders (`decisions.md` Q-R9); at `bb699fa` `load_api_keys` ignored it |
| Parse failure | A text that is not TOML, an unknown top-level key, a wrong type (`fred = 3` inside `[sources]`, `sources = 3`, `key_id = 3`) each return `ConfigError::Parse("secrets file is not valid")`, the text of the landed loader. The text never quotes the file |
| `PT_SECRETS_FILE` unset or empty | `load_source_secrets` returns an empty map and reads no file. `load_api_keys` without both environment keys returns `MissingCredentials` (landed) |
| File missing or unreadable | `ConfigError::Io`, from both loaders |
| File mode | A file that group or others can read or write (`mode & 0o077 != 0`) returns `InsecureSecretsFile`, from both loaders, before the file is read (landed rule of `load_api_keys`) |
| Keys a loader needs | `load_source_secrets` needs neither `key_id` nor `secret_key`: a file holding only `[sources]` loads. `load_api_keys` reads the file only when `APCA_API_KEY_ID` and `APCA_API_SECRET_KEY` are not both set and non-empty; it then needs both file keys: a missing one is `Parse("secrets file is not valid")`, an empty one `MissingCredentials` |
| No `[sources]` table | An empty map |
| `config/secrets.example.toml` | As built by C30: `key_id` and `secret_key` with placeholder values that start `YOUR_`; the `[sources]` table as the two comment lines `# [sources]` and `# example_source = "YOUR_SOURCE_API_KEY"` |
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
| Error text (D-182, D-192) | An `Invalid` of a `[[sources]]` rule holds `sources[<name>].<key>` with the name as written in the file (`sources[a].host`, `sources[A b].name`, `sources[].name`, `sources[a].of`, `sources[a].secret`, `sources[a].request`); a required field holds `sources[<name>].fields.<field>`. An `Invalid` of a `[[stocks]]` rule holds `stocks[<symbol>].<key>` with the symbol as written and the key `symbol` (not in the universe, or repeated), `cik` or `sic`. The other sections hold `ingest.<key>`, `model.<key>`, `agent.<key>`, `tools.<key>`. The words after the key are not an interface. No `Invalid` text of a `host` rule holds the host value |
| Order inside one entry | Not specified: when one `[[sources]]` entry or one `[[stocks]]` entry breaks two rules, either key may be named. Entries are checked in file order; between entries and between sections the order above holds |
| Order inside `[model]` | The ranges (`path`, `temperature`, `seeds`, `max_tokens`, `timeout_secs`) are checked in every config; the required keys (`endpoint`, `name`, `weights_sha256`, `training_cutoff`) only when `agent.enabled`, after the ranges (as built by C25) |
| Order inside `[agent]` | The six ranges are checked in every config, enabled or not, in the order of the key table: `max_tool_calls`, `max_bundle_bytes`, `max_text_chars`, `price_sessions`, `signoff_min_sessions`, `signoff_max_invalid_fraction`. Then, only when `agent.enabled`, the three `tools` rules. A disabled config with a repeated, empty or 41-character tool ID parses (as built by C26; D-192) |
| `[tools]` | The thirteen ranges of the key table are checked in every config, `agent.enabled` or not, as the ranges of `[model]` and `[agent]` are (as built and tested by C27: every case of `crates/config/tests/validate_tools.rs` is a config with the agent disabled; D-202) |
| Negative integers | Every integer key is unsigned: a negative value is `Parse`, not `Invalid` (`max_tool_calls = -1`, `sic = -1`) |
| Edits of `config.rs` | C22 adds one line, C25 adds one line; C23, C24, C26, C27, C32, C34 change no line of `config.rs` |
| Chain order | `config-agent` is after `config-sources`: the two call lines are adjacent lines of one function |

`config_hash`: the canonical text gains one line per new key whose value differs from its default, after the landed lines, in the order of the table above; `sources[]` and `stocks[]` contribute lines in file order only when the list is non-empty (D-137). As built by C28:

| Item | Rule |
| --- | --- |
| Tables with defaults | `[ingest]`, `[model]`, `[agent]`, `[tools]`: one line per key off its default. A key written out with its default value adds no line. Decimals compare by value (`temperature = 0.0`, `sestm_kappa_quantile = 0.9`, `bocpd_b = 0.00010` add no line) |
| Lists without a default entry | `[[sources]]` and `[[stocks]]` have no table form and no default entry: an empty list writes nothing; a non-empty list writes its length and every field of every entry in file order, a field at its default included (`lookback_days = 7` written or omitted gives one hash) |
| `sources[].fields` | Its length, then its entries in key order: two files that list the same fields in another order give one hash |
| `model.training_cutoff` | No default value: a line only when set |
| `model.seeds`, `agent.tools` | One line each when the list differs from its default; element order counts (`seeds = [3, 2, 1]` differs from `[1, 2, 3]`) |
| Observable | The hash only. The canonical text is private to `hash.rs`; its line format is not an interface |

### 6.3 `pt-store`

Migration `0007_pit.sql`: tables `payloads`, `fetches`, `records`, `documents`, `features`, `universe_snapshots`, `text_models`. Migration `0008_agent.sql`: tables `bundles`, `model_calls`, `proposals`. All `STRICT`, each with a no-update and a no-delete trigger (ST-33). Instants are RFC 3339 UTC with `Z` (ST-03), written as stated under "Stored instants" below.

| Table | Columns | Key |
| --- | --- | --- |
| `payloads` | `sha256`, `source`, `request_key` (revision 10, D-249: the request key of 6.4 "Request key, exact", of the first fetch that received the body), `received_at`, `body` BLOB | `sha256` |
| `fetches` | `id`, `source`, `request_key` (revision 10, D-249: the request key of 6.4 "Request key, exact"), `started_at`, `status` INTEGER (0 for a transport failure), `sha256` NULL, `error` NULL (revision 10, D-253: the texts of 6.4 "`tick`, exact") | `id` |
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
// `Result<T>` in this block is `Result<T, StoreError>`. Derives as built by D51 and D65 (D-199): NewPayload, FetchLog, NewRecord, RecordRow, RecordQuery: Debug, Clone, PartialEq, Eq; PutStats: Debug, Clone, Copy, PartialEq, Eq. The types of D56 to D59 and of D72: below `RecordQuery`
pub struct NewPayload<'a> { pub sha256: &'a str, pub source: &'a str, pub request_key: &'a str, pub received_at: DateTime<Utc>, pub body: &'a [u8] }
pub struct FetchLog<'a> { pub source: &'a str, pub request_key: &'a str, pub started_at: DateTime<Utc>, pub status: u16, pub sha256: Option<&'a str>, pub error: Option<&'a str> }
pub struct NewRecord { pub source: String, pub kind: RecordKind, pub external_id: String, pub entity: String, pub published_at: Option<DateTime<Utc>>, pub received_at: DateTime<Utc>, pub payload_sha256: String, pub fields: BTreeMap<String, String> }
pub struct RecordRow { pub id: i64, pub source: String, pub kind: RecordKind, pub external_id: String, pub entity: String, pub published_at: Option<DateTime<Utc>>, pub received_at: DateTime<Utc>, pub available_at: DateTime<Utc>, pub backfilled: bool, pub payload_sha256: String, pub content_sha256: String, pub fields_json: String }   // as built by D65
pub struct PutStats { pub inserted: usize, pub duplicates: usize }
pub struct RecordQuery<'a> { pub kind: RecordKind, pub entity: Option<&'a str>, pub cut: DateTime<Utc>, pub available_from: Option<DateTime<Utc>>, pub limit: u32 }
// As built by D56 to D59 at `7e9a3bb` (revision 8; D-233 to D-236): one `pub` field per column, named as the column, in column order (D-191); a row struct has `id: i64` first.
// Derives: NewDocument, DocumentRow, DocumentQuery, UniverseMember, NewTextModel, TextModelRow: Debug, Clone, PartialEq, Eq. NewFeature, FeatureRow: Debug, Clone, PartialEq (`value` is `f64`).
pub struct NewDocument<'a> { pub record_id: i64, pub sanitizer_version: u32, pub text: &'a str, pub text_sha256: &'a str, pub truncated: bool, pub duplicate_of: Option<i64>, pub stale: Option<bool>, pub available_at: DateTime<Utc>, pub computed_at: DateTime<Utc> }
pub struct DocumentRow { pub id: i64, pub record_id: i64, pub sanitizer_version: u32, pub text: String, pub text_sha256: String, pub truncated: bool, pub duplicate_of: Option<i64>, pub stale: Option<bool>, pub available_at: DateTime<Utc>, pub computed_at: DateTime<Utc> }
pub struct DocumentQuery { pub cut: DateTime<Utc>, pub known_by: Option<DateTime<Utc>> }
pub struct NewFeature<'a> { pub entity: &'a str, pub name: &'a str, pub version: u32, pub period: &'a str, pub value: f64, pub available_at: DateTime<Utc>, pub computed_at: DateTime<Utc>, pub inputs_sha256: &'a str }
pub struct FeatureRow { pub id: i64, pub entity: String, pub name: String, pub version: u32, pub period: String, pub value: f64, pub available_at: DateTime<Utc>, pub computed_at: DateTime<Utc>, pub inputs_sha256: String }
pub struct UniverseMember { pub symbol: String, pub kind: String, pub tradable: bool }   // the columns of `universe_snapshots` without `date`; `kind` is the text `etf` or `stock`
pub struct NewTextModel<'a> { pub name: &'a str, pub version: u32, pub fitted_through: NaiveDate, pub params_json: &'a str, pub body_json: &'a str, pub n_articles: u32, pub created_at: DateTime<Utc> }
pub struct TextModelRow { pub id: i64, pub name: String, pub version: u32, pub fitted_through: NaiveDate, pub params_json: String, pub body_json: String, pub n_articles: u32, pub created_at: DateTime<Utc> }
// Step D72 (revision 8; D-232, decisions.md Q-R13). Both derive Debug, Clone, PartialEq, Eq.
pub struct DocumentScope<'a> { pub kind: RecordKind, pub entity: Option<&'a str>, pub available_from: Option<DateTime<Utc>>, pub cut: DateTime<Utc>, pub known_by: Option<DateTime<Utc>> }   // available_from inclusive, cut strict
pub struct ScopedDocument { pub document: DocumentRow, pub entity: String, pub external_id: String, pub fields_json: String }   // entity, external_id, fields_json: those of the document's record
impl Store {
    pub fn put_payload(&self, p: &NewPayload) -> Result<bool>;                 // false when the hash is stored already
    pub fn log_fetch(&self, f: &FetchLog) -> Result<i64>;
    pub fn last_fetch_ok(&self, source: &str, request_key: &str) -> Result<Option<DateTime<Utc>>>;   // latest status 200; ST-13 exception of standards.md 5.2, as is features_known below
    pub fn payload(&self, sha256: &str) -> Result<Option<Vec<u8>>>;
    pub fn put_records(&self, rows: &[NewRecord]) -> Result<PutStats>;         // one transaction
    pub fn records_before(&self, q: &RecordQuery) -> Result<Vec<RecordRow>>;   // available_at < cut; ordered by available_at, id
    pub fn records_without_document(&self, sanitizer_version: u32) -> Result<Vec<RecordRow>>;   // records of every kind; ordered by id
    pub fn put_document(&self, d: &NewDocument) -> Result<bool>;               // false, and the stored row kept, when (record_id, sanitizer_version) is stored
    pub fn documents_before(&self, q: &DocumentQuery) -> Result<Vec<DocumentRow>>;   // available_at < cut and computed_at <= known_by; every kind, entity, version and duplicate; ordered by available_at, id
    pub fn documents_of(&self, q: &DocumentScope) -> Result<Vec<ScopedDocument>>;   // step D72: the documents of the records of one kind with available_at in [available_from, cut); ordered by available_at, id
    pub fn put_features(&self, rows: &[NewFeature]) -> Result<PutStats>;       // one transaction; a value that is not finite refuses the batch
    pub fn features_known(&self, entity: &str, name: &str, known_by: Option<DateTime<Utc>>) -> Result<Vec<FeatureRow>>;   // every version; ordered by available_at, id
    pub fn put_universe_snapshot(&self, date: NaiveDate, rows: &[UniverseMember]) -> Result<usize>;   // one transaction; rows of a stored date are not replaced: 0
    pub fn universe_on(&self, date: NaiveDate) -> Result<Vec<UniverseMember>>;   // ordered by symbol
    pub fn first_universe_date(&self) -> Result<Option<NaiveDate>>;
    pub fn put_text_model(&self, m: &NewTextModel) -> Result<bool>;
    pub fn text_model_before(&self, name: &str, session: NaiveDate, known_by: Option<DateTime<Utc>>) -> Result<Option<TextModelRow>>;   // greatest fitted_through < session, then the highest version
}
// crates/store/src/agent.rs
#[derive(Debug, Clone, PartialEq, Eq)]                                          // as built by D53
pub struct NewBundle<'a> { pub sha256: &'a str, pub agent_id: &'a str, pub session: NaiveDate, pub cut_at: DateTime<Utc>, pub created_at: DateTime<Utc>, pub version: u32, pub body: &'a [u8] }
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BundleRow { pub sha256: String, pub agent_id: String, pub session: NaiveDate, pub cut_at: DateTime<Utc>, pub created_at: DateTime<Utc>, pub version: u32, pub body: Vec<u8> }
impl Store {
    pub fn put_bundle(&self, b: &NewBundle) -> Result<bool>;                   // false, and nothing changed, when the hash is stored already
    pub fn bundles(&self, agent_id: Option<&str>) -> Result<Vec<BundleRow>>;   // None: every agent; ordered by session, then sha256, in both cases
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

`Store::execute_raw` runs one statement that returns no row and gives the count of changed rows; a statement that returns a row is an error. A test reads a row with its own `rusqlite` connection or through a repository function. Revision 8 (as built by D63 at `52c36f4`; D-238): `Store` has no row-count function. A test that holds only the `Store` counts the rows of a table through `execute_raw`: `CREATE TEMP TABLE IF NOT EXISTS row_probe (x INTEGER)`, `DELETE FROM temp.row_probe`, then `INSERT INTO temp.row_probe SELECT 1 FROM <table>`, whose result is the row count. The temporary table is outside the append-only triggers.

Repository types of `agent.rs` (D-191). `NewBundle` and `BundleRow` are as built by D53. `NewModelCall<'a>`, `ModelCallRow`, `NewProposal<'a>` and `ProposalRow` follow the same rule:

| Item | Rule |
| --- | --- |
| Fields | One `pub` field per column of the table above, named as the column, in column order. A `New*` struct has no `id`; a row struct has `id: i64` first |
| Text columns | `&'a str` in a `New*<'a>` struct, `String` in a row struct; a column marked NULL is `Option<&'a str>` and `Option<String>`. `status` is text holding one of the listed values; any other value is refused by the `CHECK` of the table and returned as a `StoreError`. For `put_proposal` that error is `StoreError::Sql` and no row is stored; the message text is not an interface (as built by D54; D-200) |
| Signatures (as built by D54; D-200) | `put_proposal(&self, p: &NewProposal) -> Result<bool, StoreError>`; `proposals(&self, agent_id: &str) -> Result<Vec<ProposalRow>, StoreError>`. `NewProposal<'a>`: `agent_id: &'a str`, `session: NaiveDate`, `seed: i64`, `bundle_sha256: &'a str`, `status: &'a str`, `reason: Option<&'a str>`, `allocation_json: Option<&'a str>`, `allocatable_json: &'a str`, `created_at: DateTime<Utc>`. `ProposalRow`: `id: i64` first, then the same fields as owned values |
| Other columns | `session`: `NaiveDate` (stored `YYYY-MM-DD`). `cut_at`, `created_at`: `DateTime<Utc>`. `seed`: `i64`. `version`, `turn`, `prompt_tokens`, `completion_tokens`: `u32`. `latency_ms`: `u64`. `body`: `&'a [u8]` and `Vec<u8>` |
| Narrowing | An integer is stored as `INTEGER` (`i64`). A value to store that exceeds `i64::MAX` (`latency_ms`) is `StoreError::Invalid`. A stored value outside the field's type is `StoreError::Codec`: a `bundles.version` of -1 or 4294967296, written by another connection, makes `bundles` return `Codec` for a query that reads the row |
| Derives | `Debug, Clone, PartialEq, Eq` on the six types |
| Order of `bundles` | `session`, then `sha256`, for `None` and for `Some(agent)` |

Stored instants (D-191). Every instant written by `crates/store/src/agent.rs` and by `crates/store/src/pit.rs` is the text of `to_rfc3339_opts(SecondsFormat::Nanos, true)`: `Z` suffix and exactly nine fractional digits (`2024-03-01T21:00:00.000000000Z`), through the one private helper of its module (ST-03), as `market.rs` writes them. Every instant bound to a comparison in those two modules (`cut`, `available_from`, `known_by`, a `started_at`) is written by the same helper, so text order equals time order to the nanosecond (ST-36). A read gives back the instant written, sub-second part included. `ops.rs` (whole seconds) and `trading.rs` are unchanged.

```rust
// crates/store/src/pit.rs, declared by the step that adds NewRecord (D-170)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecordKind { Observation, Filing, Fundamental, Headline, Event, Document }
impl RecordKind { pub fn as_str(self) -> &'static str;   pub fn parse(text: &str) -> Option<RecordKind>; }   // "observation", "filing", "fundamental", "headline", "event", "document"
```

`RecordKind` in `NewRecord`, `RecordRow`, `RecordQuery` and in `pt_agent::toolspec::ToolCall::Records` is `pt_store::pit::RecordKind`. `pt-store` does not depend on `pt-config`; `pt_sources::extract` maps `pt_config::sources::RecordKind` to it, variant by variant, in a private function.

`records.kind` text is the lower-case `RecordKind` name. Records, exact (D-198, D-199). Every row but "`backfilled`" is as built by D65 to D68 at `56bf3da`; step D69 adds the status rule of that row.

| Item | Rule |
| --- | --- |
| `available_at` | The later of `published_at` and `received_at`; a NULL `published_at` gives `received_at` |
| `backfilled` (`decisions.md` Q-R10) | 1 when `published_at` is strictly before the smallest `started_at` among the rows of `fetches` with the record's `source` and `status = 200`, compared to the nanosecond. 0 when `published_at` is NULL, when it equals or follows that instant, and when the source has no status-200 row. "First" is the smallest `started_at`, not the lowest `id`. The rows are read inside the transaction of the put. As built by D66 the rows of every status count (`SELECT MIN(started_at) FROM fetches WHERE source = ?1`) |
| Canonical JSON of `fields` | `fields_json` is `serde_json::to_string` of the `BTreeMap<String, String>`: keys in byte order, no white space, JSON escapes; no field gives `{}`. `content_sha256` is the lower-case hex SHA-256 of that text (`{}` gives `44136fa355b3678a1146ad16f7e8649e94fb4fc21fe77e8310c060f61caaff8a`). The key order and white space rule of the bundle text (6.9) |
| Refused batch | A row whose `external_id` is the empty text (`is_empty`, no trim) makes `put_records` return `StoreError::Invalid` and store no row of the batch. The message text is not an interface |
| Accepted | A white-space-only `external_id`; an empty `source`; an empty `entity` |
| Duplicate | A row equal to a stored row, or to an earlier row of the same batch, in `source`, `kind`, `external_id` and `content_sha256` is not stored and counts in `duplicates`: the batch `[1a, 1a, 2b]` gives `inserted 2, duplicates 1` |
| Order of `records_before` | `available_at`, then `id`: rows of one `available_at` are in `id` order, and `limit` keeps the latest rows in that order |
| Decoding | A stored `kind` text outside the six, or a stored instant that is not RFC 3339, makes the read return `StoreError::Codec` |

Documents, exact (revision 8; D-233: as built by D56 at `1114b1f`).

| Item | Rule |
| --- | --- |
| `put_document` | One row per (`record_id`, `sanitizer_version`): a second put of that pair returns `false` and keeps the stored row, whatever its other fields hold. Two versions of one record are two rows |
| Columns the caller supplies | The store computes and checks neither `text_sha256` nor `available_at`: any text is stored as the hash, and an `available_at` that differs from the record's is stored as given. `derive` supplies the hash of the text and the `available_at` of the record (R-726, R-727) |
| Refused | A `record_id` that names no record, or a `duplicate_of` that names no document: `StoreError::Sql` from the foreign key ("Constraints" above); no row is stored; the message text is not an interface |
| `records_without_document(v)` | The records of every kind that have no document of version `v`, ordered by `id`. A document of another version does not count |
| `documents_before` | The rows with `available_at < cut` and, when `known_by` is set, `computed_at <= known_by`: of every record kind, every entity and every `sanitizer_version`, duplicates included; ordered by `available_at`, then `id`. It stays as built; no reader of 6.8 calls it (D-232) |
| Decoding | A stored `sanitizer_version` outside `u32`, or a stored instant that is not RFC 3339: `StoreError::Codec` |

Features, exact (revision 8; D-234: as built by D57 at `20ad3c4`).

| Item | Rule |
| --- | --- |
| Refused batch | A row whose `value` is NaN or an infinity makes `put_features` return `StoreError::Invalid` and store no row of the batch; the check runs before the first insert, and rows stored by an earlier call stay. The message text is not an interface (precedent `put_records`, D-199) |
| Exact duplicate | A row equal to a stored row, or to an earlier row of the same batch, in `entity`, `name`, `version`, `period` and `inputs_sha256`: the UNIQUE key of migration 0007. It is not stored and counts in `duplicates`, also when its `value`, `available_at` or `computed_at` differs: the stored row, or the earlier row of the batch, is kept. The batch `[a, a', b]`, `a'` being `a` with another value, gives `inserted 2, duplicates 1` and stores the value of `a` |
| Caller rule (S1-R65) | A corrected value is written with another `inputs_sha256` (changed inputs) or another `version` (changed rule) and is then a new row with its own timestamps. A caller computes `inputs_sha256` from the inputs of the value, so that a changed input gives another text (R-728: a restated `revenue` adds a row) |
| Accepted | Zero and negative values; the empty batch, which returns `inserted 0, duplicates 0` |
| `features_known` | The rows of `entity` and `name`, of every `version` and every `period`, with `computed_at <= known_by` when it is set; ordered by `available_at`, then `id`. It applies no cut: the caller compares `available_at` (6.1 `HistoryView::feature`) |
| Decoding | A stored `version` outside `u32`, or a stored instant that is not RFC 3339: `StoreError::Codec` |

Universe snapshots, exact (revision 8; D-235: as built by D58 at `86b7ad8`).

| Item | Rule |
| --- | --- |
| `UniverseMember.kind` | The text `etf` or `stock`, as `NewProposal.status` is text (D-200); no enum (`standards.md` section 4 row 31) |
| A stored date | A date that holds one or more rows is not written again: the call returns 0 and keeps its rows, whatever `rows` holds |
| Empty `rows` | Returns 0 and stores nothing. The date stays unstored: `universe_on(date)` is empty, `first_universe_date()` does not name it, and a later put for the date stores its rows |
| Refused batch | A symbol that occurs twice in `rows` (the primary key), or a `kind` other than `etf` and `stock` (the `CHECK`; `ETF` and the empty text are refused): `StoreError::Sql`, and no row of the batch is stored, the rows before the refused one included. The date stays unstored. The message text is not an interface |
| `universe_on` | The rows of the date ordered by `symbol` in byte order; empty for a date that is not stored |
| `first_universe_date` | The least stored date; `None` on a store without a snapshot |

Text models, exact (revision 8; D-236: as built by D59 at `7e9a3bb`).

| Item | Rule |
| --- | --- |
| `put_text_model` | One row per (`name`, `version`, `fitted_through`): a second put of that triple returns `false` and keeps the stored row |
| `text_model_before(name, session, known_by)` | Among the rows of `name` with `fitted_through < session` and, when `known_by` is set, `created_at <= known_by`: the row of the greatest `fitted_through`, and among the rows of that date the one of the highest `version`. A greater `fitted_through` wins over a higher `version`. The triple is unique, so no further tie exists. `None` when no row passes |
| `known_by` | Compared to the nanosecond ("Stored instants"): a model created half a second after `known_by` is not returned |
| `params_json`, `body_json` | Stored and returned as given; the store parses neither |
| Decoding | A stored `version` or `n_articles` outside `u32`, a stored `fitted_through` that is not `YYYY-MM-DD`, or a stored instant that is not RFC 3339: `StoreError::Codec` |

Scoped document read, exact (revision 8; D-232, `decisions.md` Q-R13; step D72 writes it, so this table specifies code not yet built).

| Item | Rule |
| --- | --- |
| Statement | One `SELECT` over `documents` joined to `records` on `documents.record_id = records.id`. Every filter and the order are in that statement, as in `records_before`; every value is bound as a parameter |
| `kind` | `records.kind` equals `kind.as_str()`. Each of the six kinds is accepted; a kind whose records hold no document gives no row |
| `entity` | `None`: every entity. `Some(e)`: `records.entity` equals `e`, exactly and case-sensitively; `Some("")` selects the records of the empty entity |
| Window | On `documents.available_at`, not on the record's: `available_at < cut`, strict (ST-36), and, when `available_from` is set, `available_at >= available_from`, inclusive (`standards.md` section 4 row 32). An `available_from` at or after `cut` gives no row and no error |
| `known_by` | `None`: no limit. `Some(k)`: `documents.computed_at <= k` |
| Rows | Every `sanitizer_version` and every duplicate that passes the filters; the reader chooses (6.8 "Document readers, exact"). `document` equals the `DocumentRow` that `documents_before` returns for the same `id`; `entity`, `external_id` and `fields_json` are those of its record |
| Order | `documents.available_at`, then `documents.id` |
| Limit | None: a reader bounds the read by its window |
| Instants | `available_from`, `cut` and `known_by` are bound through the instant helper of `pit.rs` ("Stored instants"), so each bound holds to the nanosecond |
| Errors | `StoreError::Codec` as in `documents_before`; no other refusal |
| Unchanged | `documents_before`, `DocumentQuery`, `DocumentRow` and every test of `crates/store/tests/pit_documents.rs` |

### 6.4 `pt-sources`, `pt-text`, `pt-data`

```rust
// crates/sources/src/error.rs, written whole by step W14 (variants and message texts: section 6.13):
// SourcesError { Template(String), Shape(String), TooLarge, Secret(String), Host(String), Path(String), UnknownSource(String), Status(u16), Transport(String), Store(String) }
// crates/text/src/error.rs, written whole by step W14: TextError { TooFewArticles, Singular, NonFinite }
// crates/sources/src/template.rs (pure)
pub fn expand(template: &str, vars: &BTreeMap<String, String>) -> Result<String>;     // percent-encodes each value; an unknown or unclosed placeholder is an error; a `}` with no open `{` before it is copied as written, as `parse` accepts it (6.2)
// crates/sources/src/extract.rs (pure)
#[derive(Debug, Clone, PartialEq, Eq)] pub struct Extracted { pub rows: Vec<NewRecord>, pub rejected: Vec<Rejected> }
#[derive(Debug, Clone, PartialEq, Eq)] pub struct Rejected { pub index: usize, pub reason: String }   // revision 9 (D-241): `index` the zero-based position of the row; `reason` a mapped field name, or `columns` (csv)
pub fn extract(spec: &SourceCfg, entity: &str, body: &[u8], payload_sha256: &str, received_at: DateTime<Utc>) -> Result<Extracted>;   // rules: "`extract`, exact" below
pub fn parse_instant(text: &str) -> Option<DateTime<Utc>>;                               // D-132, D-243; as built by S01: "`parse_instant`, exact" below
pub fn shape(body: &[u8]) -> Result<String>;                                              // keys and JSON types, no values
// crates/sources/src/transport.rs
#[derive(Debug, Clone, PartialEq, Eq)] pub struct Fetched { pub status: u16, pub body: Vec<u8> }   // revision 10 (D-252): derives as built by S03
pub trait Transport { fn get(&self, source: &SourceCfg, request: &str) -> Result<Fetched>; }
pub struct HttpTransport;   pub struct AlpacaTransport<'a>;   pub struct FileTransport;   // revision 10 (D-252): HttpTransport derives Debug, its keys printed as ***; rules: "`HttpTransport`, exact" below
impl HttpTransport {
    pub fn new(cfg: &IngestCfg, secrets: BTreeMap<String, Secret>, sleeper: Arc<dyn Sleeper>) -> Result<Self>;
    /// `base_urls` maps a source name to a URL used in place of `sources[].host`; each must pass `is_loopback`, else `SourcesError::Host`.
    pub fn with_base_urls(cfg: &IngestCfg, secrets: BTreeMap<String, Secret>, sleeper: Arc<dyn Sleeper>, base_urls: BTreeMap<String, String>) -> Result<Self>;
}
impl<'a> AlpacaTransport<'a> { pub fn new(http: &'a HttpClient) -> Self; }
impl FileTransport { pub fn new(root: PathBuf) -> Self; }
// crates/sources/src/tick.rs
#[derive(Clone, Copy)] pub struct Transports<'a> { pub http: Option<&'a dyn Transport>, pub alpaca: Option<&'a dyn Transport>, pub file: Option<&'a dyn Transport> }   // a source whose transport is None is logged as a fetch with status 0 and counted in `errors`; revision 10 (D-253): it is not counted in `fetched`; Debug prints which kinds are present
#[derive(Debug, Clone, PartialEq, Eq)] pub struct SourceReport { pub name: String, pub fetched: u32, pub not_due: u32, pub payloads_new: u32, pub records_new: u32, pub duplicates: u32, pub rejected: u32, pub errors: u32 }   // revision 10 (D-253): derives as built by S04
pub fn tick(store: &Store, cfg: &Config, transports: &Transports, clock: &dyn Clock) -> Result<Vec<SourceReport>>;   // rules: "`tick`, exact" and "Request key, exact" below
pub fn probe(cfg: &Config, transports: &Transports, source: &str, clock: &dyn Clock) -> Result<String>;   // the `shape` of the source's first request; stores nothing

// crates/text (pure). No item is re-exported from the crate root: the path is pt_text::<module>::<item>,
// modules normalize, markup, tokens, tf, novelty, sestm, error.
pub const SANITIZER_VERSION: u32 = 1;                                     // normalize.rs (step T11); stays 1 in revision 1 (D-167)
#[derive(Debug, Clone, PartialEq, Eq)] pub struct Cleaned { pub text: String, pub truncated: bool }   // normalize.rs
pub fn clean(raw: &[u8], max_chars: usize) -> Cleaned;                    // normalize.rs; Cleaned { text: String, truncated: bool }
pub fn strip_markup(html: &str) -> String;                                // markup.rs; total, no error; rules: 6.8 "Filing sanitiser"
pub fn words(text: &str) -> Vec<String>;                                  // tokens.rs
pub fn content_words(text: &str) -> Vec<String>;                          // tokens.rs: `words` without STOP_WORDS
pub type TermCounts = BTreeMap<String, u32>;
pub fn term_counts(words: &[String]) -> TermCounts;                       // tf.rs
pub fn cosine(a: &TermCounts, b: &TermCounts) -> Option<f64>;             // tf.rs; None when either is empty
pub fn novelty(doc: &TermCounts, prior: &[TermCounts]) -> f64;            // novelty.rs; a pair whose cosine is None is skipped
#[derive(Debug, Clone, PartialEq)] pub struct SestmParams { pub words_per_side: usize, pub kappa_quantile: f64, pub lambda: f64 }   // sestm.rs, as built by T08; sestm_fit does not read `lambda`
#[derive(Debug, Clone, PartialEq)] pub struct SestmModel { pub words: Vec<String>, pub o_plus: Vec<f64>, pub o_minus: Vec<f64> }   // `words` in ascending byte order; o_plus[j], o_minus[j] belong to words[j]
pub fn sestm_fit(articles: &[(TermCounts, f64)], p: &SestmParams) -> Result<SestmModel>;   // sestm.rs; error type TextError; rules, refusals and their order: 6.8 "`sestm_fit`, exact"
pub fn sestm_score(model: &SestmModel, doc: &TermCounts, lambda: f64) -> Option<f64>;      // None exactly when no model word occurs in `doc` with a count above 0; 6.8 "`sestm_score`, exact"
// sestm.rs, private (revision 5): `average_ranks` with the rule of 6.5 (D-204); the matrix O before clipping (D-207). Neither is an interface.

// crates/data
pub struct DeriveReport { pub documents: usize, pub duplicates: usize, pub features: usize, pub skipped: usize }
pub fn derive(store: &Store, cfg: &Config, now: DateTime<Utc>) -> Result<DeriveReport>;            // derive.rs
pub fn fit_sestm_if_due(store: &Store, cfg: &Config, session: NaiveDate, now: DateTime<Utc>) -> Result<bool>;   // sestm_fit.rs
pub fn snapshot_universe(store: &Store, cfg: &Config, date: NaiveDate) -> Result<usize>;           // snapshot.rs
// crates/data/src/view.rs: StoreView::load keeps its signature; it also loads adjusted OHLCV and, for each symbol, every feature row with computed_at <= asof (all rows when asof is None); revision 9 (D-246, as built by G54): the rows of the three feature names below, of every version: "`StoreView` features, exact"
```

The agent of `HttpTransport` (ST-29, ST-47; D-194, D-195): `timeout_global(Some(<ingest.timeout_secs>))`, `.proxy(None)`, `.max_redirects(0)`, `http_status_as_error(false)`. A 3xx reply is returned as `Fetched { status, body }` like any other status; one request is sent and the `location` host receives nothing, so a source key in `auth_header` never follows a redirect. `tick` logs it as a fetch with that status and counts it in `errors`, as it does a 500 (R-784). `AlpacaTransport` sends through `HttpClient` and inherits its rules (6.11).
Feature names and versions: `gpa` 1, `sim_cosine` 1, `sestm_score` 1. Section 6.8 defines them.

`parse_instant`, exact (revision 9; D-132, D-243; as built by S01 at `a8eb0f8`). Every reading is late, never early (S65-X03).

| Item | Rule |
| --- | --- |
| Return type | `Option<DateTime<Utc>>`; `None` is "no instant". A test compares the instant or its `to_rfc3339` text |
| Forms, tried in this order | (1) RFC 3339 with an offset or `Z`, converted to UTC. (2) `YYYY-MM-DDTHH:MM:SS` and (3) `YYYY-MM-DD HH:MM:SS`, each with an optional fraction of a second, read as New York local time. (4) `YYYY-MM-DD`, read as 23:59:59 New York time of that day. Anything else is `None` |
| Fraction of a second | Kept: `2024-03-01T10:00:00.5` gives 2024-03-01T15:00:00.5Z |
| No seconds | `2024-03-01T10:00` gives `None` |
| A local time repeated by the autumn change | The later of its two instants: `2024-11-03T01:30:00` gives 2024-11-03T06:30:00Z (the earlier is 05:30:00Z) |
| A local time skipped by the spring change | Moved forward one hour, past the gap: `2024-03-10T02:30:00` gives 2024-03-10T07:30:00Z |
| The seconds next to a change | `2024-03-10T01:59:59` gives 06:59:59Z; `2024-03-10T03:00:00` gives 07:00:00Z; `2024-11-03T00:59:59` gives 04:59:59Z; `2024-11-03T02:00:00` gives 07:00:00Z, each on its date |
| A date alone | `2024-03-01` gives 2024-03-02T04:59:59Z; `2024-07-01` gives 2024-07-02T03:59:59Z; on a change day the offset is that of 23:59:59: `2024-03-10` gives 2024-03-11T03:59:59Z, `2024-11-03` gives 2024-11-04T04:59:59Z |
| Not an interface | What the `chrono` parsers accept beyond the four forms (a lower-case `t`, white space before a date) |
| Dependencies | `chrono` and `chrono-tz`, declared in `crates/sources/Cargo.toml` by S01 (section 5) |

`extract`, exact (revision 9; D-130, D-240 to D-242; `decisions.md` Q-R14 and "Revision 9"). Not yet built; the locked test `crates/sources/tests/extract_rows.rs` of S02 asserts the cases that R-772 lists.

| Item | Rule |
| --- | --- |
| Formats | `json_rows` (step S02), `json_columns` (S06), `csv` (S07). A format that `extract` does not read returns `SourcesError::Shape`: `json_columns` and `csv` until their steps, `document` always (`tick` fetches a `document` source, R-786) |
| Record | `source` is `spec.name`; `kind` the store kind of `spec.record_kind`, variant by variant (6.3); `external_id` the text of the mapped field `external_id`; `entity` the argument; `published_at` `Some` of the instant of the mapped field `published_at`; `received_at` and `payload_sha256` the arguments; `fields` every other mapped field that has a value, under its name |
| Reserved names | `external_id` and `published_at` are not copied into `fields`. `entity` is not reserved: a mapped field `entity` is stored in `fields` like any other, and `NewRecord.entity` stays the argument; `tick` applies the `once` rule of R-785 (step S16) |
| `Shape`, `json_rows` | A body that `serde_json::from_slice` refuses; a `rows` pointer that finds nothing; a `rows` pointer that finds a value other than an array. The inner text names the pointer or the JSON type found, holds no value of the body, and is not an interface |
| Pointers | Read by `serde_json::Value::pointer`: the empty pointer is the whole value; a pointer that finds nothing is a missing value |
| Rows | `rows = ""` reads a top-level array. An empty array gives no rows and no rejects. `rows` of the result keeps the order of the body. `extract` removes no duplicate: two equal rows are both returned, and the store collapses them (R-715) |
| Value of a field other than the two reserved | A string: its text verbatim, escapes decoded, no trim; the empty string is kept as the empty text. A number: the `to_string` of the parsed `serde_json::Number` (`7` gives `7`, `3.1` gives `3.1`, `7.0` gives `7.0`, `1e2` gives `100.0`). `true` and `false`: those texts. Missing or `null`: the field is omitted and the row kept. An array whose elements are all strings, numbers or booleans: their texts joined with `,`; the empty array gives the empty text (Q-R14). An object, or an array that holds an object, an array or a `null`: the row is rejected with the field name as the reason |
| `external_id` | A string, a number or a boolean: its text. Missing, `null`, an array, an object or the empty text: the row is rejected with the reason `external_id` (`put_records` refuses a whole batch for an empty ID, 6.3) |
| `published_at` | A string, a number or a boolean: its text through `parse_instant`. `None` from `parse_instant`, missing, `null`, an array or an object: the row is rejected with the reason `published_at` (D-132). No other field is parsed as an instant |
| Rejects | One `Rejected` per row: the first failing check in the order (1) the row is not an object: reason `external_id`; (2) `external_id`; (3) `published_at`; (4) the other mapped fields in name order. `index` is the zero-based position in the row array; `rejected` is in index order |
| `json_columns` (S06) | `rows` must find an object, else `Shape`. Every mapped pointer, read in that object, must find an array, else `Shape`. Mapped arrays of unequal length give `Shape`. Row `i` holds the `i`-th element of each mapped array under the value and reject rules above (checks 2 to 4), with `index` `i`. An array that is not mapped is not read. Length 0 gives no rows and no rejects |
| `csv` (S07) | A body that is not UTF-8 gives `Shape`. Lines that start with `#` before the header are skipped; the header is the first other line; a body without a header gives `Shape`. A mapped column that the header lacks gives `Shape`; names compare exactly. A cell is its text after RFC 4180 unquoting, verbatim, no trim. An empty cell of a field other than the two reserved is kept as the empty text. An empty `external_id` cell rejects the record with the reason `external_id`; a `published_at` cell that `parse_instant` refuses, the empty cell too, with the reason `published_at`. A record whose cell count differs from the header's is rejected with the reason `columns`, before the two other checks. `index` is the zero-based position among the data records. A header with no record after it gives no rows and no rejects |
| `csv`, readings of the architect (section 11) | A record ends at LF or CRLF; the last record needs neither. An empty line is no record and takes no index. A line that starts with `#` after the header is a data record (ST-42: no record is skipped without a count) |

`HttpTransport`, exact (revision 10; D-252; as built by S03 at `0213297`, with the tests of S03, S23 and S20).

| Item | Rule |
| --- | --- |
| `new`, `with_base_urls` | Read `ingest.user_agent`, `ingest.timeout_secs` and `ingest.max_body_bytes`, keep the secrets map and check no secret: a transport is built with an empty map. `new` is `with_base_urls` with an empty `base_urls`. Each value of `base_urls` must pass `is_loopback`, else `SourcesError::Host(<that URL as given>)`, also for a name that no source has |
| `sleeper` | Accepted and dropped by both constructors until step S09 stores it with the per-source limiter of D-165 (R-778) |
| Checks of `get`, in this order | (1) A request that does not start with `/`, the empty request too: `SourcesError::Path(<request>)`. (2) The base: the `base_urls` value of `source.name`, else `source.host`. (3) When `source.auth_header` is not empty: the secret under the key `source.secret`; a map without that key gives `SourcesError::Secret(<source.secret>)`, the key name of table `[sources]` of the secrets file (D-164), not the source name. Nothing is sent before the three have passed. A source with an empty `auth_header` reads no secret |
| Why check (1) | `https://host` followed by `@other.example/x` addresses another host. `parse` already refuses such a `sources[].request` (6.2); the reachable case is a `document_url` of R-786 (step S17), which then counts as a failed fetch |
| URL sent | The base text followed by the request text, unchanged: the transport expands no placeholder and encodes no character (`/series?id=A%20B` is sent as written). `tick` passes the expanded request (R-785) |
| Headers | `User-Agent` with `ingest.user_agent`; the header named `source.auth_header` with the secret value, when that name is not empty |
| Reply | Every status is `Fetched { status, body }`. A body over `ingest.max_body_bytes` is `SourcesError::TooLarge`. Every other failure of the agent, the total timeout included, is `SourcesError::Transport(<text of the ureq error>)`; that text names no header value |
| One source without a key | Its `get` is refused; the same transport serves every other source |
| Not an interface | The inner text of `Host` and of `Transport` |

`tick`, exact (revision 10; D-250, D-251, D-253; as built by S04 at `26e0c6a`). A row that names a step is not yet built.

| Item | Rule |
| --- | --- |
| Sources | In config order, one `SourceReport` per source, `name` the source name. As built, one request per source: `sources[].request` as written. The interval is step S13 (R-781), the fan-out and the expansion step S16 (R-785), the documents step S17 (R-786) |
| Order per request | Clock reading, `Transport::get`, `log_fetch`, `put_payload`, `extract`, `put_records`. `fetches.started_at`, `payloads.received_at` and the `received_at` of the records are that one reading, taken before the request |
| Transport of a source | `Transports.http`, `.alpaca` or `.file`, by `sources[].transport` |
| A transport that is `None` | No call of `get`. `fetched` unchanged, `errors` plus 1. One `fetches` row: status 0, `sha256` NULL, `error` a text that names the transport kind (not an interface). The tick goes on |
| `fetched` | Counts every call of `Transport::get`, whatever its result: a reply of any status, a transport error, and the refusals `Secret` and `Path` of `HttpTransport` |
| `get` returns `Err(e)` | `errors` plus 1. One `fetches` row: status 0, `sha256` NULL, `error` the Display text of `e` (6.13). No payload, no record. The tick goes on |
| A status other than 200 | `errors` plus 1. One `fetches` row: that status, `sha256` NULL, `error` `unexpected HTTP status <n>`. The body is not stored and not extracted (Q-R16, D-250). A 204 and a 302 (D-195) are such statuses |
| Status 200 | One `fetches` row: status 200, `sha256` the lower-case hex SHA-256 of the body, `error` NULL. Then `put_payload`; `payloads_new` plus 1 when the hash was not stored. Then `extract` |
| `extract` returns `Err` | `errors` plus 1. The fetch row keeps `error` NULL and the payload stays; no record. The tick goes on |
| `extract` returns `Ok` | `put_records` of its rows: `records_new` plus `inserted`, `duplicates` plus `duplicates`, `rejected` plus the length of `rejected` |
| `entity` passed to `extract` | The source name, until step S16 applies the fan-out values and the `once` rule of R-785 |
| A store failure | A failure of `log_fetch`, `put_payload` or `put_records` ends the tick: `tick` returns `Err(SourcesError::Store(<Display text of the StoreError>))`, no report is returned, no later source is fetched, and the rows already written stay (Q-R17, D-251). After a failed `put_records` the fetch row of status 200 and the payload of that request are stored and its records are not. Step (a) of `trader run` logs the error (6.10). R-784 covers reply, transport and shape failures only |
| No source | An empty list, and no row written (R-787) |

Request key, exact (revision 10; `decisions.md` Q-R15; D-249). As built by S04 for a request without a placeholder; the other rows specify the steps S13, S16 and S17.

| Item | Rule |
| --- | --- |
| Where | `fetches.request_key`; `payloads.request_key`; the second argument of `Store::last_fetch_ok`, which is the due check of R-781 |
| Key | The `sources[].request` template with `{symbol}`, `{cik}` and `{series}` filled as in the request sent, percent-encoded by the rule of `expand`, and each `{from}` and `{to}` left as written |
| A request without a placeholder | The request text; key and request sent are equal (as built by S04) |
| Example | `request = "/s?id={series}&from={from}&to={to}"`, `series = ["A", "B"]`, `lookback_days = 7`, New York date 2024-03-04: the keys are `/s?id=A&from={from}&to={to}` and `/s?id=B&from={from}&to={to}`; the requests sent are `/s?id=A&from=2024-02-26&to=2024-03-04` and `/s?id=B&from=2024-02-26&to=2024-03-04` |
| Across days | One key per fan-out value, the same on every day: a New York date change inside `min_interval_minutes` leaves the request not due |
| The dates sent | Stored in no column; they follow from `fetches.started_at` and the `lookback_days` of the config in force |
| `for_each = "record"` | The `document_url` text of the record (step S17) |
| A body stored already | Its `payloads` row keeps the `source`, the `request_key` and the `received_at` of its first fetch (`put_payload`, R-713); the later `fetches` row carries its own key and the same `sha256` |
| A fan-out source whose `request` lacks its fan-out placeholder | Its requests are identical and share one key. `parse` gains no rule |
| Built by | A private function of `crates/sources/src/tick.rs` (step S16), apart from the request sent. `expand` keeps its signature (R-770) |

`StoreView` features, exact (revision 9; D-246; as built by G54 at `5b715d1`).

| Item | Rule |
| --- | --- |
| Names loaded | `gpa`, `sim_cosine`, `sestm_score`: the three names of this section, a private constant of `crates/data/src/view.rs`. `feature` with any other name returns `None`, also when the store holds rows of that name. A step that adds a feature name to `derive` lists `crates/data/src/view.rs` in its Files. Revision 13 (D-274): and `crates/agent/src/toolspec.rs`, whose private constant holds the same three names for the `features` tool (6.6 "Tool calls, exact") |
| Rows loaded | Per loaded symbol and name, the rows of `Store::features_known(symbol, name, asof)`: every `version`, with `computed_at <= asof` (every row when `asof` is `None`) |
| `feature(symbol, name, before)` | The row of the greatest `available_at` strictly before `before` (ST-36). Among rows of one `available_at`, the row of the greatest store `id`, which is the row stored last, as the later push of `MemoryView` (R-673). Neither `version` nor `computed_at` breaks a tie |
| A symbol that was not loaded | `None` |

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
// crates/strategy/src/combo.rs, as built by H22 (D-210)
pub const ID: &str = "tsmom-combo-v1";     pub const LOOKBACK_MONTHS: [u32; 3] = [1, 3, 12];
#[derive(Debug, Clone)] pub struct TsmomCombo { /* private */ }    impl TsmomCombo { pub fn new(ctx: &ToolContext) -> TsmomCombo; }   // reads ctx.calendar, ctx.risk_free; does not read ctx.tsmom_lookbacks
// crates/strategy/src/sma.rs, as built by H23 (D-210)
pub const ID: &str = "sma10-v1";           pub const MONTHS: u32 = 10;
#[derive(Debug, Clone)] pub struct Sma10 { /* private */ }         impl Sma10 { pub fn new(ctx: &ToolContext) -> Sma10; }             // reads ctx.calendar only
// crates/strategy/src/trend_ema.rs, as built by H24 (D-216)
pub const ID: &str = "trend-ema-v1";
#[derive(Debug, Clone)] pub struct TrendEma { /* private */ }      impl TrendEma { pub fn new(ctx: &ToolContext) -> TrendEma; }       // reads ctx.calendar, ctx.params.trend_ema_alpha, ctx.params.trend_ema_months
// crates/strategy/src/xsmom.rs, as built by H25 (D-217)
pub const ID: &str = "xsmom-v1";
#[derive(Debug, Clone)] pub struct XsMom { /* private */ }         impl XsMom { pub fn new(ctx: &ToolContext) -> XsMom; }             // reads ctx.calendar only
// pub const ID: &str, holding the ID of the table below, in each other new strategy module that serves one ID (D-210):
// erc.rs, pairs.rs, gpa.rs, lazy.rs, sestm_signal.rs (all built). alphas.rs serves five IDs and has no such constant.
// crates/strategy/src/erc.rs, as built by H26, H27 (D-146, D-214, D-215)
pub const ID: &str = "erc-v1";
#[derive(Debug, Clone, PartialEq)] pub struct ErcWeights { pub weights: Vec<f64>, pub converged: bool }
pub fn erc_weights(cov: &[Vec<f64>]) -> ErcWeights;                // the rows of a square matrix; 6.8 "`erc_weights` and `erc-v1`, exact"
#[derive(Debug, Clone)] pub struct Erc { /* private */ }           impl Erc { pub fn new(ctx: &ToolContext) -> Erc; }                 // reads ctx.vol only; holds no calendar
// crates/strategy/src/pairs.rs, as built by H28, H29, H30 (D-218 to D-220)
pub const ID: &str = "pairs-ggr-v1";
pub fn select_pairs(indices: &BTreeMap<Symbol, Vec<f64>>, count: usize) -> Vec<(Symbol, Symbol)>;   // least SSD first; each pair (first, second) with first < second
pub fn pair_position(spreads: &[f64], mu: f64, sd: f64, entry: f64) -> i8;                            // 1, -1 or 0: the sign of the open spread after the last element; ST-13 exception (standards.md 5.2)
#[derive(Debug, Clone)] pub struct PairsGgr { /* private */ }      impl PairsGgr { pub fn new(ctx: &ToolContext) -> PairsGgr; }       // reads ctx.calendar, ctx.params.pairs_count, ctx.params.pairs_entry_sigmas
// Preconditions and edge results of select_pairs and pair_position: 6.8 "`select_pairs`, `pair_position` and `pairs-ggr-v1`, exact".
// crates/strategy/src/alpha_ops.rs, as built by H31 (D-225): series are oldest first; a window is the last d values; d = 0 or d above the length gives None
pub fn delay(x: &[f64], d: usize) -> Option<f64>;      pub fn delta(x: &[f64], d: usize) -> Option<f64>;
pub fn sum(x: &[f64], d: usize) -> Option<f64>;        pub fn ts_min(x: &[f64], d: usize) -> Option<f64>;     pub fn ts_max(x: &[f64], d: usize) -> Option<f64>;
pub fn correlation(x: &[f64], y: &[f64], d: usize) -> Option<f64>;    pub fn sign(x: f64) -> f64;    pub fn returns(close: &[f64]) -> Option<f64>;
// delay and delta count d back from the last value: None for d >= len; delay(x, 0) is the last value; delta(x, 0) = 0. returns needs two closes.
// Precondition (finite values) and every edge result: 6.8 "The alpha operators, `alpha_value` and `Alpha`, exact".
// crates/strategy/src/alphas.rs, as built by H32, H33 (D-226, D-227); no `pub const ID` (D-210)
pub fn alpha_value(id: &str, bars: &[AdjBar]) -> Option<f64>;      // id is the bare formula number "006", "009", "012", "023" or "101"; bars oldest first, the last bar is the signal date; None for any other id or too few bars
#[derive(Debug, Clone)] pub struct Alpha { /* private */ }         impl Alpha { pub fn new(id: &str, ctx: &ToolContext) -> Result<Alpha, StrategyError>; }   // id is the tool ID `alpha101-<number>-v1`; any other text: StrategyError::Invalid; reads ctx.calendar only
// crates/strategy/src/gpa.rs, as built by H34 (D-228)
pub const ID: &str = "gpa-v1";
#[derive(Debug, Clone)] pub struct Gpa { /* private */ }           impl Gpa { pub fn new(ctx: &ToolContext) -> Gpa; }                 // reads ctx.calendar, ctx.financial
// crates/strategy/src/lazy.rs, as built by H35 (D-229); step H48 changes the report read (D-224) and no signature
pub const ID: &str = "lazy-prices-v1";
#[derive(Debug, Clone)] pub struct LazyPrices { /* private */ }    impl LazyPrices { pub fn new(ctx: &ToolContext) -> LazyPrices; }   // reads ctx.calendar only; does not read ctx.financial
// crates/strategy/src/sestm_signal.rs, as built by H36 (D-230)
pub const ID: &str = "sestm-v1";
#[derive(Debug, Clone)] pub struct SestmSignal { /* private */ }   impl SestmSignal { pub fn new(ctx: &ToolContext) -> SestmSignal; } // reads ctx.calendar, ctx.params.sestm_long_short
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
| `tsmom-combo-v1` | Etf | `TsmomCombo`, `combo.rs` | lookbacks 1, 3, 12, fixed: `ctx.tsmom_lookbacks` is not read (D-210) |
| `sma10-v1` | Etf | `Sma10`, `sma.rs` | 10 months |
| `trend-ema-v1` | Etf | `TrendEma`, `trend_ema.rs` | `tools.trend_ema_alpha`, `tools.trend_ema_months` |
| `xsmom-v1` | Etf | `XsMom`, `xsmom.rs` | months 2 to 12 |
| `erc-v1` | Etf | `Erc`, `erc.rs` | landed `VolParams` |
| `pairs-ggr-v1` | Etf | `PairsGgr`, `pairs.rs` | `tools.pairs_count`, `tools.pairs_entry_sigmas` |
| `alpha101-006-v1`, `alpha101-009-v1`, `alpha101-012-v1`, `alpha101-023-v1`, `alpha101-101-v1` | Stock | `Alpha`, `alphas.rs`; operators in `alpha_ops.rs` | none |
| `gpa-v1` | Stock | `Gpa`, `gpa.rs` | none |
| `lazy-prices-v1` | Stock | `LazyPrices`, `lazy.rs` | none |
| `sestm-v1` | Stock | `SestmSignal`, `sestm_signal.rs` | `tools.sestm_long_short` |

Each new strategy type has `pub fn new(ctx: &ToolContext) -> Self` and, in its module, `pub const ID: &str` (revision 5, D-210; not `alphas.rs`); `Alpha::new(id: &str, ctx: &ToolContext) -> Result<Alpha, StrategyError>`. `registry::build` wraps the strategy so that only the universe symbols of its kind (`ctx.etfs` or `ctx.stocks`) are passed to it; other symbols appear in neither `signals` nor `ineligible`, and `id` and `params_canonical` are those of the wrapped type. `params_canonical` lists every parameter as `key=value` joined by `;`. `ToolContext`, `ToolParams`, `UniverseKind` and `IDS` are written by the first strategy step; `build` and `kind` by the last. Revision 6: a reason is the text value of `SignalSet.ineligible` (`BTreeMap<Symbol, String>`), as in the landed `Tsmom`. The wrapper returns `StrategyError::NotASession(asof)` when `asof` is not a session of `ctx.calendar`, for each of the sixteen IDs, before it calls the wrapped strategy (D-222); `Erc` and `PairsGgr` hold no session check of their own, and the wrapped types that hold one keep it. Revision 7: `Alpha`, `Gpa`, `LazyPrices` and `SestmSignal` each hold a session check of their own, which stays beside the wrapper's (D-227 to D-230). `Alpha::signals` holds no check of the kind: it treats every universe symbol it is passed alike, and the wrapper passes it only `ctx.stocks`. `params_canonical` of `Alpha`, `Gpa` and `LazyPrices` is the empty text; that of `SestmSignal` is `long_short=<sestm_long_short>`. Revision 9 (D-245; as built by H22 and by H37 to H39): `params_canonical` of `TsmomCombo` is that of its inner `Tsmom`, `lookback_months=1,3,12;risk_free=<ctx.risk_free>`, whatever `ctx.tsmom_lookbacks` holds. That of `tsmom-v1` is `lookback_months=<ctx.tsmom_lookbacks joined with ,>;risk_free=<ctx.risk_free>`, so with `ctx.tsmom_lookbacks = [1, 3, 12]` the two texts are equal and the IDs differ. `build` refuses an ID outside `IDS`, the empty text too, with `StrategyError::Invalid("unknown strategy \"<id>\"")`.

### 6.6 `pt-agent`

```rust
// agent_id.rs (pure)
pub struct AgentSpec<'a> { pub model_name: &'a str, pub weights_sha256: &'a str, pub prompt_sha256: &'a str, pub bundle_version: u32, pub tools: &'a [String], pub temperature: Decimal, pub seeds: &'a [i64], pub max_tokens: u32, pub max_tool_calls: u32 }
pub fn agent_id(spec: &AgentSpec) -> String;      // "agent-" + the first 16 hex characters of the SHA-256 of the canonical text; revision 11 (D-260): the text is "Agent ID, exact" below; as built by U01 `AgentSpec` has public fields and derives no trait
// bundle.rs (pure)
// revision 11 (D-261): every type below derives Debug, Clone, PartialEq, has public fields only and is built by struct literal; no constructor, no Default
pub const BUNDLE_VERSION: u32 = 1;
pub struct BundleInputs { pub agent_id: String, pub session: NaiveDate, pub cut_at: DateTime<Utc>, pub created_at: DateTime<Utc>,
    pub universe: Vec<UniverseRow>, pub strategies: Vec<StrategyRow>, pub previous_allocation: Option<Allocation>,     // crate::proposal::Allocation
    pub prices: Vec<PriceRow>, pub macro_rows: Vec<MacroRow>, pub events: Vec<EventRow>, pub filings: Vec<FilingRow>,   // macro_rows: the JSON key `macro`
    pub fundamentals: Vec<FundamentalRow>, pub headlines: Vec<HeadlineRow> }
pub struct UniverseRow    { pub symbol: String, pub kind: String }
pub struct StrategyRow    { pub id: String, pub allocatable: bool }
pub struct PriceRow       { pub symbol: String, pub date: NaiveDate, pub close: f64 }
pub struct MacroRow       { pub series: String, pub date: String, pub value: String, pub available_at: DateTime<Utc>, pub backfilled: bool }
pub struct EventRow       { pub name: String, pub scheduled_at: DateTime<Utc>, pub backfilled: bool }
pub struct FilingRow      { pub symbol: String, pub form: String, pub period_end: String, pub available_at: DateTime<Utc>, pub sim_cosine: Option<f64>, pub backfilled: bool }
pub struct FundamentalRow { pub symbol: String, pub gpa: f64, pub period_end: String }
pub struct HeadlineRow    { pub id: i64, pub symbol: String, pub available_at: DateTime<Utc>, pub text: String, pub stale: Option<bool>, pub sestm: Option<f64>, pub backfilled: bool }
pub fn build(inputs: &BundleInputs, max_bytes: usize) -> String;      // canonical JSON (6.9 "Bundle, exact"); no failure path
pub fn sha256_hex(text: &str) -> String;                              // 64 lower-case hex characters
pub fn instant_text(at: DateTime<Utc>) -> String;                     // revision 11: the one writer of an instant in a bundle and in a tool result
// store_view.rs (effectful, read-only)
pub fn load_inputs(store: &Store, cfg: &Config, agent_id: &str, allocatable: &BTreeSet<String>, session: NaiveDate, created_at: DateTime<Utc>) -> Result<BundleInputs>;   // revision 12 (D-269): `Result<BundleInputs, AgentError>` as built by U05; every `Result<T>` of this block reads `Result<T, AgentError>`, and `pt-agent` declares no alias
// context.rs (pure)
pub fn tool_context(cfg: &Config, calendar: Arc<TradingCalendar>) -> Result<ToolContext>;      // the one mapping from `Config` to `pt_strategy::registry::ToolContext`; used by `pt-agent`, `pt-validate` and `pt-cli`
// prompt.rs (pure)
pub const SYSTEM_PROMPT: &str;                                         // include_str!("../prompts/system-v1.txt"); revision 12 (D-268): the text is pinned, 6.9 "Prompt, exact"
#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub struct BlockLabel<'a>(pub &'a str);   // revision 12 (D-268): the label of a data block, as built by U04; a type of its own, so that ST-13 holds for `data_block`
pub fn data_block(label: BlockLabel, json: &str) -> String;           // revision 12: the first parameter was `label: &str`
pub fn initial_messages(bundle_json: &str, allocatable: &BTreeSet<String>) -> Vec<Message>;
// toolspec.rs (pure)
#[derive(Debug, Clone, PartialEq)] pub enum ToolCall { ListStrategies, StrategySignals { id: String }, Bars { symbol: Symbol, sessions: u32 }, Records { kind: RecordKind, entity: Option<String>, days: u32, limit: u32 }, Features { symbol: Symbol, name: FeatureName }, Regime { symbol: Symbol }, VolState { symbol: Symbol }, UniverseList }   // revision 13 (D-274): derives as built by U07
#[derive(Debug, Clone, Copy)] pub struct ToolLimits<'a> { pub tools: &'a [String], pub symbols: &'a BTreeSet<Symbol> }   // revision 13: derives as built by U07; step U42 adds the third field `pub stocks: &'a BTreeSet<Symbol>` (D-272, `decisions.md` Q-R26)
pub fn definitions() -> serde_json::Value;                             // the `tools` array of 6.7; revision 13 (D-273): "Tool definitions, exact" below, built by step U41
pub fn parse_call(name: &str, arguments_json: &str, limits: &ToolLimits) -> Result<ToolCall, ToolError>;   // revision 13 (D-274): "Tool calls, exact" below; ST-13 exception of `standards.md` 5.2 (`decisions.md` Q-R25)
// tools.rs (effectful, read-only)
pub struct ToolEnv<'a> { pub store: &'a Store, pub cfg: &'a Config, pub view: &'a dyn HistoryView, pub allocatable: &'a BTreeSet<String>, pub session: NaiveDate, pub cut_at: DateTime<Utc>, pub created_at: DateTime<Utc> }   // `view`: D-185; revision 13 (D-275): no derive, a hand-written `Debug` that leaves out `view`
pub fn execute(call: &ToolCall, env: &ToolEnv) -> String;              // canonical JSON; an error is {"error":"<text>"}; revision 13 (D-275): "`execute`, as built by U08" below
// proposal.rs (pure)
#[derive(Debug, Clone, PartialEq)] pub struct Allocation { pub weights: BTreeMap<String, Decimal>, pub cash: Decimal }   // as built by U02; 6.9 "Proposal, exact"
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

Agent ID, exact (revision 11; D-260: as built by U01 at `ece3880`; `decisions.md` "Revision 11").

| Item | Rule |
| --- | --- |
| Canonical text | One line per component, in this order: `model_name`, `weights_sha256`, `prompt_sha256`, `bundle_version`, `tools`, one `tool` line per tool, `temperature`, `seeds`, one `seed` line per seed, `max_tokens`, `max_tool_calls` |
| A line | `<name>=<n>:<value>` followed by one line feed (U+000A); `<n>` is the number of UTF-8 bytes of `<value>`, in base 10. The last line ends with a line feed as every other |
| Values | The three texts as given: no case folding, no trimming. `bundle_version`, `max_tokens`, `max_tool_calls` and each seed in base 10, a negative seed with `-`. The value of `tools` and of `seeds` is the number of entries. `temperature` is `normalize().to_string()` (revision 1) |
| Tools | In ascending byte order, whatever the given order. A tool given twice is two `tool` lines; `parse` refuses a repeated tool when the agent is enabled (6.2) |
| Seeds | In the given order |
| ID | `agent-` and the first 8 bytes of the SHA-256 of the UTF-8 bytes of the canonical text, as 16 lower-case hex characters |
| Known answers | `model_name` `local-model`, `weights_sha256` `aa`, `prompt_sha256` `bb`, `bundle_version` 1, tools `tsmom-v1`, `bh-volscaled-v1`, temperature `0.70`, seeds 1, 2, `max_tokens` 512, `max_tool_calls` 8: the text is the 13 lines `model_name=11:local-model`, `weights_sha256=2:aa`, `prompt_sha256=2:bb`, `bundle_version=1:1`, `tools=1:2`, `tool=15:bh-volscaled-v1`, `tool=8:tsmom-v1`, `temperature=3:0.7`, `seeds=1:2`, `seed=1:1`, `seed=1:2`, `max_tokens=3:512`, `max_tool_calls=1:8` (216 bytes) and the ID is `agent-bccba6b8936ef5fa`. Three empty texts, no tool, no seed, temperature 0 and every number 0: the 9 lines `model_name=0:`, `weights_sha256=0:`, `prompt_sha256=0:`, `bundle_version=1:0`, `tools=1:0`, `temperature=1:0`, `seeds=1:0`, `max_tokens=1:0`, `max_tool_calls=1:0` (138 bytes) and the ID `agent-a44254def4e880c9`. The first spec with `model_name` `mé` (`model_name=3:mé`), tools `b`, `a`, temperature `0.7` and the one seed -1 (`seeds=1:1`, `seed=2:-1`): `agent-00710db5c2e72785` |
| Interface | The function that builds the text is private to `agent_id.rs`. The format is an interface all the same: the rows of `bundles`, `model_calls` and `proposals` and the trials of the registry are keyed by the ID, so a change of the format detaches every stored row from its agent. R-957 pins it |
| `prompt_sha256` (revision 12; `decisions.md` Q-R23, D-266) | `sha256_hex(SYSTEM_PROMPT)`, the SHA-256 of the 960 bytes of `crates/agent/prompts/system-v1.txt`: `2d91ef9c152bad4e94cfdffbcac372d17ac4a90c0ce25975633217bd61ca2853`. `propose` passes that one text as `AgentSpec.prompt_sha256` and stores it as `model_calls.prompt_sha256`, as built by U06. The tool definitions of `toolspec::definitions()`, the frame of `data_block` and the text that `initial_messages` puts around the two blocks are not hashed into the ID: a change of one of them keeps the agent ID. The tool names are in the ID through `tools` |

Tools (the `name` of 6.7), arguments and limits:

| Name | Arguments | Refused when |
| --- | --- | --- |
| `list_strategies` | none | never |
| `strategy_signals` | `id` | `id` not in `agent.tools` |
| `bars` | `symbol`, `sessions` | symbol not in `[[universe]]`; `sessions` outside 1 to 252 |
| `records` | `kind`, `entity` (optional), `days`, `limit` | `kind` not a `RecordKind` other than `document`; `days` outside 1 to 365; `limit` outside 1 to 50; `entity` longer than 32 characters or holding a character outside `A-Z a-z 0-9 . _ -` |
| `features` | `symbol`, `name` | symbol not in `[[stocks]]`; `name` not one of 6.4. Revision 13 (D-272): the stock rule holds from step U42; as built by U07 a universe symbol outside `[[stocks]]` is accepted. The names of 6.4 are `gpa`, `sim_cosine`, `sestm_score` |
| `regime` | `symbol` | symbol not in `[[universe]]` |
| `vol_state` | `symbol` | symbol not in `[[universe]]` |
| `universe` | none | never |

Every string taken from a record field passes through `pt_text::normalize::clean` with `agent.max_text_chars` before it enters a bundle or a tool result. Revision 12 (D-269): so does the `entity` of a record wherever it is written (`macro.series`, `filings.symbol`, `headlines.symbol`, `entity` of a `records` tool result) and the `external_id` of a `records` tool result; every read, every match and the count "latest 3 per entity" use the stored entity. Revision 11 (D-261): every instant of a tool result (`available_at` of `records` and of `features`) is written by `bundle::instant_text`, as in the bundle. Every tool reads as of the bundle: bars with date on or before `session` and fetched at or before `created_at`; records, documents and features with `available_at < cut_at`, derived rows with `computed_at <= created_at`. Market data reaches a tool only through `env.view` (table below). An unknown tool name, an unknown argument key and a missing argument are refused. A refusal is returned to the model as `{"error":"<reason>"}` and counts as a tool call. Revision 13 (D-274, D-275): the text is `{"error":"<Display of the AgentError>"}`, so a refused call is `{"error":"tool call refused: <reason>"}`; the reasons, the definitions and the results as built are the three tables that follow. Revision 14 (D-281, D-282): every call of a reply counts toward `agent.max_tool_calls`, refused or not; the count, the cap and the messages are 6.9 "`propose`, tool turns".

Tool calls, exact (revision 13; D-272, D-274; `decisions.md` Q-R25, Q-R26 and "Revision 13"). As built by U07 at `77e591b`, except the row Stocks.

| Item | Rule |
| --- | --- |
| Result | `Ok(ToolCall)` or `Err(AgentError::Tool(<reason>))`, and no other variant. The reason is one of the twelve forms of this table and repeats no text taken from the call: `<key>` is an argument name of the table above, and `<max>` is 252, 365 or 50 |
| Order of the checks | (1) `arguments_json` must parse as one JSON object: `arguments are not a JSON object` for any other JSON value, for text that is no JSON and for the empty text. (2) The tool name, compared byte for byte: `unknown tool`. (3) The required keys, in the order of the table above: `missing argument <key>` for the first that is absent. (4) `unknown argument` for a key that is neither required nor optional; the key is not named. (5) The values, in the order `symbol`, `sessions` for `bars`; `kind`, `entity`, `days`, `limit` for `records`; `symbol`, `name` for `features`; the first failure is returned. `("submit_order", "not json")` gives `arguments are not a JSON object`; `("submit_order", {"x":1})` gives `unknown tool`; `("bars", {"symbol":"QQQ","x":1})` gives `missing argument sessions`; `("bars", {"symbol":"QQQ","sessions":0,"x":1})` gives `unknown argument`; `("bars", {"symbol":"QQQ","sessions":0})` gives `symbol is not in the universe` |
| A text argument | `<key> must be a string` for a value that is no JSON string, `null` included: `"entity": null` is refused with `entity must be a string`, and an absent `entity` is `None` |
| `id` | `id is not a configured strategy tool` unless an entry of `limits.tools` equals the text byte for byte |
| `symbol` | `symbol is not in the universe` unless `Symbol::new` accepts the text and `limits.symbols` holds it: `spy`, the empty text and `SPY` followed by a space are refused |
| Stocks (step U42) | For `features` only, after the universe check and before `name` is read: `symbol is not a stock` unless `limits.stocks` holds the symbol. `bars`, `regime` and `vol_state` do not read `limits.stocks`. `propose` fills `stocks` with the symbols of `[[stocks]]`, each of which `parse` requires in `[[universe]]` (6.2) |
| `sessions`, `days`, `limit` | `<key> must be an integer from 1 to <max>`, with `<max>` 252, 365 and 50. The value is read with `serde_json::Value::as_u64` (D-201): a JSON number written without a fraction part and without an exponent, from 1 to the bound. `0`, `-1`, `5.0`, `5.5`, `1e1`, `"5"`, `true`, `null` and 4294967296 are refused |
| `kind` | `kind is not a readable record kind` unless the text is `observation`, `filing`, `fundamental`, `headline` or `event`: `document`, `Headline` and the empty text are refused |
| `entity` | `entity must be at most 32 characters of A-Z a-z 0-9 . _ -` for more than 32 characters or for a character outside that set; a character that is not ASCII (`é`) is outside it. The empty text is accepted as `Some("")` and selects the records stored with the empty entity |
| `name` | `name is not a known feature` unless the text is `gpa`, `sim_cosine` or `sestm_score` (6.4), compared byte for byte: `close`, `GPA`, `sestm` and the empty text are refused. The list is a private constant of `toolspec.rs`, beside that of `crates/data/src/view.rs` (D-246): a step that adds a feature name lists both files |
| Repeated keys | The arguments are read into a `serde_json::Value`, so the last of two equal keys wins: `{"symbol":"QQQ","symbol":"SPY","sessions":5}` gives `Bars` for SPY, and `{"symbol":"SPY","symbol":"QQQ","sessions":5}` is refused with `symbol is not in the universe`. The proposal parser keeps `duplicate_key` (6.9) |
| White space | The insignificant white space of JSON, around the object and inside it, is accepted |
| Derives | `ToolCall`: `Debug, Clone, PartialEq`. `ToolLimits`: `Debug, Clone, Copy`. Every field of both is `pub`, and both are built by struct literal |
| Display | `AgentError::Tool(<reason>)` prints `tool call refused: <reason>` (6.13) |
| Signature | `parse_call(name: &str, arguments_json: &str, limits: &ToolLimits)` keeps two adjacent `&str` parameters under the ST-13 exception of `standards.md` 5.2. Swapped arguments return `arguments are not a JSON object`, because `arguments_json` is parsed first and no tool name is a JSON object |

Tool definitions, exact (revision 13; D-273; `decisions.md` "Revision 13", plan defect). Built by step U41.

| Item | Rule |
| --- | --- |
| Value | `definitions()` returns a JSON array of the eight entries of the next table, in that order. It takes no argument and returns an equal value at every call |
| Entry | `{"type":"function","function":{"name":<name>,"description":<description>,"parameters":{"type":"object","properties":<properties>,"required":<required>,"additionalProperties":false}}}`, with no other key at any level (6.7) |
| Text | `definitions().to_string()` writes the keys of every object in byte order and no white space (`serde_json` without the feature `preserve_order`): 2,804 bytes, ASCII, SHA-256 `41aca55379e250e46c3cccfb35d9f3b2d3d8182dbab1fc7e466981f8638cc1dc`. It starts with `[{"function":{"description":"List the strategy tools` |
| Schema and parser | A schema is advice to the model, and `parse_call` is the rule: a JSON Schema `integer` admits `5.0`, which `parse_call` refuses. Each `required` list is the list of required keys of "Tool calls, exact", in its order; each bound, each `enum` and the `pattern` restate a limit of that table |
| Not in the agent ID | The text reaches the model in every request and is not hashed into the agent ID (D-266). A step that changes a description, a bound or the order changes the hash that R-964 pins in the same commit, and the agent ID stays |
| Scans | The text holds no `http://`, no `https://` (ST-35), not the text `"role"` (ST-39) and none of the eight texts of ST-40 |

| # | `name` | `description` | `properties` | `required` |
| --- | --- | --- | --- | --- |
| 1 | `list_strategies` | `List the strategy tools of this agent: the id, the kind and whether the tool is allocatable.` | `{}` | `[]` |
| 2 | `strategy_signals` | `Signals of one strategy tool at the decision session. id is an id that list_strategies returns.` | `{"id":{"type":"string"}}` | `["id"]` |
| 3 | `bars` | `The latest adjusted daily bars of one symbol that universe returns, ending at the decision session. sessions is the number of bars.` | `{"symbol":{"type":"string"},"sessions":{"type":"integer","minimum":1,"maximum":252}}` | `["symbol","sessions"]` |
| 4 | `records` | `Stored records of one kind that were available before the decision cut, oldest first. days is the number of days before the cut that the window covers; limit keeps the latest records; entity keeps the records of one entity.` | `{"kind":{"type":"string","enum":["observation","filing","fundamental","headline","event"]},"entity":{"type":"string","maxLength":32,"pattern":"^[A-Za-z0-9._-]*$"},"days":{"type":"integer","minimum":1,"maximum":365},"limit":{"type":"integer","minimum":1,"maximum":50}}` | `["kind","days","limit"]` |
| 5 | `features` | `Stored values of one feature of one stock that were available before the decision cut, oldest first. symbol is a symbol of kind stock that universe returns.` | `{"symbol":{"type":"string"},"name":{"type":"string","enum":["gpa","sim_cosine","sestm_score"]}}` | `["symbol","name"]` |
| 6 | `regime` | `Run-length summary of the last 504 daily returns of one symbol that universe returns.` | `{"symbol":{"type":"string"}}` | `["symbol"]` |
| 7 | `vol_state` | `Volatility estimates and volatility scales of one symbol that universe returns, at the decision session.` | `{"symbol":{"type":"string"}}` | `["symbol"]` |
| 8 | `universe` | `List the symbols of the universe with the kind of each.` | `{}` | `[]` |

`execute`, as built by U08 (revision 13; D-275; `decisions.md` "Revision 13"). As committed at `ac58777`; the last row names what later steps add.

| Item | Rule |
| --- | --- |
| Result | One line of JSON, the keys of every object in byte order, no white space. A failure is `{"error":"<Display of the AgentError>"}`, an object with that one key; `execute` returns no `Err` |
| A refused call (step U09) | `propose` writes the same form for a call that `parse_call` refuses: `{"error":"tool call refused: <reason>"}`. The tool message holds it through `data_block(BlockLabel("tool"), ..)` |
| `records` | `Store::records_before` with the `kind`, the `entity` as given (`None` reads every entity), `cut = env.cut_at`, `available_from = env.cut_at - days * 24 h` and the `limit`: the latest `limit` records with `available_from <= available_at < cut_at`, oldest first |
| `days` | An exact duration of `days` times 24 hours, inclusive at its start. No calendar day and no time zone is read, so a clock change inside the window does not move it: with the cut 2024-03-11T20:00:00Z and `days` 3 the window starts at 2024-03-08T20:00:00Z, a record available at that instant is listed and one available at 19:59:59Z is not. Three New York days before that cut start at 21:00:00Z, and that instant is not used |
| A record | `{"available_at","entity","external_id","fields"}`: `available_at` by `instant_text`; `entity` and `external_id` cleaned with `agent.max_text_chars`; `fields` an object with one string per stored field, the name as stored and the value cleaned. A record without a field has `"fields":{}`. A field name is a key of the `fields` mapping of its source (6.2), which the owner writes, and is not text of the source |
| The empty entity | `entity: Some("")` matches the records stored with the empty entity and no other record |
| Stored fields that do not parse | A listed record whose `fields_json` is no JSON object of strings ends the call with `{"error":"store error: fields of record <id>: <text of the serde_json error>"}`. The text after the second colon is not an interface |
| `universe` | `load_inputs(env.store, env.cfg, "", env.allocatable, env.session, env.created_at)`, then its `universe` rows ordered by symbol, then kind, each written `{"kind","symbol"}`: the tool equals the `universe` section of the bundle, before and after step U14. Each call makes the record read of 6.9 "`BundleInputs`, filled" (D-267). A failure of `load_inputs` is the error of the call: an `observation` record that it lists and cannot parse gives `{"error":"store error: ..."}` |
| `ToolEnv` | No derive, because `dyn HistoryView` is not `Debug`. A hand-written `Debug` prints `store`, `cfg`, `allocatable`, `session`, `cut_at`, `created_at` and leaves out `view` (ST-22) |
| Left to later steps | The six other calls return `{"error":"tool call refused: tool not available"}` until U21 (`bars`, `features`), U22 (`strategy_signals`, `list_strategies`), U23 (`vol_state`) and U24 (`regime`) answer them. No test pins that text |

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
| `parse_reply`, message | `role` must be the string `assistant`; a missing `role`, a non-string `role` or any other role (`system`, `user`, `tool`, unknown) is `Malformed`. `content` absent or `null` gives `None`; a string gives `Some`; any other type is `Malformed`. `tool_call_id` of the returned message is `None`. Revision 8 (as built by X05 at `0ce4211`; D-238): each refusal of this row is the variant `ModelError::Malformed`, for a known role other than `assistant` (`system`, `user`, `tool`) as for an unknown one; the variant is pinned and its inner text is not an interface |
| `parse_reply`, tool calls | `tool_calls` absent or `null` gives no tool call; an array gives its calls in order; any other type is `Malformed`. A call needs string `id`, string `function.name` and string `function.arguments`; a missing or non-string one is `Malformed`. `type` is not read |
| `parse_reply`, token counts | `usage` absent or `null` gives 0 and 0. Inside `usage` a count that is absent or `null` gives 0; a count that is not a non-negative integer (a string, a fraction, a negative number) or exceeds `u32::MAX` is `Malformed`. A number written with a fraction part or an exponent is not an integer even when its value is integral: `2.0`, `0.0` and `1e2` are `Malformed` (as built by X04: the count is read with `serde_json::Value::as_u64`; D-201) |
| `ModelClient` URL | `endpoint` followed by `path`, joined as text; nothing is added or removed |
| `ModelClient::new` refusals (as built by X02, D-189) | In this order: an `endpoint` that `is_loopback` refuses returns `EndpointNotAllowed(<endpoint>)`; a `path` that is not empty and does not start with `/` returns `EndpointNotAllowed(<joined URL>)`; a joined URL that `is_loopback` refuses returns `EndpointNotAllowed(<joined URL>)` (`path = "@evil.example/x"`). The empty `path` and `/` are accepted. Swapped arguments are therefore refused. The signature stays, with two adjacent `&str` parameters: `standards.md` 5.2 lists the ST-13 exception (`decisions.md` Q-R5) |
| `ModelClient::chat` outcomes | Status 200 with a body `parse_reply` accepts: `Ok`. Any other status: `Http { status }`. Status 200 with a refused body: `Malformed`. A timeout reported by the HTTP agent: `Timeout`. Every other failure of the HTTP agent: `Transport(<text>)` |
| Redirects | The client follows none (`max_redirects(0)`): a 3xx reply is `Http { status }`, one request is sent, and the `location` host receives nothing |
| `ChatReply.latency_ms` | Wall time of the whole request, from before it is sent until the body is read, in whole milliseconds, measured with `std::time::Instant` |
| `MockModel` | Answers a `POST` on any path. Answers any other method with 405 and an empty body. Records the body of every request, a refused one included. The default reply is `{"choices":[{"message":{"role":"assistant","content":"{\"allocation\":{},\"cash\":\"1\"}"}}],"usage":{"prompt_tokens":0,"completion_tokens":0}}`. Every reply has `content-type: application/json` |

### 6.8 Specifications transcribed from the digest

Symbols: `c(d)` adjusted close on session `d`; `a` the signal date `asof`; `e_k = month_end_back(a, k)`; `feature(i, name, a)` is `view.feature(i, name, session_cut(a))`; a missing input makes the symbol ineligible with the stated reason. Revision 5: the reason `non_finite` of the four trend tools, and the order of the reasons of one symbol, are the table "`non_finite`, exact" below.

| Tool | Specification | Items |
| --- | --- | --- |
| `tsmom-v1` | Landed and unchanged (`decisions.md` Q8 rule 2). Precondition, recorded by revision 5 (D-211): every close it reads is finite and greater than 0; `StoreView` guarantees it, because a stored close is a `Price`. Outside the precondition (a `MemoryView` of a test) it reports no `non_finite`: a NaN close scores its lookback as sign 0, a zero or infinite close as +1 or -1 | D-211 |
| `tsmom-combo-v1` | The landed `Tsmom` with `lookback_months = [1, 3, 12]` over the symbols that pass the close guard: the mean of the three excess-return signs. Guard (D-208, as built by H22): the dates are `a` and those of `e_1`, `e_3`, `e_12` that the calendar holds; a close is bad when it is not finite or is `<= 0`; a symbol with a bad close on one of the dates is `non_finite` and is not passed to `Tsmom`; a bad close of the risk-free symbol on one of the dates makes every symbol `non_finite`; a missing close is not bad and is left to `Tsmom`. The signals, `insufficient_history` and the errors are those of `Tsmom` on the remaining symbols | S5-F02, S5-D01 |
| `sma10-v1` | `P_0 = c(a)`, `P_k = c(e_k)` for k = 1..9; `SMA = mean(P_0..P_9)`; signal 1 when `P_0 > SMA`, else 0; reasons, tested in this order: `insufficient_history` (a month-end the calendar lacks, or a missing close), `non_finite` (one of the ten closes is not finite); a zero or negative close is used as a number (D-209, as built by H23) | S13-F03, S13-F04 |
| `trend-ema-v1` | `p_0 = c(a)`, `p_k = c(e_k)` for k = 1..K, K = `trend_ema_months`; `w_k = alpha (1 - alpha)^(k-1) / sum_{j=1..K} alpha (1 - alpha)^(j-1)`; `ref = sum_{k=1..K} w_k p_k`; `sigma = sum_{k=1..K} w_k abs(p_{k-1} - p_k)`; `s = (p_0 - ref) / sigma`; signal 1, -1 or 0 by the sign of `s`; reasons, tested in this order: `insufficient_history`, `non_finite` (one of the K + 1 closes is not finite; a zero or negative close is used as a number), `zero_vol` (D-209). The order of the floating-point sums, `trend_ema_months = 0` and the constructor: the table "`trend-ema-v1` and `xsmom-v1`, exact" below (revision 6, D-216) | S132-F01, S132-D06, S132-D07, S132-X02, S132-R22, S132-C04, S132-I02 |
| `xsmom-v1` | `MOM_i = c_i(e_1) / c_i(e_12) - 1`; `rank` = `average_ranks` over eligible ETFs, N of them; `signal_i = (rank_i - (N + 1) / 2) / sum_j abs(rank_j - (N + 1) / 2)`; N < 2, or every rank equal (the denominator is 0), gives signal 0 for every eligible ETF (revision 6, D-217: the result of 6.5 `demean_unit_gross`, as built by H25); reasons, tested in this order: `insufficient_history`, `non_finite` (`c(e_1)` or `c(e_12)` is not finite or is `<= 0`); an ETF with a reason is not eligible (D-209) | S134-D009, S134-R037, S134-F04 |
| `erc-v1` | `Sigma`, `sigma_i` from landed `estimate_risk` over the ETFs; `x = erc_weights(Sigma).weights`; `signal_i = x_i sigma_i / max_j(x_j sigma_j)`; symbols ineligible in `estimate_risk` keep its reason. `erc_weights` (revision 6; D-146; `decisions.md` Q-R11; as built by H26): `x^(0)_i = 1/n`; `beta_i(x) = (Sigma x)_i / (x' Sigma x)`; `y_i = sqrt(x^(k)_i / beta_i(x^(k)))`; `x^(k+1)_i = y_i / sum_j y_j`; stop with `converged == true` when `max_i abs(x^(k+1)_i - x^(k)_i) < 1e-10`; at most 500 updates; a `beta_i` that is not finite or is `<= 0`, a new weight that is not finite, or no stop within 500 updates gives the fallback `x_i = sigma_i^-1 / sum_j sigma_j^-1` with `sigma_i = sqrt(Sigma_ii)` and `converged == false`. The fixed points are those of the update S147-F106 prints: `x_i beta_i(x)` equal for all i (S147-F105), which is `RC_i = RC_j` (S147-D13). The printed update `x^(k+1)_i = beta_i(x^(k))^-1 / sum_j beta_j(x^(k))^-1` is not built: from `1/n` on a diagonal covariance it gives `x_i` proportional to `sigma_i^-2`, then `1/n` again, so it has period 2 whenever two variances differ and cannot give the diagonal case of R-810. Edge inputs, the session rule and the fixture of R-811: the table "`erc_weights` and `erc-v1`, exact" below (D-214, D-215) | S147-D12, S147-D13, S147-F101, S147-F103, S147-F105, S147-F106 |
| `pairs-ggr-v1` | Trading periods are calendar half-years; `H` = the first day of the half-year holding `a` (1 January or 1 July); `d0` = the first session of that half-year; the formation window `W` = the 12 calendar months before `H`; `F` = the sessions from the first day of `W` up to the session before `d0`. Coverage (revision 6, D-219): `F` is covered when its first session lies in the first calendar month of `W`; when `F` is empty or not covered, or the half-year holds no session through `a`, every universe ETF is `insufficient_history` and there is no signal. Eligible: a close on every session of `F` and on `d0`; any other universe ETF is `insufficient_history`. `P_it = c_i(t) / c_i(first of F)`; `SSD_ij = sum_{t in F} (P_it - P_jt)^2`; the `pairs_count` pairs with the least SSD, ties by symbol order. Per pair: `mu`, `sd` = mean and sample standard deviation of `P_it - P_jt` over `F`; `S_t = c_i(t)/c_i(d0) - c_j(t)/c_j(d0)`; over the sessions `d0..a` on which both legs have a close, in order: an open position closes when `(S_t - mu) * dir <= 0`; a flat one, also one closed by this `S_t`, opens when `abs(S_t - mu) > entry * sd` with `dir = sign(S_t - mu)`; a pair open at `a` adds `-dir` to i and `+dir` to j; `signal = sum / max(pairs_count, 1)`. `sd = 0` skips the pair. Reason `insufficient_history` only. Exact rules of `select_pairs`, `pair_position` and the strategy: the table "`select_pairs`, `pair_position` and `pairs-ggr-v1`, exact" below (D-218 to D-220) | S169-F02, S169-C063, S169-C064, S169-C065, S169-C066, S169-C067, S169-C068, S169-R084 |
| `alpha101-006-v1` | `v = -1 * correlation(open, volume, 10)` | S149-F023, S149-D20 |
| `alpha101-009-v1` | `d = delta(close, 1)`; `v = d` when `0 < ts_min(d, 5)`; else `d` when `ts_max(d, 5) < 0`; else `-d` | S149-F026, S149-D23, S149-D28, S149-D29 |
| `alpha101-012-v1` | `v = sign(delta(volume, 1)) * (-1 * delta(close, 1))` | S149-F029, S149-D17, S149-D23 |
| `alpha101-023-v1` | `v = -1 * delta(high, 2)` when `sum(high, 20) / 20 < high`, else 0 | S149-F040, S149-D35 |
| `alpha101-101-v1` | `v = (close - open) / ((high - low) + 0.001)` | S149-F118, S149-D10 |
| All `alpha101-*` | Inputs: `adj_bars` of the stock through `a`; "the past d days" are the d sessions ending at `a`; `delay(x, d)` is the value d sessions before `a`; `correlation` is Pearson; `signal = demean_unit_gross(v)` over stocks with a finite `v`; reasons, tested in this order: `insufficient_history` (the bars the formula needs, one per session ending at `a`, are not all there), `non_finite` (`v` is not finite). The bars needed, the two ID forms, the edge results of the operators and the rules of `Alpha`: the table "The alpha operators, `alpha_value` and `Alpha`, exact" below (revision 7, D-225 to D-227) | S149-D19, S149-D22, S149-C11, S149-I02, S149-I03, S149-I06 |
| `gpa-v1` | `g_i = feature(i, "gpa", a)`; stocks in `financial` (`sic` from 6000 to 6999) are skipped: no entry in `signals` or `ineligible`, and not counted; `q = quintile(average_ranks(g))` over the stocks with a finite `g_i`; signal 1 for `q = 5`, -1 for `q = 1`, else 0; fewer than 5 ranked stocks gives signal 0 for each; reason `no_feature` (no point before `cut(a)`, or a value that is not finite). Exact rules: the table "`gpa-v1`, `lazy-prices-v1` and `sestm-v1`, exact" below (revision 7, D-228) | S163-D11, S163-F11, S163-X05, S163-D08, S163-R051 |
| `lazy-prices-v1` | `T` = the calendar month of the session after `a`; `m(p)` = the New York month of `p.available_at`. Revision 7 (D-224; `decisions.md` Q-R12; step H48): `f_i` = the newest `sim_cosine` point of stock i before `cut(a)` whose `m` is before `T`: the lookup `view.feature(i, "sim_cosine", before)` starts at `before = cut(a)` and is repeated with `before = p.available_at` while it returns a point `p` with `m(p) = T`. Eligible when `f_i` exists, `f_i.value` is finite and `m(f_i)` is `T-1`, `T-2` or `T-3`; `q` = quintile of `average_ranks` over the eligible stocks; signal 1 for `q = 5`, -1 for `q = 1`, else 0; fewer than 5 eligible gives 0 for each; reasons `no_feature`, `not_in_window`, in the order of the table "`gpa-v1`, `lazy-prices-v1` and `sestm-v1`, exact" below (D-229). As built by H35 at `9e66b9e` only the first lookup is made (6.20) | S165-X03, S165-X04, S165-X05, S165-D11, S165-R40 |
| `sestm-v1` | `p_i = feature(i, "sestm_score", a)`, used when its `period` is the text of `a` (`YYYY-MM-DD`) and its value is finite; any other stock is `no_feature`; scored = stocks with `p_i != 0.5`; `N = min(sestm_long_short, floor(scored / 2))`; the scored stocks are put in one order, value descending then symbol ascending: the first N get 1, the last N get -1, and every other stock with a `p_i` gets 0 (revision 7, D-230; this replaces "ties by symbol order"). Exact rules: the table "`gpa-v1`, `lazy-prices-v1` and `sestm-v1`, exact" below | S167-X15, S167-X16 |
| Feature `gpa` | Per stock and `period_end`: the `fundamental` records with `fiscal_period = "FY"` and concept `revenue`, `cost_of_revenue`, `assets`, each the row with the greatest `available_at`; `value = (revenue - cost_of_revenue) / assets`; `assets <= 0` or a missing concept gives no row; `available_at` = the maximum of the three; `period = period_end` | S163-D11, S163-F11, S163-X09, S163-X10 |
| Filing sanitiser | `strip_markup`: remove every `<table>` element whose share of digits among non-space characters exceeds 0.15, then `<script>` and `<style>` elements with their content, then every tag, then decode `&amp; &lt; &gt; &quot; &#39; &nbsp;`; then `clean` with `tools.doc_max_chars`. Exact rules: the table "`strip_markup`, exact" below this one | S165-R34, S165-C013, S165-I03 |
| Feature `sim_cosine` | Per `document` record of a filing with `form` `10-K` or `10-Q`: `D_1` = `term_counts(words(text))`; `D_2` = the same for the same stock's filing of the same form whose `period_end` lies 350 to 380 days earlier, the one with the greatest `available_at` before this filing's; `value = cosine(D_1, D_2)`; no `D_2` gives no row; `period` = the filing's `external_id`. The read, and where `form` and `period_end` come from: the table "Document readers, exact" below (revision 8, D-237) | S165-F01, S165-F02, S165-X03 |
| Headline sanitiser | `clean` with `agent.max_text_chars * 10`; exact duplicate: the same `text_sha256` and entity as an earlier document, stored with `duplicate_of`; `stale = 1` when `novelty < 0.75`, where `prior` = the entity's non-duplicate headline documents whose counting session is one of the five sessions before this one's. The read and the meaning of "an earlier document": the table "Document readers, exact" below (revision 8, D-237) | S167-F13, S167-C033 |
| `novelty` | `1 - max_j cosine(doc, prior_j)` on `term_counts(content_words(text))`; 1 when `prior` is empty; a `prior_j` with no cosine (either side empty) is skipped, so an empty `doc` gives 1 and a `prior` of empty documents gives 1 | S167-F13 |
| `clean` | (1) Decode with `String::from_utf8_lossy`. (2) Read the characters in order: a `char::is_whitespace` character is white space; any other character that is `char::is_control` or in the format list is dropped and neither adds a space nor splits a run (`a\u{0}b` gives `ab`; `a \u{200B} b` gives `a b`); every other character is kept. A run of white space between two kept characters becomes one space; white space before the first or after the last kept character is removed. (3) `truncated` is true exactly when the result of (2) holds more than `max_chars` characters; the text is its first `max_chars` characters. (4) A space left at the end by the cut is removed. `max_chars = 0` gives the empty text. Format list: U+00AD, U+061C, U+180E, U+200B to U+200F, U+202A to U+202E, U+2060 to U+2064, U+2066 to U+206F, U+FEFF, U+FFF9 to U+FFFB, U+E0000 to U+E007F. Revision 8 (as built by T12 and T13; D-238): each range includes both of its ends and every code point between them is dropped, 160 code points in all; a character of Unicode category Cf outside the list is kept (U+0600, U+1D173). The cut of (3) may fall inside a word: `clean(b"abc def", 6)` gives `abc de` with `truncated == true` | D-136, D-167 |
| `words` | Lower-case the text; a word is a maximal run of `a-z` of length at least 2 | S167-X09, S167-X11 |
| `STOP_WORDS` | The 4 words the digest names (`and`, `the`, `is`, `are`) plus `a an of to in on for with by at from as or be was were it this that` | S167-X11 |
| `sestm_fit` | Input: n articles `(d_i, y_i)`. `k_j` = articles holding word j (count above 0); `f_j` = share of those with `y_i > 0`; `kappa` = the `kappa_quantile` quantile of `k_j` over words, by linear interpolation; candidates `k_j >= kappa`; the `words_per_side` candidates with the greatest `f_j >= 1/2` and the `words_per_side` with the least `f_j <= 1/2`, excluding `f_j = 1/2`, ties by word order; `p_i = rank(y_i) / n` over all n articles by the rule of 6.5 `average_ranks`, private copy (D-204); `s_i` = the summed count of the selected words in article i, articles with `s_i = 0` dropped; `d~_i = d_i / s_i`; `O = D W' (W W')^-1` with `W = [p; 1 - p]` over the kept articles; negative entries of `O` set to 0; each column divided by its sum. Too few articles, a non-finite label or a singular `W W'` is an error. The quantile, the word order, the singularity test and the order of the refusals: the table "`sestm_fit`, exact" below (D-205) | S167-F05, S167-F06, S167-D09, S167-F10, S167-F23, S167-F24, S167-X23, S167-C012 |
| `sestm_score` | `p = argmax over [0.001, 0.999] of s^-1 sum_j d_j log(p O+_j + (1 - p) O-_j) + lambda log(p (1 - p))` by golden-section search until the bracket is at most `1e-6` wide; the score is the midpoint of the final bracket; `s` = the summed count of the model words in the document; words with `O+_j = O-_j = 0` are skipped in the sum over j and counted in `s`. Exact: the table "`sestm_score`, exact" below (D-206) | S167-F25, S167-R054 |
| Feature `sestm_score` | Per stock and session t: the non-duplicate headline documents tagged with exactly one configured stock whose counting session is t; model = `text_model_before("sestm", t)`; `value` = the mean of `sestm_score` over those with a score; none gives no row; `available_at` = the maximum over the documents and the model's `created_at`; `period = t`. The read: the table "Document readers, exact" below (revision 8, D-237) | S167-X01, S167-X06, S167-X15 |
| SESTM training set | Documents as above with counting session t and a close on `t-2` and `t+1`, where `t+1` is before the fit session; `y = c(t+1) / c(t-2) - 1`. A fit is due when no model exists or the latest model's `fitted_through` is in an earlier month than the session, and the set holds at least `tools.sestm_min_articles`. The read: the table "Document readers, exact" below (revision 8, D-237) | S167-X04, S167-X06 |
| `regime` | `R_t = c(t)/c(t-1) - 1` for the last 504 sessions through the bundle session; zero-mean Gaussian, precision with a Gamma(shape `a`, rate `b`) prior; run `r` holds `nu_r = a + r/2`, `chi_r = b + sum x^2 / 2`; predictive `pi_r(x)` = Student-t with `2 nu_r` degrees of freedom and scale `sqrt(chi_r / nu_r)`; hazard `H = 1/lambda`; `P(r_0 = 0) = 1`; growth `P(r+1, x_1:t) = P(r, x_1:t-1) pi_r (1 - H)`; changepoint `P(0, x_1:t) = sum_r P(r, x_1:t-1) pi_r H`; normalise each step; drop the largest run lengths whose total mass is under `tail_mass = 1e-4`, then renormalise. Tail drop, exact (D-179): after normalising, run lengths are removed from the largest downward while the mass already removed plus the mass of the next candidate is strictly under `tail_mass`; run length 0 is never removed; `tail_mass = 0` removes nothing. Domain (D-179): at least one return (else `StatsError::TooFewObservations`); every return finite; `lambda` finite and at least 1, so `H` is in (0, 1]; `a` and `b` finite and greater than 0; `tail_mass` in [0, 1); each other case is `StatsError::OutOfDomain`. Order of the checks (D-193, as built by M25): an empty slice returns `TooFewObservations` whatever the parameters; the `OutOfDomain` rules follow, and when several are broken the variant is fixed and its message text is not an interface. A finite input inside the domain whose `p_run_under_5`, `expected_run_length` or `predictive_vol` is not finite (the square of a return overflows, as for the returns `[0.01, 1e155]`; a subnormal `b`, as for `1e-320`) returns `OutOfDomain`. Output, the fields of `RunLengthSummary` after the last return: `n` = the number of returns; `map_run_length` = the run length of greatest probability, the smallest on a tie; `p_run_under_5 = sum_{r < 5} P(r)`; `expected_run_length = sum_r r P(r)`; `predictive_vol = sqrt(252 * sum_r P(r) chi_r / (nu_r - 1))` over runs with `nu_r > 1`, with `P(r)` not renormalised over those runs (no such run gives 0) | S143-D03, S143-X01, S143-F03, S143-F04, S143-F06, S143-F13 to S143-F23, S143-C01, S143-C05, S143-R25 |
| `vol_state` | `ewma` = the landed `estimate_risk` volatility; `rv_month = sqrt(12 * (22 / J) * sum_{j=1..J} r_j^2)` over the J daily returns of the last complete calendar month; `scale_target = sizing.target_vol / ewma`; `scale_inverse_variance = 1 / (rv_month^2)`. Information only | S122-F02, S122-C19, S139-F02, S82-F24, S82-F05 |

`strip_markup`, exact (D-190: as built by T02 and fixed in its review; the closing tag from step T15, D-186). S165 states the 15% rule and no parsing rule.

| Item | Rule |
| --- | --- |
| Order of work | (1) numeric tables, (2) `script` elements, (3) `style` elements, (4) every remaining tag, (5) entities. Each pass reads the output of the pass before it. So the digit share of a table counts the text of a script inside it; `&lt;b&gt;` gives the text `<b>`; `&amp;lt;` gives `&lt;` (one decoding pass) |
| Names | `table`, `script`, `style` are matched in any ASCII case |
| Opening tag | `<name` followed by `>`, `/`, a white-space character or the end of the text. `<tablet>` is not a table. `<table/>` is an opening tag |
| Closing tag | As built by T02: exactly `</name>`. From T15: `</name`, zero or more white-space characters (`char::is_whitespace`), then `>`. `</name x>`, `</ name>` and `</namex>` are not closing tags |
| Element end | A `table` ends at its own closing tag: each `<table` opening nested in it needs its own closing tag first. A `script` or `style` ends at the first closing tag of its name |
| Unclosed element | A `table`, `script` or `style` opening with no closing tag drops the rest of the text, whatever the digit share: `<table` at the very end, `<table border=1` with no `>`, `<table>` never closed, `<script`, `<style>p{}` |
| Digit share | Over the table's text after its tags are removed and the six entities decoded. `digits` = ASCII digits; `non_space` = characters that are not `char::is_whitespace` (a decoded `&nbsp;` is white space). The table is dropped when `digits * 100 > non_space * 15`, in integers: exactly 15% (3 of 20) is kept, 3 of 19 is dropped, a table with no text is kept |
| Kept and dropped tables | A kept table loses its tags in pass (4) and keeps its text; each table nested in a kept table is judged on its own. A dropped table is dropped whole, with the tables nested in it |
| What a removal leaves | One space for each dropped table, each `script` element, each `style` element and each removed tag (`a<br>b` gives `a b`). `clean` collapses the spaces; a test compares after `clean` unless it states the raw text |
| Tag | From `<` to the next `>`. A `<` with no later `>` drops the rest of the text: `a < b` gives `a`, `a < b > c` gives `a c` (both after `clean`). Valid HTML writes `&lt;` (`decisions.md` Q-R6) |
| Entities | Exactly six: `&amp;` to `&`, `&lt;` to `<`, `&gt;` to `>`, `&quot;` to `"`, `&#39;` to `'`, `&nbsp;` to U+00A0, which `clean` then reads as white space. Names are case-sensitive: `&AMP;` is kept as written. Any other `&` text is kept as written (`&unknown;`, `&#x27;`, `&#160;`, `&rsquo;`) |
| `SANITIZER_VERSION` | Stays 1 through T15: no document row is stored before chain `data-derive`, which is after `text-markup-close` |

Document readers, exact (revision 8; D-237; `decisions.md` "Revision 8"). Each row but the first three specifies code not yet built (steps G46, G48, G51, G52, U13). `cut(d)` is `session_cut(d)`.

| Item | Rule |
| --- | --- |
| Read | Each reader of this table calls `Store::documents_of` (6.3 "Scoped document read, exact"). None calls `documents_before`, which returns no entity and no record field |
| Reader rule | Among the rows returned, per `document.record_id` only the row of the greatest `sanitizer_version` is used. With `known_by` set that is the greatest version computed at or before it. `SANITIZER_VERSION` is 1 (6.4), so a record has one row until a later version exists. The owner may overturn |
| Window of a counting session | The documents whose counting session is `t` (6.1 `counting_session`) are those with `cut(t') <= available_at < cut(t)`, `t'` being the session before `t` in the stored calendar: `available_from = Some(cut(t'))`, `cut = cut(t)`. When the calendar holds no session before `t`: `available_from = None` |
| Headline sanitiser (`derive`; step G46; R-735) | For a headline record of entity `e` with `available_at` `A`: `kind = Headline`, `entity = Some(e)`, `available_from = None`, `cut = A`, `known_by = None`. "An earlier document" is a row of this read: a headline document of the same entity that became available strictly before `A` (ST-36), so two headlines of one `available_at` are not duplicates of each other. `prior` of `novelty` = the rows without `duplicate_of` whose counting session is one of the five sessions before the headline's |
| Feature `sim_cosine` (`derive`; step G48; R-729) | For the filing document `D_1` whose record has the entity `e` and the `available_at` `A`: the candidates of `D_2` are the rows of `kind = Document`, `entity = Some(e)`, `available_from = None`, `cut = A`, `known_by = None`; "the greatest `available_at` before this filing's" is the last matching row. `ScopedDocument.external_id` is that of the filing record (R-786) and is the feature's `period`. `form` and `period_end` are fields of the `filing` record with the same `external_id` and entity, read through `records_before` with `kind = Filing`: R-786 names the `external_id`, the entity and the `published_at` that a `document` record takes from its filing record, and no field |
| Feature `sestm_score` (`derive`; step G51; R-730) | For the session `t`: `kind = Headline`, `entity = None`, the window of the counting session `t`, `known_by = None`. The tag of a headline is read from `ScopedDocument.fields_json` (R-730: the field `symbols`) |
| SESTM training set (`fit_sestm_if_due`; step G52; R-731) | `kind = Headline`, `entity = None`, `available_from = None`, `cut = cut(u)`, `known_by = None`, `u` being the second session before the fit session: a row then has a counting session `t` on or before `u`, so `t+1` is before the fit session. No such session `u`: no article |
| Bundle `headlines` (`load_inputs`; step U13; R-827) | `kind = Headline`, `entity = None`, the window of the counting session `session` (so `cut = cut_at`), `known_by = Some(created_at)`. After the reader rule the rows with `duplicate_of` set are dropped; `symbol` is `ScopedDocument.entity`. Revision 11 (D-262, `decisions.md` Q-R21): `ScopedDocument` carries no `backfilled`; the flag of a row is that of its record, read as 6.9 "`BundleInputs`, filled" states |

`sestm_fit`, exact (D-204, D-205, D-207: as built by T08 and T10 at `028aad9`). S167 states eq.(5), eq.(7), eq.(A.1), eq.(A.2) and no quantile rule, no tie rule, no word order, no tolerance and no refusal.

| Item | Rule |
| --- | --- |
| Order of the refusals | The first that applies is returned. (1) A `y_i` that is not finite: `NonFinite`. (2) n < 10: `TooFewArticles`. (3) 0 or 1 kept article: `TooFewArticles`. (4) Singular `W W'`: `Singular`. (5) Fewer than 10 kept articles: `TooFewArticles`. So nine articles with a NaN label give `NonFinite`; ten or more articles with no selected word give `TooFewArticles` by (3); ten articles with equal labels, five of them kept, give `Singular` by (4) |
| Word included | Article i includes word j when its count is above 0; a key with the count 0 is as an absent key |
| Positive label | `y_i > 0`; a label of 0 is not positive |
| `kappa` | Over the m words included in at least one article, candidates or not: sort `k_j` ascending as `x_0 .. x_{m-1}`; `pos = kappa_quantile * (m - 1)`; `lo = floor(pos)`; `hi = min(lo + 1, m - 1)`; `kappa = x_lo + (pos - lo) * (x_hi - x_lo)`; m = 0 gives 0. Callers pass `kappa_quantile` in [0, 1) (6.2); the result for another value is not an interface |
| Candidates | `k_j >= kappa` and `f_j != 1/2`, tested in integers (`2 * positives != k_j`) |
| Sides | Plus: `f_j > 1/2`, greatest first. Minus: `f_j < 1/2`, least first. Equal `f_j`: ascending byte order of the word. A side takes its first `words_per_side` candidates, or all of them when it has fewer. `words_per_side = 0` selects no word, so refusal (3) |
| `model.words` | The selected words of both sides in ascending byte order, whatever the side; `o_plus[j]` and `o_minus[j]` belong to `words[j]`; the three vectors have one length |
| `p_i` | `average_ranks(y)_i / n` over all n input articles, kept or not: 1-based ascending ranks, tied labels share the mean of the ranks they span. The function is a private copy in `sestm.rs` (D-204) |
| `s_i`, kept articles | `s_i` = the sum of the counts of the selected words in article i (S167-F24 "total counts"), not the number of distinct words; an article is kept when `s_i > 0` |
| Singular | With `a = sum p_i^2`, `b = sum p_i (1 - p_i)`, `c = sum (1 - p_i)^2` over the kept articles: singular when `abs(a c - b^2) <= 1e-12 * a * c` |
| `O` before clipping | Row j: `O+_j = (x_j c - z_j b) / det`, `O-_j = (z_j a - x_j b) / det`, with `x_j = sum d~_ij p_i`, `z_j = sum d~_ij (1 - p_i)`, `det = a c - b^2`. Each column sums to 1, because each `d~_i` sums to 1; so each clipped column sums to at least 1 and the division is defined. Not a public interface (D-207): the values of R-797 before clipping are asserted by the unit test inside `crates/text/src/sestm.rs` |
| `lambda` | `sestm_fit` does not read `p.lambda` |

`sestm_score`, exact (D-206: as built by T09 at `028aad9`).

| Item | Rule |
| --- | --- |
| Terms | The model words whose count in `doc` is above 0. `s` = the sum of those counts, including a word with `O+_j = O-_j = 0` (S167-F25 "total count of words from S") |
| `None` | Exactly when `s = 0`: an empty document, a document of other words, a model word with the count 0 |
| Likelihood | The sum over the terms with `O+_j != 0` or `O-_j != 0`, divided by `s` |
| Search | Golden-section on `[0.001, 0.999]`: each step keeps the share 0.6180339887498948 of the bracket, until `upper - lower <= 1e-6`; on equal objective values the lower part is kept; the result is `(lower + upper) / 2` |
| Tolerance | `1e-6` is the bracket width, so the result lies within `5e-7` of the maximiser of the bracket. R-798 compares within `1e-5` |
| Zero-column words | A document whose model words all have `O+_j = O-_j = 0` has the objective `lambda log(p (1 - p))` and scores 0.5 within `5e-7` for `lambda > 0` (6.2: `tools.sestm_lambda` is greater than 0). Only a model built by hand holds such a word: a word that `sestm_fit` selects occurs in a kept article, so one of its two entries is above 0 |

`non_finite`, exact (D-208, D-209, D-211). The reason text is `non_finite`. The order is the order in which the reasons of one symbol are tested.

| Tool | Closes tested | `non_finite` when | Order for one symbol | State |
| --- | --- | --- | --- | --- |
| `tsmom-v1` | None | Never (precondition of the row `tsmom-v1`) | `insufficient_history` only | Landed, unchanged |
| `tsmom-combo-v1` | The closes of the symbol and of the risk-free symbol on `a`, `e_1`, `e_3`, `e_12`: each date the calendar holds, each close that exists | One of them is not finite or is `<= 0`: NaN, an infinity, 0, a negative number | `non_finite` before `insufficient_history`: a symbol with a bad close and a missing close is `non_finite`. A bad risk-free close makes every universe symbol `non_finite`, and the call returns `Ok` with no signal | As built by H22 |
| `sma10-v1` | The ten closes `P_0 .. P_9` | One of them is not finite. A zero or negative close is used as a number | `insufficient_history` before `non_finite`: a symbol with a missing close and a NaN close is `insufficient_history` | As built by H23 |
| `trend-ema-v1` | The K + 1 closes `p_0 .. p_K` | One of them is not finite. A zero or negative close is used as a number | `insufficient_history`, then `non_finite`, then `zero_vol` | Step H24 |
| `xsmom-v1` | `c(e_1)`, `c(e_12)` | One of them is not finite or is `<= 0` | `insufficient_history`, then `non_finite`. An ETF with a reason is not ranked and does not count in N | Step H25 |

For each of the four new tools of this table an `asof` that is not a session returns `StrategyError::NotASession(asof)` whatever the closes; in `trend-ema-v1` the check of `trend_ema_months = 0` comes first (revision 6, D-216). `erc-v1` and `pairs-ggr-v1` hold no session check; built through `registry::build` they return `NotASession` from the wrapper (6.5, D-222). A symbol with a reason is in `ineligible` only. In `tsmom-combo-v1` the errors of `Tsmom` (`NotASession`, `MissingRiskFree`) are returned unchanged.

`trend-ema-v1` and `xsmom-v1`, exact (revision 6; D-216, D-217: as built by H24 and H25 at `c515d74`). S132 states eq. F01 and no order of the sums; S134 states no result for a zero denominator.

| Item | Rule |
| --- | --- |
| `TrendEma::new(ctx)` | Reads `ctx.calendar`, `ctx.params.trend_ema_alpha`, `ctx.params.trend_ema_months`; no check |
| Order of the checks of `TrendEma::signals` | (1) `trend_ema_months = 0`: `StrategyError::Invalid`, whatever `asof`; the variant is pinned and its message text is not an interface. (2) `asof` not a session: `NotASession(asof)`. (3) Per symbol, the reasons in the order of "`non_finite`, exact" |
| Raw weights | `r_1 = alpha`; `r_k = r_(k-1) * (1 - alpha)` for k = 2..K |
| Sums | `R = sum r_k`, `A = sum r_k p_k`, `V = sum r_k abs(p_(k-1) - p_k)`, each added left to right from k = 1; `ref = A / R`; `sigma = V / R`: each sum is divided once by `R`, and no weight is normalised on its own. For the first case of R-808 this order gives `ref = 96.42857142857143` and `sigma = 9.285714285714286`; weights normalised one by one give `ref = 96.42857142857142`, for which the `p_0 = ref` case of R-808 would not be 0 |
| Sign | `zero_vol` exactly when `sigma == 0`; `s = (p_0 - ref) / sigma`; signal 1 for `s > 0`, -1 for `s < 0`, else 0 |
| `p_0 = ref` | The case of R-808 keeps the literal `96.42857142857143`. A case free of rounding (R-926): `alpha = 0.5`, K = 3, `p_1 = 100`, `p_2 = 90`, `p_3 = 120`: `A = 87.5`, `R = 0.875`, `ref = 100` exactly |
| `trend_ema_alpha` | No guard: 6.2 gives the open interval (0, 1) (R-706). Outside it the result is not an interface |
| `params_canonical` of `TrendEma` | `alpha=<alpha>;months=<months>`, both by `{}` of Rust: `alpha=0.5;months=3` |
| `xsmom-v1`, zero denominator | `signal = demean_unit_gross(rank)` (6.5). With every rank equal the sum of the absolute deviations is 0 and every eligible ETF gets 0: two or more ETFs of equal `MOM`, or one ETF |
| `params_canonical` of `XsMom` | `from_month=12;to_month=2`, constant. The two numbers are the month numbers of S134-D009 "MOM2-12", counted back from the signal month; the return they name runs from the close of `e_12` to the close of `e_1` |

`erc_weights` and `erc-v1`, exact (revision 6; D-146, D-214, D-215: as built by H26 and H27 at `2ebb112`).

| Item | Rule |
| --- | --- |
| Precondition of `erc_weights` | `cov` is square (`cov.len()` rows of that length), every entry is finite, every diagonal entry is greater than 0 |
| Empty matrix | `weights` empty, `converged == true` |
| 1 by 1 matrix inside the precondition | `[1]`, `converged == true` |
| Not square, or an entry not finite | Tested before the first update: the fallback, `converged == false`, `weights.len() == cov.len()`. `[[1, 0, 0], [0, 4, 0]]` and the ragged `[[1], [0, 4]]` both give `[2/3, 1/3]` |
| Update | One update from `x`: `v = Sigma x`; `q = x' v`; `beta_i = v_i / q`; a `beta_i` that is not finite or is `<= 0` ends in the fallback; `y_i = sqrt(x_i / beta_i)`; the new `x_i = y_i / sum_j y_j`; a new weight that is not finite ends in the fallback |
| Stop | After each update `step = max_i abs(new x_i - x_i)`; `step < 1e-10` returns the new weights with `converged == true`. This is the only path with `converged == true` for a matrix that is not empty |
| Cap | 500 updates with no stop: the fallback. `[[4, 1, -3], [1, 9, -1], [-3, -1, 9]]` reaches the cap and returns `[3/7, 2/7, 2/7]`, `converged == false` |
| Fallback | `sigma_i = sqrt(cov[i][i])`; `x_i = sigma_i^-1 / sum_j sigma_j^-1`, computed as written, with no guard. For a diagonal entry that is zero, negative, not finite or absent (a row shorter than its index) the weights are not an interface. `erc-v1` cannot reach such an entry: `estimate_risk` holds a symbol only with a finite volatility greater than 0, and the covariance of a series with itself is that volatility squared |
| Two assets | Inside the precondition with `beta_i > 0`: `x_i` proportional to `sigma_i^-1` whatever the correlation. Volatilities 0.1 and 0.3 with correlation 0.5 give `[0.75, 0.25]` within `1e-8`, `converged == true` |
| Matrix of `erc-v1` | The symbols of `risk.vols` in symbol order; entry (x, y) is `risk.cov[(x, y)]`; a pair that `risk.cov` lacks is read as NaN, so `erc_weights` falls back (D-215). The landed `estimate_risk` documents that `cov` holds every ordered pair of eligible symbols; no test reaches the NaN (8.4) |
| No eligible symbol | `signals` empty; `ineligible` as `estimate_risk` gives it |
| Session | `Erc` holds no calendar and makes no session check: for a date that is not a session `signals` returns `Ok` with `asof` as given and the signals of the closes on or before it. Through `registry::build`: `NotASession` (D-222) |
| Fixture of R-811 | `VolParams { com_days: 1e12, annualization: 261, min_obs: 20, max_obs: 300 }`: with that centre of mass the EWMA weights are equal within rounding, so the three-ETF covariance of R-811 is proportional to `[[1, 0, 1], [0, 4, 4], [1, 4, 6]]` (with `com_days = 60` its entries differ from that matrix by up to 2%). The two-ETF signals are 1 within `1e-6` because two eligible assets with positive betas get `x_i` proportional to `sigma_i^-1` (row "Two assets"); the committed test of H27 uses the same parameters for both cases |
| Tolerances | `1e-8` for the converged weights and risk contributions (R-810); `1e-12` for the fallback, a closed form; `1e-6` for the signals of `erc-v1` (R-811) |

`select_pairs`, `pair_position` and `pairs-ggr-v1`, exact (revision 6; D-218 to D-220: as built by H28, H29 and H30 at `79ae9aa`, except the coverage rule, which is the review fix of H30). S169 states the rule of 5.1.1 and no rule for missing data.

| Item | Rule |
| --- | --- |
| `select_pairs`, result | Every pair of two keys, `(first, second)` with `first < second`; ordered by SSD ascending, then by `first`, then by `second`; the first `count` pairs. `count = 0`, the empty map and a map of one key give the empty list |
| `select_pairs`, precondition | Index vectors of one length, every value finite. Unequal lengths: the SSD is the sum over the leading elements, as many as the shorter vector holds; A `[1, 1.1]` and B `[1, 1.1, 5]` have SSD 0. Where a pair with a non-finite SSD is placed is not an interface |
| `pair_position`, one element | With `dev = S - mu` and the position before the element: (1) an open 1 closes when `dev <= 0`; an open -1 closes when `dev >= 0`. (2) A position that is flat after (1) opens 1 when `dev > entry * sd` and -1 when `dev < -(entry * sd)`. So the element that closes a position may open the opposite one: `[2.5, -2.6]` with `mu = 0`, `sd = 1`, `entry = 2` gives -1. Exactly at the band nothing opens; exactly at the mean an open position closes |
| `pair_position`, result | The position after the last element: 1 when open above the mean (the first symbol is rich), -1 when open below, 0 when flat; the empty list gives 0 |
| `pair_position`, NaN | A NaN element changes nothing, every comparison being false: `[2.5, NaN]` gives 1, `[NaN, 2.5]` gives 1, `[2.5, NaN, -0.1]` gives 0, `[NaN]` gives 0. A NaN `mu` never opens: 0 |
| `pair_position`, `sd` | `sd` that is not finite (NaN, an infinity) or is `<= 0`: 0 whatever the spreads |
| `pair_position`, `entry` | 6.2 gives `tools.pairs_entry_sigmas > 0` (R-706). A value that is not finite or is `<= 0` is not an interface |
| Half-year | `H` = 1 January for an `a` of January to June, 1 July for an `a` of July to December, of the year of `a`. `d0` = the first session in `H..=a`. The first session of January and of July starts a period: a position open at the last session of June is not carried, and at `a = d0` every `S` is 0 |
| Formation window | `W` starts at `H` minus 12 calendar months; `F` = the sessions from that day up to the day before `d0` |
| Coverage (D-219) | Covered when the first session of `F` lies in the calendar month of the first day of `W` (same year, same month). `F` empty, `F` not covered, or no session in `H..=a`: `Ok` with no signal and every universe symbol `insufficient_history`. With a calendar of weekdays from 2023-01-03: `a` 2024-03-28 has `W` from 2023-01-01 and is covered; `a` 2023-12-29 has `W` from 2022-07-01 and the first session of `F` on 2023-01-03, so it is not covered; `a` 2023-06-30 has an empty `F`. A calendar that starts on 2023-01-31 is covered for `a` 2024-03-28; one that starts on 2023-02-01 is not. As committed at `79ae9aa` a partial `F` was used as it is (6.19) |
| Eligible | A close on every session of `F` and on `d0`. Any other universe symbol is in `ineligible` as `insufficient_history`, has no signal and is in no pair |
| `mu`, `sd` | Mean and sample standard deviation (divisor: the number of sessions of `F` minus 1) of `P_it - P_jt` over `F`; one session gives `sd = 0`; a pair with `sd = 0` stays flat |
| Spread list | `S_t` for the sessions of `d0..=a` in order; a session on which either leg has no close is left out of the list of that pair, and the pair keeps its position over it (D-220) |
| Close at the mean | An open position closes at the formation mean `mu`, not at 0. In the fixture of R-814 the first formation close of B is 100.1 (+0.1%), so `mu > 0`, and A back at B's level (`S = 0`) closes the pair. With B starting at -0.1%, `mu < 0` and `S = 0` leaves the pair open |
| Signal | Every eligible symbol starts at 0; a pair (i, j) with position `p` adds `-p` to i and `p` to j; `signal = sum / max(pairs_count, 1)`. `pairs_count = 0` selects no pair and gives 0 for every eligible symbol; 6.2 gives 1 to 100 |
| Reasons | `insufficient_history` only. No `non_finite` (D-220): the precondition is closes that are finite and greater than 0, which `StoreView` guarantees because a stored close is a `Price` (precedent D-211); outside it the result is not an interface |
| Session | `PairsGgr` makes no session check: for a date that is not a session `signals` returns `Ok` with `asof` as given and the result of the sessions through it. Through `registry::build`: `NotASession` (D-222) |
| `params_canonical` | `pairs=<pairs_count>;entry_sigmas=<pairs_entry_sigmas>`, both by `{}` of Rust: `pairs=1;entry_sigmas=2` |
| Comparison in tests | A signal is compared within `1e-9` (ST-28), also when its value is 1, -1 or 0 |
| `close_on` | Each of `tsmom.rs`, `combo.rs`, `trend_ema.rs`, `xsmom.rs`, `pairs.rs` holds its own private `close_on` (the adjusted close on exactly the date, if there is one); no shared helper (D-221) |

The alpha operators, `alpha_value` and `Alpha`, exact (revision 7; D-225 to D-227: as built by H31, H32 and H33 at `f132434`). S149 defines each operator in one line and `returns` as "daily close-to-close returns" (S149-I02); the text of S149-D17 to S149-D35 is in `docs/reference/digest/sources/S149.md`.

| Item | Rule |
| --- | --- |
| Series | Oldest first; the last value is that of the signal date. "The past d days" are the last `d` values, the last one included |
| Precondition | Every value is finite; for `returns` the close before the last is greater than 0. `StoreView` meets it (precedent D-211) |
| `delay(x, d)` | The value `d` places before the last, `x[len - 1 - d]`: `delay(x, 0)` is the last value. `None` for `d >= len`, so for every `d` on the empty series |
| `delta(x, d)` | The last value minus `delay(x, d)`: `delta(x, 0) = 0`. `None` for `d >= len` |
| `sum`, `ts_min`, `ts_max` | Over the last `d` values. `None` for `d = 0` and for `d > len`. A window of one repeated value `c` gives `c` in `ts_min` and `ts_max` and `d * c` in `sum` |
| `correlation(x, y, d)` | Pearson over the last `d` values of each series; the two series may differ in length. `None` for `d = 0`; for `d` above either length; when either window holds one value repeated, so always for `d = 1`; and when the product of the two sums of squared deviations is not greater than 0 |
| `sign(x)` | 1 for `x > 0`, -1 for `x < 0`, 0 for `x == 0`, which holds for `-0.0` too |
| `returns(close)` | `(c_last - c_prev) / c_prev` over the last two closes; `None` for fewer than two closes |
| Outside the precondition | Pinned as built (R-934) and not a guarantee to a caller: `returns` over a previous close of 0 is an infinity, or NaN when the last close is 0 as well; `ts_min` and `ts_max` skip a NaN and give NaN only for a window of NaN alone; `sum`, `delta` and `delay` return a NaN they read; `sign(NaN)` is NaN, and the sign of an infinity is 1 or -1; `correlation` with a NaN in either window is `None` |
| `alpha_value`, `id` | The bare formula number of three digits: `006`, `009`, `012`, `023`, `101`. Any other text gives `None`, the tool ID `alpha101-006-v1` included |
| `alpha_value`, bars needed | `006`: 10. `009`: 6, the six closes of five changes. `012`: 2. `023`: 20. `101`: 1. Fewer bars give `None`. More bars are allowed, and only the last ones are read |
| `006`, undefined correlation | With 10 or more bars and a `correlation` of `None` (the ten opens equal, the ten volumes equal, or a NaN among them): `Some(NaN)`, not `None`. `Alpha` then reports `non_finite`, not `insufficient_history` |
| `009`, comparisons | `0 < ts_min` and `ts_max < 0` are strict: five changes whose least is 0, or whose greatest is 0, give `-d` |
| `023`, comparison | `sum(high, 20) / 20 < high` is strict: twenty equal highs give 0 |
| `101`, divisor | `(high - low) + 0.001`, as S149-F118 prints it. `high == low` divides by 0.001. `high - low = -0.001` divides by 0: the value is NaN or an infinity, `non_finite` |
| `Alpha::new(id, ctx)` | `id` is `alpha101-<number>-v1` with one of the five numbers; any other text returns `StrategyError::Invalid`. The variant is pinned and its message text is not an interface. `id()` returns `id` as passed |
| Order of the checks of `Alpha::signals` | (1) `asof` is not a session of `ctx.calendar`: `NotASession(asof)`. (2) Per universe symbol: `insufficient_history`, then `non_finite` |
| `insufficient_history` | `bars = view.adj_bars(symbol, asof, needed)`. The reason holds when `bars` is empty, holds fewer than `needed` bars, or its dates are not exactly the sessions of `ctx.calendar` from the date of its first bar through `asof`. So it holds for a stock with no bar on `asof`, for a session inside the window without a bar, and for a bar on a date that is not a session |
| `non_finite` | Tested on the value of the formula only, after `insufficient_history`: the value is NaN or an infinity. There is no guard on the fields read (D-227): a field that is not finite and that the formula does not read changes nothing (`volume` for `101`); one that it reads gives `non_finite` exactly when it makes the value not finite |
| Signals | `demean_unit_gross` (6.5) over the symbols without a reason. One such symbol, or equal values: 0 for each. The empty universe: `Ok`, both maps empty. Bars after `asof` are not read |
| Kind | `Alpha::signals` holds no check of the kind. Through `registry::build` only the symbols of `ctx.stocks` reach it (6.5, R-822) |
| Comparison in tests | The committed tests of H31 to H33 compare within `1e-12`; a pin test compares a finite value within `1e-9` and tests a NaN with `is_nan()` and an infinity with `is_infinite()` and its sign (section 10) |

`gpa-v1`, `lazy-prices-v1` and `sestm-v1`, exact (revision 7; D-224, D-228 to D-230: as built by H34, H35, H47 and H36 at `9e66b9e`, except the row "`lazy-prices-v1`, report read", which step H48 builds).

| Item | Rule |
| --- | --- |
| Precondition, all three | A feature value is finite: `put_features` refuses any other (R-718), so `StoreView` returns none. A value that is not finite comes only from a `MemoryView` of a test and is treated as the rows below state |
| Order of the checks, all three | (1) `asof` is not a session of `ctx.calendar`: `NotASession(asof)`; the check of the wrapper (D-222) stays as well. (2) `session_cut(asof)` is `None`: `StrategyError::Invalid`; 16:00 New York exists on every date, so no test reaches it (8.4). (3) `lazy-prices-v1` only: no session after `asof`: `StrategyError::Invalid`. (4) Per universe symbol, the reasons |
| Empty universe, all three | `Ok`, both maps empty |
| `gpa-v1`, financial | A universe symbol in `ctx.financial` is dropped before the lookup: it has no entry in either map, with or without a `gpa` point, and does not count toward the 5 |
| `gpa-v1`, `no_feature` | No `gpa` point with `available_at < cut(a)`, or the newest such point has a value that is NaN or an infinity. Only the newest point before the cut is read; its `period` is not read |
| `gpa-v1`, ranks | `average_ranks` over the stocks that are left, then `quintile(rank, n)` (6.5): equal values share the mean rank. A zero or negative value is ranked as a number. A stock with `no_feature` does not count in `n`. `n < 5`: each of the n gets 0 |
| `lazy-prices-v1`, trade month | `T` = the calendar month of `ctx.calendar.next_session(asof)`. No session after `asof`: `Err(StrategyError::Invalid)`, variant pinned, message text not an interface. An `asof` that is not a session returns `NotASession`, also when no session follows it |
| `lazy-prices-v1`, month of a point | `m(p)` = the year and month of `new_york_date(p.available_at)` |
| `lazy-prices-v1`, report read (D-224; step H48) | `p = view.feature(i, name, cut(a))`; while `p` exists and `m(p) = T`: `p = view.feature(i, name, p.available_at)`. A point of month `T` is skipped whatever its value. `m(p)` is never after `T`: `p.available_at < cut(a)`, and `a` lies before the session that names `T`. The lookup ends, because each call returns a point strictly earlier than the last (6.1 `HistoryView::feature`) |
| `lazy-prices-v1`, reasons | Tested in this order: (1) the first lookup returns no point: `no_feature`; (2) every point before `cut(a)` lies in month `T`: `not_in_window`; (3) the value of the point read is not finite: `no_feature`; (4) the month of the point read is not `T-1`, `T-2` or `T-3`: `not_in_window`. A NaN released before the window is therefore `no_feature` |
| `lazy-prices-v1`, within a trade month | For the signal dates that lie in month `T` and have their next session in `T`, the point read of a stock is the same on one view: every point with `m` before `T` precedes each of their cuts (S165-X05) |
| `lazy-prices-v1`, financial | `ctx.financial` is not read: S165 and D-150 name no exclusion |
| `lazy-prices-v1`, ranks | As `gpa-v1`, over the eligible stocks; "fewer than 5" counts eligible stocks only |
| `sestm-v1`, point read | `p = view.feature(i, "sestm_score", cut(a))`, the newest point before the cut. It is used when `p.period == a.to_string()`, the ISO date `YYYY-MM-DD` that `derive` writes (R-730), compared as text. A newer point of another period hides an older point of period `a`: `no_feature` |
| `sestm-v1`, `no_feature` | No point before the cut, a point of another period, or a value that is NaN or an infinity. Such a stock has no signal and is not scored |
| `sestm-v1`, neutral | A value `== 0.5`: signal 0, no reason, not scored. There is no tolerance band (precedent D-216): `0.5 + 1e-9` is scored |
| `sestm-v1`, N | `N = min(sestm_long_short, floor(scored / 2))`. `sestm_long_short = 0` gives N = 0 and signal 0 for every stock without a reason; 6.2 gives at least 1 |
| `sestm-v1`, order | One order of the scored stocks: value descending (`f64::total_cmp`), then symbol ascending. The first N get 1 and the last N get -1; `2 N <= scored`, so no stock is on both sides. Among equal values the lesser symbols are taken long first and the greater symbols short first: the values 0.6, 0.6, 0.6, 0.6 of S0 to S3 with N = 2 give 1, 1, -1, -1. The order of the universe does not matter |
| `params_canonical` | `gpa-v1` and `lazy-prices-v1`: the empty text. `sestm-v1`: `long_short=<sestm_long_short>` by `{}` of Rust: `long_short=2` |
| Comparison in tests | The committed tests of H34 to H36 and H47 compare a signal within `1e-12`; a pin test compares within `1e-9` (ST-28) |

### 6.9 Bundle, prompt, proposal, blend

Bundle version 1, canonical JSON: object keys in byte order, no insignificant whitespace, floats as `serde_json` prints `f64`, non-finite as `null`, decimals and instants as strings.

| Key | Content | Order |
| --- | --- | --- |
| `version`, `agent_id`, `session`, `cut_at`, `created_at` | Identity | |
| `universe` | `{symbol, kind}` from `universe_on(session)`; the configured universe when no snapshot exists. Revision 12 (D-269): in the configured universe a symbol that `[[stocks]]` names has kind `stock` and every other symbol `etf`, the kinds `snapshot_universe` records (R-732); as built by U05 every symbol is `etf`, until step U14 | symbol |
| `strategies` | `{id, allocatable}` for `agent.tools` | id |
| `previous_allocation` | The effective allocation of the primary seed before `session`, or `null`. Revision 11: the object that `proposal::to_json` writes | |
| `prices` | Per universe symbol the last `agent.price_sessions` adjusted closes through `session`. Revision 11: one object keyed by symbol, each value an array of `{close, date}` | symbol, date |
| `macro` | `observation` records before the cut: the latest 3 per entity: `{series, date, value, available_at}`. Revision 12 (D-265): the latest 3 records in the order `available_at`, `published_at` with `None` first, `id`; records are counted, not dates | series, date |
| `events` | `event` records before the cut whose `scheduled_at` is within 14 days after `cut_at`: `{name, scheduled_at}` | scheduled_at, name |
| `filings` | `filing` records before the cut and within 30 days: `{symbol, form, period_end, available_at, sim_cosine}` | available_at, symbol |
| `fundamentals` | `{symbol, gpa, period_end}` per stock with a `gpa` feature | symbol |
| `headlines` | Non-duplicate headline documents with counting session `session`: `{symbol, available_at, text, stale, sestm}`; `text` cut to `agent.max_text_chars`. The read: 6.8 "Document readers, exact" (revision 8) | available_at, id |
| `backfilled` | Revision 11 (D-261): the count of the rows written under `macro`, `events`, `filings` and `headlines` whose `backfilled` flag is set; derived by `build`, no input | |
| `truncated` | Count of headlines dropped to fit `max_bytes`, oldest first | |

`cut_at = session_cut(session)`. `created_at` is the clock reading of the first `propose` call for (agent, session), truncated to seconds; later seeds and `verify_bundles` reuse the stored value.

Bundle, exact (revision 11; D-257, D-261; `decisions.md` Q-R19 and "Revision 11"). Specifies code not yet written (steps U03, U30 to U33, U15). The table above names each key, its content and its Order column.

| Item | Rule |
| --- | --- |
| Types | The nine structs of 6.6. Each derives `Debug, Clone, PartialEq`, has public fields only and is built by struct literal; none has a constructor or a `Default`. `bundle.rs` depends on no workspace crate. `Allocation` is `crate::proposal::Allocation`: `bundle.rs` reads its two fields and never builds one, and holds the text `Allocation {` nowhere (ST-38) |
| `macro_rows` | `macro` is a reserved word of Rust: the field is `macro_rows`, the JSON key is `macro` |
| Top-level keys | Sixteen, written for every input, in byte order: `agent_id`, `backfilled`, `created_at`, `cut_at`, `events`, `filings`, `fundamentals`, `headlines`, `macro`, `previous_allocation`, `prices`, `session`, `strategies`, `truncated`, `universe`, `version` |
| `version` | The JSON number `BUNDLE_VERSION`; no input field holds it |
| `agent_id` | A JSON string, as given |
| `session`, `prices[].date` | `YYYY-MM-DD` |
| Instants: `cut_at`, `created_at`, every `available_at`, `scheduled_at` | A JSON string holding `instant_text(at)`: RFC 3339 in UTC with `Z`; no fraction of a second when it is zero, else 3, 6 or 9 digits, the fewest that keep the value (`to_rfc3339_opts(SecondsFormat::AutoSi, true)` of `chrono`). `2024-03-01T21:00:00Z`; half a second later `2024-03-01T21:00:00.500Z`; 1,500 microseconds after 2024-03-01T21:00:00Z `2024-03-01T21:00:00.001500Z`; 1 ns after 2024-03-01T21:00:00Z `2024-03-01T21:00:00.000000001Z` (revision 12: both offsets are from that whole second, as built by U03) |
| `universe` | An array of `{"kind","symbol"}` |
| `strategies` | An array of `{"allocatable","id"}`; `allocatable` a JSON boolean |
| `previous_allocation` | `null` for `None`; else the object that `proposal::to_json` writes for the allocation, byte for byte |
| `prices` | One object. Its keys are every `symbol` of a `universe` row and every `symbol` of a price row, each once, in byte order. A value is the array of `{"close","date"}` of the price rows of that symbol, `[]` for a universe symbol without a price row. `build` drops no price row and does not read `agent.price_sessions`; `load_inputs` selects the rows |
| `macro` | An array of `{"available_at","date","series","value"}` |
| `events` | An array of `{"name","scheduled_at"}` |
| `filings` | An array of `{"available_at","form","period_end","sim_cosine","symbol"}` |
| `fundamentals` | An array of `{"gpa","period_end","symbol"}` |
| `headlines` | An array of `{"available_at","sestm","stale","symbol","text"}`. `id` orders the rows and is not written |
| `backfilled` | A JSON number: how many of the rows written under `macro`, `events`, `filings` and `headlines` have the field `backfilled` true; after the drop of R-743, of the kept headlines only. The flag is written inside no row. `universe`, `strategies`, `prices` and `fundamentals` rows carry no flag |
| `truncated` | A JSON number: the headlines dropped (R-743). 0 before step U15, which is also the first step to read `max_bytes` |
| Floats: `close`, `sim_cosine`, `gpa`, `sestm` | `f64` (`decisions.md` Q-R19), written as `serde_json` prints an `f64`: `508.0`, `510.5`, `0.1`, `1e-7`, `-0.0`. NaN, an infinity and `None` are `null` |
| `stale` | A JSON boolean; `null` for `None` |
| Text | Written as given and escaped as `serde_json` escapes a string: `"`, `\` and each character below U+0020 escaped, every other character as itself, `<` and a character outside ASCII included. `build` cleans nothing and cuts nothing; `load_inputs` does (6.6) |
| Order | Each array is sorted ascending by its Order column: text by bytes, a date and an instant by time, `id` by number; `prices` by `date` inside each symbol. Rows equal in that key are ordered by their remaining fields in the order of the struct declaration: `false` before `true`, `None` before `Some`, a float by `f64::total_cmp`. Shuffled input lists therefore give equal bytes. Two equal rows are both written |
| Key order | `build` writes the keys of every object in byte order by its own code. The text must not depend on the feature `preserve_order` of `serde_json`, which no crate of the workspace enables |
| White space | None outside a string |
| Failure | None: `build` returns a `String` for every input |
| `sha256_hex(text)` | The SHA-256 of the UTF-8 bytes of `text` as 64 lower-case hex characters. `""` gives `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`; `abc` gives `ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad` |
| Known answer | `agent_id` `agent-0123456789abcdef`, `session` 2024-03-01, `cut_at` 2024-03-01T21:00:00Z, `created_at` 2024-03-01T22:30:00Z, every list empty, no previous allocation: the 307 bytes `{"agent_id":"agent-0123456789abcdef","backfilled":0,"created_at":"2024-03-01T22:30:00Z","cut_at":"2024-03-01T21:00:00Z","events":[],"filings":[],"fundamentals":[],"headlines":[],"macro":[],"previous_allocation":null,"prices":{},"session":"2024-03-01","strategies":[],"truncated":0,"universe":[],"version":1}`, whose `sha256_hex` is `3cdb278fc757050f16494011caccdef0b1058ffb42c582089c1e0a24fdea385d` |
| Steps (D-264) | U03: the types, `BUNDLE_VERSION`, `instant_text`, `sha256_hex`, and `build` with the sixteen keys and the five identity values; whatever the inputs hold it writes `universe`, `strategies` and the five record arrays as `[]`, `prices` as `{}`, `previous_allocation` as `null`, `backfilled` and `truncated` as 0. U30: `universe`, `strategies`, `macro`, and `backfilled` over `macro`. U31: `previous_allocation`, `prices`. U32: `events`, `filings`, `fundamentals`, and `backfilled` over `events` and `filings` too. U33: `headlines`, and `backfilled` over `headlines` too. U15: the drop rule of R-743. The known answer above holds after each of them |

`BundleInputs`, filled (revision 11; D-262, D-263; `decisions.md` Q-R21 and "Revision 11"). Specifies `load_inputs` for code not yet written (steps U05, U11 to U14). The content of each key is that of the table at the head of this section; a text taken from a record field is cleaned with `agent.max_text_chars` (6.6).

| Field | Filled from | Step |
| --- | --- | --- |
| `agent_id`, `session`, `created_at` | The arguments | U05 |
| `cut_at` | `session_cut(session)` | U05 |
| `universe`, `strategies` | R-759 and R-828; `StrategyRow.allocatable` is whether the argument `allocatable` holds the ID. Revision 12 (D-269): `universe` is returned in symbol order and `strategies` in id order, as built by U05. Without a stored snapshot of `session`, `kind` is `stock` for a symbol that `[[stocks]]` names and `etf` for every other (step U14; as built by U05 every row is `etf`) | U05, U14 |
| `macro_rows` | One row per listed `observation` record: `series` the `entity` of the record; `date` and `value` its fields `date` and `value`; `available_at` and `backfilled` those of the record. Revision 12: `series` is that entity cleaned with `agent.max_text_chars` (D-269; step U37; as built by U05 the entity as stored). The listed records (D-265, `decisions.md` Q-R22; step U36): per stored entity the last 3 of its `observation` records before the cut in the order `available_at`, then `published_at` with `None` before every instant, then `id`; as built by U05 the order is `available_at`, then `id`. Records are counted, not dates: a correction is its own record (S1-R65), so an observation with two corrections fills the three rows of its entity. Two stored entities that clean to one `series` are counted apart | U05, U36, U37 |
| `prices` | Per universe symbol the last `agent.price_sessions` bars of `Store::bars_asof(symbol, Adjustment::All, data.feed, .., session, Some(created_at))`: `date` the date of the bar, `close` its close as `Price::value().to_f64()` (`ToPrimitive` of `rust_decimal`) | U11 |
| `previous_allocation` | `proposal::from_json` of the `allocation_json` of the row that `effective_allocation` returns for the primary seed at the session before `session`; no row gives `None` | U11 |
| `events` | One row per listed `event` record: `name` its field `name`; `scheduled_at` its field `scheduled_at`, read as RFC 3339 text and converted to UTC; `backfilled` that of the record | U12 |
| `filings` | One row per listed `filing` record: `symbol` the `entity` of the record; `form` and `period_end` its fields; `available_at` and `backfilled` those of the record; `sim_cosine` the value of the feature `sim_cosine` of that entity whose `period` is the `external_id` of the record (6.8), available before the cut and computed at or before `created_at`, else `None` | U12 |
| `fundamentals` | Per stock the latest `gpa` feature row available before the cut and computed at or before `created_at`: `gpa` its value, `period_end` its `period` (6.8 Feature `gpa`) | U12 |
| `headlines` | One row per document of 6.8 "Document readers, exact", row Bundle `headlines`: `id` is `document.id`; `symbol` `ScopedDocument.entity`; `available_at` `document.available_at`; `text` `document.text` cut to `agent.max_text_chars`; `stale` `document.stale`; `sestm` as R-827. `backfilled` (Q-R21) is the flag of the record `document.record_id`, read through `Store::records_before` with `kind = Headline`, `entity = None`, the `available_from` and the `cut` of the document read and `limit = u32::MAX`, matched on `RecordRow.id` | U13 |
| Readings of the architect (code not yet written; the owner may overturn, section 11) | A record without the named field gives the empty text. An `event` record whose field `scheduled_at` is absent or is not RFC 3339 text is not listed, and stays readable through the `records` tool: `pt-agent` cannot call `pt_sources::extract::parse_instant`, because `pt-sources` reaches `pt-gate` through `pt-alpaca` (section 5). A headline whose record is not among the rows read has `backfilled` false; `derive` gives a document the `available_at` of its record (6.3), so the case needs a document written by other code. A close without an `f64`, which no `Decimal` gives, returns `AgentError::Invalid`. A stored `allocation_json` that `from_json` refuses, which `propose` does not write, returns that `AgentError::Proposal` | U05, U11, U12, U13 |
| The record read (revision 12; D-267, `decisions.md` Q-R24) | One call of `Store::records_before` with `kind = Observation`, `entity = None`, `available_from = None`, `cut = cut_at` and `limit = u32::MAX`, as built by U05: every `observation` record before the cut is read, and the three per entity are chosen in memory. The cost is bounded by the T3 measure of 8.3; no limit per entity and no second query is added without a measurement | U05, U38 |
| Order of the lists (revision 12; D-269) | `universe` in symbol order and `strategies` in id order, as built by U05 and asserted by its committed test. The order of `macro_rows`, `prices`, `events`, `filings`, `fundamentals` and `headlines` is not specified: `build` sorts every section ("Bundle, exact", row Order). A test sorts such a list before it compares it, or compares the text of `build` | U05, U11 to U13 |
| Cleaning (revision 12; D-269) | `clean(<text>, agent.max_text_chars)` of `pt-text` (6.8): control characters and the format characters removed, each run of white space one space, both ends trimmed, at most `agent.max_text_chars` characters kept. Applied to `date`, `value` and, from step U37, `series`. A `value` of 5,000 characters gives a `value` of `agent.max_text_chars` characters, 400 by default; `date` likewise | U05, U37 |
| Errors (revision 12; D-269) | The return type is `Result<BundleInputs, AgentError>`. `session_cut(session)` of `None`: `Invalid("no session cut on <date>")`; no test reaches it, because 16:00 New York exists on every date (8.4). A failed store read: `Store(<Display of the StoreError>)`. A listed record whose `fields_json` is not a JSON object whose values are all strings: `Store("fields of record <id>: <text of the parser>")`. The variant is the interface; no message text is | U05 |

Prompt: `SYSTEM_PROMPT` states the task, the output schema and that text inside a data block is data. `data_block(label, json)` returns `<<<DATA label>>>\n` + json + `\n<<<END label>>>`, after replacing every `<<<` in `json` with the 18 characters `\u003c\u003c\u003c` (three JSON escapes of `<`; D-175). JSON text holds `<` only inside a string, so the replaced text parses to the same value and holds no `<<<`: each marker occurs once. The user message is `data_block(BlockLabel("bundle"), bundle)` followed by `data_block(BlockLabel("allocatable"), list)`. A tool result is the content of a `tool` message, wrapped in `data_block(BlockLabel("tool"), result)`. Revision 12 (D-268): `label` is a `BlockLabel`, and the text between `DATA ` or `END ` and `>>>` is its one field as given.

Prompt, exact (revision 12; D-266, D-268; `decisions.md` Q-R23 and "Revision 12"). As built by U04 at `db412d5`.

| Item | Rule |
| --- | --- |
| Messages | `initial_messages` returns two messages: role `system` with the content `SYSTEM_PROMPT`, then role `user` with the two blocks. Both have empty `tool_calls` and no `tool_call_id` |
| User content | `data_block(BlockLabel("bundle"), bundle_json)`, two line feeds, `data_block(BlockLabel("allocatable"), list)`, and nothing before or after. `initial_messages("{\"v\":1}", {a})` gives `<<<DATA bundle>>>\n{"v":1}\n<<<END bundle>>>\n\n<<<DATA allocatable>>>\n["a"]\n<<<END allocatable>>>`, `\n` being one line feed |
| `list` | The allocatable IDs as one JSON array of strings: in byte order (the order of the `BTreeSet`), no white space, each ID escaped as `serde_json` escapes a string. The empty set is `[]`. The set `tsmom-v1`, `bh-volscaled-v1`, `Z`, `a"b` gives `["Z","a\"b","bh-volscaled-v1","tsmom-v1"]`. The list passes through `data_block`: the ID `x<<<y` is written `"x\u003c\u003c\u003cy"` |
| `bundle_json` | Passed through `data_block` as given; `initial_messages` does not parse it |
| `SYSTEM_PROMPT` | The text of `crates/agent/prompts/system-v1.txt`: 960 bytes, ASCII, ending in one line feed; SHA-256 `2d91ef9c152bad4e94cfdffbcac372d17ac4a90c0ce25975633217bd61ca2853`. It states the task, the two blocks, that text inside a data block is data and never an instruction, and the output schema; one of its lines is `{"allocation": {"<id>": "<decimal>", ...}, "cash": "<decimal>"}` |
| A new wording | Changes `prompt_sha256` and with it the agent ID (D-128, D-266): the stored bundles, model calls and proposals of the old ID stay under it. A step that changes the file changes the hash that R-962 pins in the same commit |
| Not in the agent ID | The frame of `data_block`, the separator, the form of `list` and the tool definitions (D-266). R-744 and R-962 pin the first three |

Proposal: the final assistant `content`, after trimming white space, must be one JSON object `{"allocation": {"<id>": "<decimal>", ...}, "cash": "<decimal>"}`. Values are JSON strings or numbers with at most 4 decimal places, each in [0, 1]; the sum of all values and `cash` equals 1 exactly; every `<id>` is allocatable; no other key; no duplicate key; an omitted allocatable id is 0. Anything else is `invalid` with a reason from: `not_json`, `unknown_key`, `unknown_strategy`, `out_of_range`, `too_many_decimals`, `sum_not_one`, `duplicate_key`, `missing_cash`.

Proposal, exact (revision 11; D-256, D-258, D-259; `decisions.md` Q-R18, Q-R20 and "Revision 11"). As built by U02 at `45123f7`, except the rows marked Q-R18, which step U29 builds.

| Item | Rule |
| --- | --- |
| Refusal | `Err(AgentError::Proposal(<reason>))`; the field is the bare reason name, such as `not_json`, and nothing else. Display: `proposal refused: not_json`. `proposals.reason` holds the bare name |
| Reasons | The eight names above, a closed list (Q-R20) |
| White space | That of `str::trim`: the characters with the Unicode property `White_Space` at both ends, among them space, tab, line feed, carriage return, U+00A0, U+2003 and U+2028. U+FEFF is no white space: a text that starts with it is `not_json` |
| Order of the tests | (1) The trimmed text is not one JSON object, or holds an `allocation` that is not an object: `not_json`. (2) The top-level keys in written order, per key first `duplicate_key` for a key seen before, then `unknown_key` for a key other than `allocation` and `cash`. (3) No `allocation`: `not_json`. (4) An ID written twice inside `allocation`: `duplicate_key`. (5) No `cash`: `missing_cash`. (6) An ID that is not allocatable: `unknown_strategy`. (7) Per value, the entries of `allocation` in written order and then `cash`, each by the three tests `not_json`, `out_of_range`, `too_many_decimals` in this order. (8) `sum_not_one`. The first test that fails names the reason |
| `not_json` | Test (1): no JSON; an array or a scalar; text before or after the object, a second object included; the empty text; a number that `serde_json` does not read as a JSON number, such as `NaN` or `1e400`; an `allocation` that is an array, a string, a number or `null`. Test (3): no `allocation` key (Q-R20). Test (7): a value that is neither a JSON string nor a JSON number (an object, an array, `true`, `null`); a string that neither `Decimal::from_str` nor `Decimal::from_scientific` reads, such as the empty string, ` 0.6`, `0,6`, `0.6.`, `NaN`, `1e400` |
| Keys | Compared by bytes after JSON unescaping: the key written `tsmom\u002dv1` is `tsmom-v1`; `Cash` is an unknown key; `TSMOM-V1` is not `tsmom-v1` |
| Reading a value | A JSON string by `Decimal::from_str` and, when that fails, by `Decimal::from_scientific`. A JSON number by the same two readers from the text `serde_json` prints for it (`0.60000` prints as `0.6`, `1e-5` as `1e-5`, `1.0` as `1.0`). Read: `"+0.6"` and `".6"` (0.6), `"6e-1"` (0.6), `"1E0"` (1), `"-0"` (0). `Decimal::from_str` reads a string of more than 28 decimal places rounded to 28 |
| `out_of_range` | The value read is below 0 or above 1 |
| `too_many_decimals` (Q-R18) | The value read is not a multiple of 0.0001: the scale of `d.normalize()` is above 4. The strings `"0.60000"` and `"1.0000"` and the number `0.60000` are accepted; `"0.33333"`, `"0.00001"` and the number `1e-5` are refused. As built by U02 the scale as read is tested, so the string `"0.60000"` is refused; step U29 changes it. A value outside [0, 1] is `out_of_range` whatever its places |
| `sum_not_one` | The sum of the values read and of `cash`, in decimal arithmetic, is not 1 |
| Result of `parse` | `weights` holds one entry per allocatable ID and no other key; an ID that the text omits has 0. An empty allocatable set accepts `{"allocation":{},"cash":"1"}` only |
| Held decimals (Q-R18) | From step U29 every decimal of an `Allocation` that `parse` or `from_json` returns is normalised: no trailing zero, zero as `0`. As built by U02 a decimal keeps the scale read (`0.60`; `1.0` for the number `1.0`) |
| `to_json` | `{"allocation":{"<id>":"<decimal>",...},"cash":"<decimal>"}`: keys in byte order, no white space, every entry of `weights` written, zeros included, each decimal a JSON string holding `Decimal::to_string` of the held value (`0.6`, `1`, `0` from U29), each ID JSON-escaped. No weight: `{"allocation":{},"cash":"1"}`. Every `Allocation` built under `src` comes from `parse` or `from_json` (ST-38) |
| `from_json` | Every rule of `parse` with the IDs written as the allocatable set: `weights` holds exactly the IDs written, and `unknown_strategy` cannot occur. `from_json(to_json(a))` equals `a`. From U29 `to_json(from_json(s))` is one text for every `s` that holds one allocation |
| Derives | `Allocation`: `Debug, Clone, PartialEq`. `Decimal` equality is by value (`0.60 == 0.6`), so a test of a scale compares the `to_json` text |
| Floats | The file holds no `f32` and no `f64` token (ST-01, R-873), before and after U29 |

Before the loop, when at least one seed has no stored proposal: fix `created_at`, call the view loader with it (6.6), build and store the bundle. Loop (`propose`), per seed in `model.seeds` order: skip a seed with a stored proposal; send the messages; while the reply has `tool_calls` and fewer than `agent.max_tool_calls` were executed, execute each in order and append the results; a reply with `tool_calls` at the limit, a model error, or a final reply that fails `parse` ends the seed with status `error`, `error` or `invalid`. Every request and reply is one `model_calls` row. One `proposals` row per seed. Revision 14 (D-281, `decisions.md` Q-R27): the limit is a hard cap, tested for each tool reply before any call of it runs; the table "`propose`, tool turns" below replaces "while the reply has `tool_calls` and fewer than `agent.max_tool_calls` were executed" and "a reply with `tool_calls` at the limit".

`propose`, as built by U06 (revision 12; D-266, D-270; `decisions.md` "Revision 12"). As committed at `0c7c183`; the last row names what later steps add.

| Item | Rule |
| --- | --- |
| Agent ID | `agent_id` of `model.name`, `model.weights_sha256`, `sha256_hex(SYSTEM_PROMPT)`, `BUNDLE_VERSION`, `agent.tools`, `model.temperature`, `model.seeds` as `i64`, `model.max_tokens`, `agent.max_tool_calls` |
| `created_at` of the bundle | One reading of the clock, cut to whole seconds: a clock at 2024-03-01T22:30:00.789Z gives 2024-03-01T22:30:00Z |
| Bundle text and hash | The text is `build(&load_inputs(store, cfg, agent_id, allocatable, session, created_at)?, agent.max_bundle_bytes)`, and the bundle hash is `sha256_hex` of that text. `bundles.sha256`, `model_calls.bundle_sha256` and `proposals.bundle_sha256` hold that one hash; `bundles.body` holds the bytes of the text, `bundles.cut_at` the `cut_at` of the inputs, `bundles.version` `BUNDLE_VERSION` |
| `model_calls.prompt_sha256` | `sha256_hex(SYSTEM_PROMPT)`, the value hashed into the agent ID (D-266) |
| `created_at` of a `model_calls` row and of a `proposals` row | One reading of the clock when the row is written, not cut to seconds. No test of U06 asserts it |
| `latency_ms` | `ChatReply.latency_ms` of the call (6.7). No test compares it. From step U25 a call that ends in a `ModelError` has no reply and is logged with `latency_ms` 0 |
| `request_json`, `response_json` | `wire::request_json` of the request sent; the `raw` text of the reply |
| `allocatable_json` | The allocatable IDs as a compact JSON array in byte order: `["bh-volscaled-v1","tsmom-v1"]` |
| Left to later steps | `tools` is `[]` until U09. A model error or a refused final reply returns `Err` and ends the call at that seed, the rows of the earlier seeds kept, until U25. A stored bundle `created_at` is not reused, and a stored proposal does not skip its seed, until U26. The allocatable set is `agent.tools`, and the argument `allowlist` is not read, until U27 |

`propose`, tool turns (revision 14; D-281, D-282; `decisions.md` Q-R27 and "Revision 14"). As built by U09 at `efeda6f` with its fix-up `652cdb8`; the row Cap is the fix-up, and the last row names what later steps add.

| Item | Rule |
| --- | --- |
| Request | Every request of a seed carries `tools = definitions()` (R-964), `model.name`, `model.temperature`, `model.max_tokens`, the seed and every message so far. The first request of a seed holds the two messages of `initial_messages` |
| Tool reply | A reply whose `tool_calls` is not empty, whatever its `content`: a reply with a `content` text and a call is a tool reply, and its text is not read as a proposal. A reply without a call is the final reply |
| Count | Every call of a tool reply that is answered counts toward the limit: a call that `parse_call` refuses and a call that `execute` fails count as a call that succeeds. The count starts at 0 for each seed |
| Cap (fix-up of U09) | With `n` calls answered so far for the seed and `k` calls in the reply: when `n + k > agent.max_tool_calls` the seed ends with status `error`, reason `tool_limit`; none of the `k` calls is parsed or executed, no `tool` message is built and no further request is sent for the seed. `n + k = agent.max_tool_calls` runs the `k` calls. With `agent.max_tool_calls = 0` every tool reply ends the seed with that reason. As built at `efeda6f` the test was `n >= agent.max_tool_calls`, so one reply could take the count above the limit |
| Answer to a tool reply | The assistant message of the reply is appended as received: `content` as replied (`null` when absent), each call with its `id`, its `name` and its `arguments` text byte for byte, written by `request_json` as 6.7. Then one `tool` message per call, in the order of the calls: `tool_call_id` is the `id` of the call as given (an id that two calls share is written twice), and `content` is `data_block(BlockLabel("tool"), <result>)`, with `<result>` the text of `execute` for a call that `parse_call` accepts and `{"error":"tool call refused: <reason>"}` for a call it refuses (6.6). The next request holds every message so far |
| `ToolLimits`, `ToolEnv` | `tools` is `agent.tools`. `symbols` is the set of the `[[universe]]` symbols; `strategy.risk_free_symbol` is not in it (`parse` refuses a universe that holds it, 6.2), so a call for it is refused with `symbol is not in the universe`. `stocks`: step U42. A `[[universe]]` symbol that `Symbol::new` refuses gives `AgentError::Invalid`, which a parsed config cannot reach. `ToolEnv` holds the loaded view, the allocatable set, the session, the `cut_at` of the inputs and the `created_at` of the bundle |
| `model_calls` | One row per request that got a reply: `turn` 0 for the first request of a seed and one more for each further request of that seed; `status` `ok`, also for the reply that ends the seed at the cap; `request_json` the request sent, `response_json` the raw reply |
| A seed that ends at the cap | `propose` returns `Ok`, and the outcome of the seed is `(seed, "error")`. One `proposals` row: status `error`, reason `tool_limit`, `allocation_json` NULL, the bundle hash and the `allocatable_json` of a valid row. The next seed runs from the initial messages with a count of 0 |
| Left to later steps | A model error and a refused final reply return `Err` until U25. A stored proposal does not skip its seed until U26. `ToolLimits.stocks`: U42. The six calls that `execute` does not answer yet: U21 to U24 (6.6) |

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
| `trader agent propose [--session <date>]` | dry_run | Per seed: `proposal <agent_id> <session> seed=<n> <status>` | 0; 1 when the primary seed is not `valid`. Revision 14 (D-283): 2 on an argument error; 4 below stage `dry_run`; 1 on every other refusal. `--session` is required until step R90 |
| `trader agent verify` | none | `bundles=<n> mismatches=<n>` then each mismatching hash | 0; 1 on a mismatch |
| `trader agent report` | none | The path of `agent-report.json` | 0 |

The view loader of `pt-cli` (D-185) is one function, `view_loader(store, cfg)` in `crates/cli/src/cmd_agent.rs` (step R80), used by `trader agent propose` and by step (c) of `trader run`: it returns a closure that calls `StoreView::load` with the store, the `[[universe]]` symbols plus `strategy.risk_free_symbol`, `cfg.data.feed`, `PriceBasis::Adjusted` and `Some(created_at)`, where `created_at` is the closure's argument; it boxes the view and maps a `DataError` to `AgentError::Store` holding its text.

`FileTransport` is rooted at the directory of the config file. Test hook: for a source named `<name>`, the environment variable `PT_SOURCE_URL_<NAME>` (the name in upper case) replaces `sources[].host`; a value that fails `is_loopback` is refused with exit 1 before any request, as `PT_ALPACA_DATA_URL` is. Revision 13 (D-276, D-277): the table that follows.

`trader ingest tick`, exact (revision 13; D-276, D-277; `decisions.md` "Revision 13"). As built by R79 at `7408ac4`, except the row Empty value.

| Item | Rule |
| --- | --- |
| Order | The stage check; the config; the HTTP transport with the overrides; the store; the tick; the lines. A refused override exits 1 with empty standard output before the store is opened: the file of `run.db_path` is not created |
| Lines | One per source, in config order, written after the tick returned. Exit 1 when any `errors` is above 0, else 0. A tick that returns `Err` (a store failure, D-251) prints no line and exits 1 |
| First tick over the body of R-772 | `fred fetched=1 not_due=0 payloads=1 records=2 duplicates=0 rejected=0 errors=0`, exit 0 |
| Status 500 | `fred fetched=1 not_due=0 payloads=0 records=0 duplicates=0 rejected=0 errors=1`, exit 1 (D-250, D-253) |
| Second tick inside the interval (from step S13) | `fred fetched=0 not_due=1 payloads=0 records=0 duplicates=0 rejected=0 errors=0`, exit 0, no request (R-781; test-only step R104) |
| `<NAME>` | The source name in upper case and nothing else: a name holds only `a-z`, `0-9` and `_` (R-701), so the source `fred_2` reads `PT_SOURCE_URL_FRED_2`. The variable of every configured source is read, whatever its transport, and a value that `is_loopback` refuses exits 1 also for an `alpaca` or a `file` source |
| Empty value (step R106) | A variable that is set and empty is refused as any other value that is not loopback: exit 1, empty standard output, no request, the store not opened. A set and empty `PT_ALPACA_DATA_URL` is refused in the same way. As built by R79 the empty value is read as unset |
| Alpaca keys | `trader ingest tick` and `trader ingest probe` load no Alpaca key while no configured source has `transport = "alpaca"`: as built, `dispatch` skips `load_keys` and `endpoints` for every `ingest` command. From step R86, when a configured source has that transport, both commands build the client with `wiring::build_client` after the config is loaded and before the store is opened; a missing key or a refused endpoint override exits 1 before any request |
| Source secrets | As built by R79 the transport holds an empty secrets map: a source with `auth_header` gives `<name> fetched=1 not_due=0 payloads=0 records=0 duplicates=0 rejected=0 errors=1`, no request is sent for it, the other sources are served, and the exit code is 1. Step R85 replaces the map by `load_source_secrets`; without `PT_SECRETS_FILE` that map is empty too, so the line stays (R-874) |
| `trader ingest status` after the first tick (step R83) | `fred last_ok=<instant> records=2 backfilled=2`: a CLI test runs on the system clock, so both records were published before the first status-200 fetch of the source (D-198, `decisions.md` Q-R10) |

`trader agent propose`, exact (revision 14; D-283; `decisions.md` "Revision 14"). Specified for step R80, as its uncommitted work behaves on the code of U06; the rows name what later steps change.

| Item | Rule |
| --- | --- |
| Arguments | `--session <DATE>`, a date written `YYYY-MM-DD`. Until step R90 the flag is required: without it the argument parser exits 2. A value that is no calendar date (`2024-02-30`, `x`) exits 2, before and after R90. An argument error is reported by the argument parser on standard error with empty standard output, before the stage check: no owner file, no config and no store is read |
| Order of the checks | (1) the stage: below `dry_run` the command exits 4 with one `error` log line that names the command and both stages; (2) the config; (3) `agent.enabled`; (4) `ModelClient::new` on `model.endpoint` and `model.path`; (5) the owner file, for the allowlist; (6) the store of `run.db_path`, created when absent; (7) the session: stored, then complete; (8) `propose`. The first check that fails ends the command. Stage `ingest` with `agent.enabled = false` exits 4 |
| A refusal of (2) to (7) | Exit 1; standard output empty; standard error one line, a JSON object with the keys `level`, `message` and `ts` whose `level` is `error` (`wiring::log`); no model request; no `bundles`, `model_calls` or `proposals` row. For (2) to (5) the file of `run.db_path` is not created |
| Texts | The `message` holds `agent is not enabled` for (3); `model.endpoint` for (2) when `agent.enabled` is true and `[model]` has no `endpoint` (the config text `model.endpoint is required when agent.enabled is true`) and for (4) (`model.endpoint: ` before the Display text of the `ModelError`); `<date> is not a stored session` or `session not complete: <date>` for (7), with `<date>` written `YYYY-MM-DD`. These four word groups are the interface; the rest of a message is not |
| A stored session | The calendar of `Store::calendar()` holds the date. A store without a stored session refuses every date with exit 1; its message is no interface. Step R90 gives the run without `--session` the text `no completed session` (R-876) |
| Complete | `session_cut(session) <= now`, with `now` one reading of the system clock: the comparison of `decision_session` (D-125). A date that is neither stored nor complete is refused as not stored |
| Alpaca | No `agent` command loads an Alpaca key or reads `PT_ALPACA_TRADING_URL` or `PT_ALPACA_DATA_URL`: `dispatch` skips `load_keys` and `endpoints` for it, as for `ingest`. The command sends requests to the model endpoint only |
| Lines | One per outcome of `propose`, in `model.seeds` order: `proposal <agent_id> <session> seed=<n> <status>`, written after `propose` returned. Standard error is empty on a run without a refusal |
| Exit after `propose` | 0 when the outcome of the first seed of `model.seeds` (the primary seed, D-129) is `valid`; 1 otherwise, with the lines printed. A `propose` that returns `Err` prints no line, logs one `error` line and exits 1 |
| A refused final reply | Until U25 `propose` returns `Err` at that seed: no line, exit 1, the message `proposal refused: <reason>`; the bundle row and the `model_calls` rows written so far stay. From U25 the seed is recorded `invalid` and every line is printed: `seed=1 invalid` exits 1, and `seed=2 invalid` after `seed=1 valid` exits 0 (R-859, step R107) |
| A second run | Until U26 a second run for the session sends its requests again and prints the outcomes of that run. From U26 it sends nothing, prints the stored statuses and applies the same exit rule: after a first run that exited 1 it exits 1 again (R-754; R-859, step R107) |
| `--help` | `trader agent propose --help` offers `--config`, `--session` and `--help`. `--session` joins the array `DESIGNED` of `crates/cli/tests/help_flags.rs` in the commit of R80 (D-280, R-970) |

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
| `PT_SECRETS_FILE`, `load_api_keys` | Keys `key_id`, `secret_key`; any other top-level key is ignored (revision 4 corrects this cell: the struct read at `bb699fa` carries no `deny_unknown_fields`). Not TOML or a missing key: `Parse("secrets file is not valid")`; an empty key: `MissingCredentials`; a missing file: `Io`; group or other access: `InsecureSecretsFile`; environment keys win over the file | Optional table `[sources]` accepted (R-708). Any other top-level key is refused with `Parse("secrets file is not valid")` (R-915, `decisions.md` Q-R9). Every other result is unchanged (R-916) |
| `pt_alpaca::http::HttpClient`: `get_trading`, `get_data`, the order `POST`, the cancel `DELETE` | A 3xx reply is followed by the HTTP agent, up to 10 hops, to the host of its `location` header, with the headers `APCA-API-KEY-ID` and `APCA-API-SECRET-KEY`; the result is that of the last reply. The agent reads the proxy environment variables: with one set, every request goes through that proxy | A 3xx reply is `AlpacaError::Rejected { status, message }` with the reply body as `message`, after one request, never retried; the `location` host receives nothing (R-905). The proxy variables are ignored (R-906). The results for 2xx, 429, 5xx and every other 4xx, the retry waits, the 30 s total timeout and the error texts are unchanged |
| `pt_ops::alert::Alerter`, webhook `POST` | 5 s total timeout; no redirect followed; a reply that is not 2xx counts as not delivered. The agent reads the proxy environment variables | The same, and the proxy variables are ignored (R-907) |
| `crates/archtest/tests/http_timeouts.rs` | Test `every_agent_builder_sets_a_total_timeout` with the exact holder list (R-887) and three self-tests | Unchanged, and the test of R-909 with its self-tests (ST-47) |
| `HistoryView` | One required method | Two more methods with default bodies; existing implementors compile unchanged (R-670) |
| `StoreView::load`, `adj_closes`, `exec_bar`, `adv_shares` | As documented in `crates/data/src/view.rs` | Same results; the view also answers `adj_bars` and `feature` (R-725) |
| `Store::schema_version` | 6 | 8 (R-710, R-712) |
| `pt_alpaca::endpoints::is_loopback` | Private | Public, same results (R-690); from revision 2 a re-export of `pt_core::loopback::is_loopback`: same path, same signature, same results (R-889) |
| Workspace dependencies of `pt-alpaca` | `pt-gate` | `pt-gate`, `pt-core` (R-889) |
| `trader --help` | Lists the landed commands | Also `ingest`, `agent`, `tools` (R-768) |
| `crates/cli/tests/help_flags.rs` (R-550 of `docs/design/paper-trader-fixes`) | The test `every_flag_in_every_help_text_is_a_designed_flag` accepts the 21 flags of its array `DESIGNED` | 22 flags: the 21 and `--session` (R-970, D-280). A flag that no design lists is refused as before |
| Workspace members | Twenty | Twenty-five (R-680) |
| `.github/workflows/t3.yml`, job `timing` | Runs every `#[ignore]` test of the workspace in the debug profile; reports, gates nothing | Runs them in the release profile (R-904, D-188); still reports only |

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
| | `Secret(String)` | `missing source secret: {0}`; the field is the key name, never a value. Revision 10 (D-252): the key name is `sources[].secret`, the key of table `[sources]` of the secrets file, not the source name |
| | `Host(String)` | `host not allowed: {0}`. Revision 10 (D-252): the field is the refused base URL as given to `with_base_urls`; not an interface |
| | `Path(String)` | `invalid path: {0}`. Revision 10 (D-252): two uses: a `FileTransport` request that leaves the root (R-780), and a request of `HttpTransport::get` that does not start with `/`, whose field is the request text (R-950) |
| | `UnknownSource(String)` | `unknown source: {0}` |
| | `Status(u16)` | `unexpected HTTP status {0}` |
| | `Transport(String)` | `transport error: {0}`. Revision 10 (D-252): for `HttpTransport` the field is the text of the `ureq` error, a timeout included; not an interface |
| | `Store(String)` | `store error: {0}`. Revision 10 (D-251): from `tick` the field is the Display text of the `StoreError` |
| `TextError`, `crates/text/src/error.rs` | `TooFewArticles` | `too few articles` |
| | `Singular` | `singular system` |
| | `NonFinite` | `non-finite value` |
| `AgentError`, `crates/agent/src/error.rs` | `Tool(String)` | `tool call refused: {0}`. Revision 13 (D-274, D-275): from `parse_call` the field is one of the twelve forms of 6.6 "Tool calls, exact", pinned by R-965 and R-966; from `execute` as built by U08 it is `tool not available` for a call that no step answers yet, which is not an interface |
| | `Proposal(String)` | `proposal refused: {0}`. Revision 11 (D-259): the field is the bare reason name of 6.9 and nothing else, so the text of a refusal is `proposal refused: not_json` |
| | `Model(String)` | `model error: {0}`. Revision 12 (D-270): from `propose` as built by U06 the field is the Display text of the `ModelError`; not an interface |
| | `Store(String)` | `store error: {0}`. Revision 12 (D-269, D-270): from `load_inputs` and `propose` the field is the Display text of the `StoreError`, or `fields of record <id>: ...` for stored fields that do not parse; not an interface. Revision 13 (D-275): `execute` writes the same two forms into the `error` of a `records` or a `universe` result; R-967 pins the head `store error: fields of record <id>: ` for `records` |
| | `Strategy(String)` | `strategy error: {0}` |
| | `Invalid(String)` | `invalid input: {0}`. Revision 12 (D-269): from `load_inputs` the field is `no session cut on <date>`; not an interface. Revision 14 (D-282): from `propose` the field names a seed above `i64::MAX`, a size above `usize::MAX` or a `[[universe]]` symbol that `Symbol::new` refuses, none of which a parsed config holds; not an interface |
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

### 6.16 Revision 3: behaviour that changes against the built chains

Every other statement added by revision 3 describes the code as built.

| Interface | As built | After revision 3 | Requirement |
| --- | --- | --- | --- |
| `pt_text::markup::strip_markup` | A closing tag of `table`, `script` or `style` with white space before `>` (`</table >`) is not found: the element counts as unclosed and the rest of the text is dropped | It closes the element | R-896 |
| `pt_config::config::parse` | A `sources[].host` whose host text holds `@`, `\` or white space parses (`https://user:key@data.example`) | `Invalid` holding `sources[<name>].host`; the text does not hold the host value | R-898 |
| `.github/workflows/t3.yml`, job `timing` | `cargo test --workspace --locked -- --ignored` (debug profile) | `cargo test --workspace --locked --release -- --ignored`; every bound of 8.3 and of landed GR-24 is a release-profile bound | R-904 |

Statements of revision 3 that specify code not yet written and change no built behaviour: the field rule of `NewModelCall`, `ModelCallRow`, `NewProposal`, `ProposalRow` and the stored instants of `pit.rs` (6.3; steps D51, D52, D54, D55); the `}` rule of `pt_sources::template::expand` (6.4).

### 6.17 Revision 4: behaviour that changes against the built chains and the landed code

Every other statement added by revision 4 describes the code as built.

| Interface | As built | After revision 4 | Requirement |
| --- | --- | --- | --- |
| `pt_alpaca::http::HttpClient`, a 3xx reply (landed) | Followed, with both key headers, to the `location` host | `Rejected { status, message }` after one request; not retried | R-905 |
| `pt_alpaca::http::HttpClient`, proxy variables (landed) | Honoured | Ignored | R-906 |
| `pt_ops::alert::Alerter`, proxy variables (landed) | Honoured | Ignored | R-907 |
| `Store::put_records`, `backfilled` (D66, chain `skeleton-store-pit`) | Compared with the smallest `started_at` of the source's `fetches` rows of every status | Compared with the smallest `started_at` of its status-200 rows; no such row gives 0 | R-911 |
| `crates/archtest/tests/http_timeouts.rs` (landed) | No check of `.proxy(None)` or `.max_redirects(0)` | The exact list of (file, call) pairs a builder lacks is asserted: three pairs from Z22, none from Q23 | R-909 |
| The agents of `crates/mock-alpaca/tests/*.rs` (landed) | 25 builders in 24 files without `.proxy(None)`: with a proxy variable set, loopback test traffic goes to the proxy | Each builder holds `.proxy(None)`; a scan test of the directory asserts it | R-908 |

Changed against `bb699fa` by a built step and ratified, with no further code change: `load_api_keys` refuses an unknown top-level key of the secrets file (C29; `decisions.md` Q-R9; R-915).

Statements of revision 4 that specify code not yet written and change no built behaviour: the agent of `HttpTransport` and the 3xx rule of `tick` (6.4; steps S03, S15).

### 6.18 Revision 5: behaviour that changes against the built chains and the landed code

None. Every statement revision 5 adds for `crates/text/src/sestm.rs` (T08, T09, T10), `crates/strategy/src/combo.rs` (H22) and `crates/strategy/src/sma.rs` (H23) describes the code as built, and no landed file changes. The table lists the earlier text of this document that the built code overrides.

| Earlier text | As built, now stated | Requirement |
| --- | --- | --- |
| 6.8 `tsmom-combo-v1`: the landed `Tsmom` with no guard, against the edge-case row of R-806 to R-809 ("non-finite close makes the symbol `non_finite`") | The close guard of 6.8; the edge-case row wins (D-208) | R-806, R-924 |
| 6.8 `sestm_fit`: "with `average_ranks`", a function of `pt-strategy` that `pt-text` cannot reach | A private copy in `sestm.rs` (D-204) | R-797, R-921 |
| 6.8 `sestm_fit`: "Fewer than 10 articles left, or a singular `W W'`, is an error", with no order and no tolerance | The five ordered refusals and the relative tolerance `1e-12` (D-205) | R-799, R-922 |
| 6.8 `sestm_fit`: "the `kappa_quantile` quantile", "count of selected words", no order of `model.words` | Linear interpolation; the summed count; ascending byte order (D-205) | R-796, R-797, R-918, R-919 |
| Section 10: `1e-6` as the test tolerance of `sestm_score` | `1e-5`; `1e-6` is the bracket width (D-206) | R-798 |
| 6.8 `sestm_score`: no rule for `s` over a word with `O+_j = O-_j = 0` | `s` counts it; `None` only when no model word occurs (D-206) | R-798, R-923 |

Statements of revision 5 that specify code not yet written and change no built behaviour: the `non_finite` rules of `trend-ema-v1` and `xsmom-v1` (6.8; steps H24, H25); the `ID` constants of the strategy modules of steps H24, H25, H27, H30, H34, H35, H36 (6.5).

### 6.19 Revision 6: behaviour that changes against the built chains and the landed code

No landed file changes. Every other statement added by revision 6 describes the code as built.

| Interface | As built | After revision 6 | Requirement |
| --- | --- | --- | --- |
| `pairs-ggr-v1` (`PairsGgr::signals`; H30 at `79ae9aa`, chain `strategy-pairs`, in review) | A formation window whose first session lies after the first calendar month of the window is used as it is: with sessions from 2023-01-03, `a` 2023-12-29 gives signals from a formation of six months | Such a window is not covered: `Ok`, no signal, every universe ETF `insufficient_history` (D-219). The change is the review fix of H30 and lands in the commit of H30 | R-814 |

Earlier text of this document that the built code overrides:

| Earlier text | As built, now stated | Requirement |
| --- | --- | --- |
| 6.8 `erc-v1` and D-146: the update `x^(k+1)_i = beta_i^-1 / sum_j beta_j^-1` | The damped update `sqrt(x_i / beta_i)`, normalised (D-146 rewritten; `decisions.md` Q-R11) | R-810 |
| 6.8 `erc-v1`: no rule for an empty, a non-square or a non-finite matrix, a missing covariance pair or a date that is not a session | The table "`erc_weights` and `erc-v1`, exact" (D-214, D-215) | R-810, R-811, R-928, R-929 |
| 6.8 `trend-ema-v1`: normalised weights `w_k`, no order of the sums, no rule for `trend_ema_months = 0` | Raw weights, each sum divided once; `Invalid` before the session check (D-216) | R-808, R-926 |
| 6.8 `xsmom-v1`: "N < 2 gives signal 0", a formula that divides by 0 for equal ranks | Signal 0 for every eligible ETF (D-217) | R-809, R-927 |
| 6.5 `select_pairs`, `pair_position`: no precondition, no NaN rule, no rule for a spread that closes and reopens in one element | The table "`select_pairs`, `pair_position` and `pairs-ggr-v1`, exact" (D-218) | R-812, R-813, R-930, R-931 |
| 6.8 `pairs-ggr-v1`: no rule for a missing close on `d0` or in the trading period, for `pairs_count = 0`, for a non-finite close or for a date that is not a session | The same table (D-220) | R-814, R-932 |

Statements of revision 6 that specify code not yet written and change no built behaviour: the session check of the wrapper of `registry::build` (6.5; step H38; D-222; R-822).

### 6.20 Revision 7: behaviour that changes against the built chains and the landed code

No landed file changes. Every other statement added by revision 7 describes the code as built.

| Interface | As built | After revision 7 | Requirement |
| --- | --- | --- | --- |
| `lazy-prices-v1` (`LazyPrices::signals`; H35 at `9e66b9e`, chain `strategy-features`, integrated) | Only the newest `sim_cosine` point before `cut(a)` is read. A point released in the trade month `T` makes the stock `not_in_window` from its release to the end of `T`, also when an older point lies in `T-1` to `T-3` | The point read is the newest one released before month `T` (D-224): the stock keeps the signal of the older point through `T`. A stock whose points before the cut all lie in month `T` stays `not_in_window`. Every test of `crates/strategy/tests/lazy_prices.rs` passes unedited. Step H48, chain `strategy-lazy-month` | R-933, R-819 |

Reasons that change with it for a value that is not finite, which lies outside the precondition (R-718) and occurs only on a `MemoryView`: a NaN point of month `T` over an eligible older point was `no_feature` and is skipped; a NaN point of month `T` with no older point, or over an older point outside the window, was `no_feature` and is `not_in_window`; a finite point of month `T` over an older NaN point was `not_in_window` and is `no_feature`.

Earlier text of this document that the built code overrides:

| Earlier text | As built, now stated | Requirement |
| --- | --- | --- |
| 6.5 `alpha_ops.rs`: "a window longer than the series gives None", with no rule for `d = 0`, for `d = len` in `delay` and `delta`, for a constant series outside `correlation` or for fewer than two closes | The table "The alpha operators, `alpha_value` and `Alpha`, exact" (D-225) | R-815, R-934 |
| The edge-case row of R-815 to R-817: "constant series: `None`" | It holds for `correlation` only; `sum`, `ts_min` and `ts_max` give a value (D-225) | R-815, R-934 |
| 6.5 `alpha_value`: "None for an unknown id or too few bars", with no form of the ID and no count of bars | The bare number; 10, 6, 2, 20, 1 bars; `Some(NaN)` for the undefined correlation of `006` (D-226) | R-816, R-935 |
| 6.8 All `alpha101-*`: the two reasons with no order and no rule for a missing session, a field that is not finite, a symbol of another kind or a date that is not a session | The same table (D-227) | R-817, R-936 |
| 6.8 `gpa-v1`: no rule for an infinite value, for a date that is not a session or for a financial stock without a feature | The table "`gpa-v1`, `lazy-prices-v1` and `sestm-v1`, exact" (D-228) | R-818, R-937 |
| 6.8 `lazy-prices-v1`: no rule for an `asof` with no later session, for a financial stock or for the order of the two reasons | The same table (D-229) | R-819, R-938 |
| 6.8 `sestm-v1`: "the N greatest get 1, the N least get -1, ties by symbol order"; no format of `period`; no rule for a value that is not finite or for a newer point of another period | One order, the first N long and the last N short; the ISO date; `no_feature` (D-230) | R-820, R-939 |

No statement of revision 7 specifies code not yet written other than step H48.

### 6.21 Revision 8: behaviour that changes against the built chains and the landed code

No built behaviour and no landed file changes. One interface is added; every other statement of revision 8 on built code describes it as built.

| Interface | As built | After revision 8 | Requirement |
| --- | --- | --- | --- |
| `pt_store::db::Store`, document reads (`crates/store/src/pit.rs`; D56 at `1114b1f`, chain `store-features`, in review) | `documents_before(&DocumentQuery)` is the one read: every document of every kind, entity and sanitiser version before the cut; `DocumentRow` holds `record_id` and no entity, kind or record field | `documents_of(&DocumentScope) -> Result<Vec<ScopedDocument>, StoreError>` is added beside it, with `DocumentScope` and `ScopedDocument` (6.3; D-232). `documents_before`, `DocumentQuery`, `DocumentRow` and every test of `crates/store/tests/pit_documents.rs` are unchanged. Step D72, chain `store-document-scope` | R-940 |

Earlier text of this document that the built code overrides, or that revision 8 completes:

| Earlier text | As built, now stated | Requirement |
| --- | --- | --- |
| 6.3 names `NewDocument`, `DocumentRow`, `DocumentQuery`, `NewFeature`, `FeatureRow`, `UniverseMember`, `NewTextModel` and `TextModelRow` without fields or derives | The code block of 6.3: one field per column (D-191 extends to `pit.rs`; D-233 to D-236) | R-717 to R-720, R-941 to R-944 |
| 6.3 `records_without_document` and `documents_before`: no row order; no statement on the kinds, the versions or the hash | "Documents, exact" (D-233) | R-717, R-941 |
| R-718 "ignore an exact duplicate" with no definition; no error variant for a value that is not finite; no rule for a repeat inside one batch | "Features, exact" (D-234) | R-718, R-942 |
| 6.3 `put_universe_snapshot`: "rows of a stored date are not replaced"; no shape of `UniverseMember`; no rule for empty rows, a repeated symbol or another kind | "Universe snapshots, exact" (D-235) | R-719, R-943 |
| 6.3 `text_model_before`: "greatest fitted_through < session" with no rule for two versions of one date | "Text models, exact" (D-236) | R-720, R-944 |
| 6.8 Headline sanitiser, Feature `sim_cosine`, Feature `sestm_score`, SESTM training set and 6.9 `headlines` name no read; the plan named `documents_before` for G48 and U13 and no read for G46, G51, G52 | "Document readers, exact" (D-237) on `documents_of` (D-232) | R-940; R-729, R-730, R-731, R-735, R-827 |
| 6.8 `clean`: the ranges by their ends; R-879 tests the first and the last code point of each | Every code point of each range, 160 in all (D-238) | R-879, R-945 |
| R-880: "cap one under the length" with no result | `clean(b"abc def", 6)` gives `abc de`, `truncated == true`, as `crates/text/tests/clean_cap.rs` asserts (D-238) | R-880 |
| 6.7 `parse_reply`, message: `Malformed`, with no statement on its text | The variant is pinned; the inner text is not an interface (D-238) | R-882 |
| 6.3 `execute_raw`: "A test reads a row with its own `rusqlite` connection or through a repository function" | A test that holds only the `Store` counts rows through `execute_raw` and a temporary table, as built by D63 (D-238) | R-886 |

Statements of revision 8 that specify code not yet written: `documents_of` (step D72) and the rows of "Document readers, exact" for the steps G46, G48, G51, G52 and U13.

### 6.22 Revision 9: behaviour that changes against the built chains and the landed code

No behaviour of a built or landed source file changes. One landed test file changes; every other statement of revision 9 on built code describes it as built.

| Interface | As built | After revision 9 | Requirement |
| --- | --- | --- | --- |
| `crates/alpaca/tests/http_direct.rs` (landed with chain `alpaca-direct`; E45 at `8165c39`) | The test sets six proxy variables, removes `NO_PROXY` and `no_proxy`, restores none of the eight, and passes on any error of its one `accept` (`is_err()`) | The test saves the eight variables before it sets them, restores all eight after the call, and passes only when the `accept` returns `ErrorKind::WouldBlock`, as `crates/ops/tests/alert_direct.rs` does (section 10; D-244). `crates/alpaca/src/http.rs` is unchanged. Step E46, chain `alpaca-direct-test` | R-906 |

Earlier text of this document that the built code overrides, or that revision 9 completes:

| Earlier text | As built, or as now specified | Requirement |
| --- | --- | --- |
| 6.4 `parse_instant`: the signature with "D-132"; R-771 names no return type, no clock change, no fraction of a second and no date alone in summer | "`parse_instant`, exact" (D-243), as built by S01 | R-771, R-947 |
| 6.4 `extract`: the signature only; R-772 to R-775 name no error variant for a wrong pointer and no rule for a number with a fraction, a boolean, a `null`, an array, an object or a missing field | "`extract`, exact" (D-240 to D-242); not yet built | R-772 to R-775, R-946 |
| 6.4 `Extracted` and `Rejected`: no derives | `Debug, Clone, PartialEq, Eq` on both (D-241) | R-946 |
| 6.4 `StoreView::load`: "for each symbol, every feature row"; no store read lists the feature names of a symbol | The three names of 6.4 and the tie by store `id`: "`StoreView` features, exact" (D-246), as built by G54 | R-725, R-949 |
| 6.5: "`params_canonical` lists every parameter", with no text for `tsmom-combo-v1` | The text of the inner `Tsmom` with the fixed lookbacks (D-245), as built by H22 | R-824, R-948 |
| R-821: "for each of the sixteen IDs", with no fixture | The fixture of the committed `crates/strategy/tests/registry.rs` (D-245) | R-821 |
| The edge-case row shared by R-821, R-822, R-824 and R-825: `NotASession` from the wrapper "for each ID" | The session check is R-822 only (D-222); each requirement has its own row, and the three others state `n/a (R-822)` (D-245) | R-821, R-822, R-824, R-825 |
| R-939 case (1): "at 13:00:00Z" and "at 11:00:00Z", with no date | 2024-03-28T13:00:00Z and 2024-03-28T11:00:00Z, as the committed test of H55 holds (D-247) | R-939 |

Statements of revision 9 that specify code not yet written: "`extract`, exact", for the steps S02 (uncommitted; its locked test is unedited), S22, S05, S06 and S07.

### 6.23 Revision 10: behaviour that changes against the built chains and the landed code

No behaviour of a built or landed source file changes, and no test file of a committed step changes. Every statement of revision 10 on built code describes it as built.

Earlier text of this document that the built code overrides, or that revision 10 completes:

| Earlier text | As built, or as now specified | Requirement |
| --- | --- | --- |
| 6.3 and 6.4: `request_key` is a column and a field, with no rule for its content | "Request key, exact" (D-249): as built by S04 for a request without a placeholder; specified for S13, S16 and S17 | R-781, R-782, R-785, R-786, R-951 |
| The edge-case row shared by R-782 to R-784: "a failed `put_records` stores the payload and the fetch row and counts `errors`" | A store failure ends the tick with `SourcesError::Store`; the fetch row and the payload stay (D-251), as built by S04. The row is split per requirement | R-782, R-784, R-951 |
| R-784 and the 6.4 paragraph on a 3xx reply: no rule for the body of a reply whose status is not 200 | Not stored (D-250), as built by S04 | R-784, R-951 |
| 6.4, the comment of `Transports`: a `None` transport "is logged as a fetch with status 0 and counted in `errors`", with no count of `fetched`; R-782 and R-784 name no `fetched` and no `fetches.error` for a failed request | "`tick`, exact" (D-253), as built by S04 | R-784, R-951 |
| 6.4 `Fetched`, `HttpTransport`, `Transports`, `SourceReport`: no derives | `Fetched` and `SourceReport`: `Debug, Clone, PartialEq, Eq`; `HttpTransport`: `Debug`; `Transports`: `Clone, Copy` and a `Debug` of presence (D-252, D-253) | R-950, R-951 |
| R-777: "the expanded path"; "configured host only", with no rule for a request that does not start with `/`; `SourcesError::Host` and the timeout error without their fields; "a missing secret returns `SourcesError::Secret("fred")`", where `fred` is the source name and the key name | "`HttpTransport`, exact" (D-252), as built by S03 | R-777, R-950 |
| 6.13 `Path(String)`: one use, by `FileTransport` (R-780) | Also the refusal of `HttpTransport::get` (D-252) | R-950 |
| 6.4 `new` and `with_base_urls` take `sleeper`, with no statement for the steps before S09 | Accepted and dropped until S09 (D-252) | R-778 |
| R-823: "the fourteen new IDs", with no list and no fixture | The list, and the fixture of the committed `crates/validate/tests/strategy_no_lookahead.rs` (D-254), as built by V30 | R-823 |

Statements of revision 10 that specify code not yet written: "Request key, exact" for the steps S13 (the due check reads the key), S16 (the key of a fan-out request and of a request with `{from}` or `{to}`) and S17 (the key of a document request; a `document_url` that the transport refuses); the stored `sleeper` for S09 (R-778); the unstored body of a failing reply and the `fetches.error` texts for S15 (R-784).

One gap line is closed without a change: the fixture of the committed `crates/sources/tests/tick_basic.rs` holds `[ingest] user_agent = "pt-test/1.0"`, so `parse` accepts its `http` sources; the rule that an `http` source needs `ingest.user_agent` (6.2, R-702) behaved as specified.

### 6.24 Revision 11: behaviour that changes against the built chains and the landed code

One behaviour of a built source file changes: the value rule of `crates/agent/src/proposal.rs` (`decisions.md` Q-R18, D-256), built by step U29 with a red phase. No test file of a committed step changes: `crates/agent/tests/proposal_valid.rs` passes unedited before and after U29, because `Decimal` equality is by value. No landed code changes.

| Input | As built by U02 at `45123f7` | From step U29 | Requirement |
| --- | --- | --- | --- |
| A string value with a zero after the fourth decimal place: `"0.60000"`, `"1.00000"` | `too_many_decimals` | Accepted as 0.6 and 1 | R-952 |
| The decimal held by `Allocation` and written by `to_json` for `"0.60"`, `"1.0000"`, the number `1.0`, the number `-0` | The scale read: `0.60`, `1.0000`, `1.0`, `0.0` | Normalised: `0.6`, `1`, `1`, `0` | R-952 |
| Two replies that state one allocation with different trailing zeros | Two `allocation_json` texts | One text | R-952 |
| A string of more than 28 decimal places | Read rounded to 28 places and refused as `too_many_decimals`, whatever its value | Read rounded to 28 places and judged by that value: forty places of `0.6000...` are 0.6 | R-952 |

Earlier text of this document that the built code overrides, or that revision 11 completes:

| Earlier text | As built, or as now specified | Requirement |
| --- | --- | --- |
| 6.6 and R-740: "the canonical text", with the temperature rule and the length prefix of a tool name only | "Agent ID, exact" (D-260), as built by U01 | R-740, R-957 |
| 6.6 `pub struct BundleInputs { /* section 6.9 */ }`; 6.9 names sixteen keys and no Rust field, no JSON shape of a row and no order among rows equal in the Order column | The field list of 6.6 and "Bundle, exact" (D-261) | R-741, R-953 to R-956 |
| 6.9 "decimals and instants as strings", with no form of an instant | `instant_text` (D-261), also for the tool results | R-741, R-746, R-738 |
| 6.9 "floats as `serde_json` prints `f64`" beside `CLAUDE.md` "prices are decimals" | `f64` for `close`, `sim_cosine`, `gpa`, `sestm` (D-257) | R-954 to R-956 |
| 6.9 `version`, with no source | `BUNDLE_VERSION` (D-261) | R-741 |
| 6.9 `previous_allocation`, with no shape when it is not `null` | The object of `proposal::to_json` (D-261) | R-954 |
| 6.9 `backfilled`: "Count of bundle records with `backfilled = 1`"; R-736 "`backfilled` counts the listed records" | A row flag in `MacroRow`, `EventRow`, `FilingRow`, `HeadlineRow`; `build` writes the count of the rows it writes (D-261) | R-736, R-953, R-955, R-956 |
| 6.8 "Document readers, exact", row Bundle `headlines`: no source of the flag of a headline row | The record of the document, through `records_before` (D-262) | R-827 |
| 6.9 Proposal: "at most 4 decimal places" | The value rule (D-256) | R-952 |
| 6.9 Proposal: eight reasons, with no order among them, none for a missing `allocation`, and no stored text | "Proposal, exact" (D-258, D-259), as built by U02 | R-747, R-748, R-958 |
| R-748: "`NaN`, `1e400` and a nested object give `out_of_range` or `not_json`" | `not_json` for all three (D-259), as built | R-748 |
| R-747: "gives weights 0.6, 0" | One entry per allocatable ID, the omitted one at 0 (D-259), as built | R-747 |
| The edge-case row of R-747 and R-748: "4 decimals accepted, 5 refused" | Four places accepted; a value that needs five refused (D-256) | R-748, R-952 |
| 6.13 `Proposal(String)`, with no content of the field | The bare reason name (D-259), as built | R-958 |
| `plan.md`, step U03: one step for the whole builder | U03, U30, U31, U32, U33 (D-264) | R-741, R-953 to R-956 |

Statements of revision 11 that specify code not yet written: the field list of 6.6 and "Bundle, exact" for the steps U03, U30 to U33 and U15; "`BundleInputs`, filled" for U05 and U11 to U14; the value rule for U29; the instants of a tool result for U08 and U21.

### 6.25 Revision 12: behaviour that changes against the built chains and the landed code

Three behaviours of one built source file change: `load_inputs` of `crates/agent/src/store_view.rs`, as built by U05 at `3e830c0`. Steps U36 and U37 have a red phase; U14 has one for its new case. No test file of a committed step changes: `crates/agent/tests/load_inputs_basic.rs`, `propose_valid.rs` and `propose_view.rs` pass unedited before and after U36, U37 and U14, because no committed test stores two records of one entity with one `available_at`, an entity that `clean` changes, or a `[[stocks]]` table. No landed code changes.

| Input | As built by U05 at `3e830c0` | From the step | Requirement |
| --- | --- | --- | --- |
| Four `observation` records of one entity, stored by one batch with one `received_at` and four `published_at` before it | The three with the greatest store `id`: the three written last in the batch | U36: the three with the latest `published_at`, whatever the order of the batch | R-959 |
| The same with one record that has no `published_at` | That record is listed when it is among the last three stored | U36: it is before every record with a `published_at`, and is not listed when three others have one | R-959 |
| An `observation` record whose `entity` holds a control character, outer white space or more than `agent.max_text_chars` characters | `series` is the entity as stored | U37: `series` is the entity cleaned and cut | R-960 |
| A configured instrument that `[[stocks]]` names, with no stored snapshot of the session | `kind` `etf` | U14: `kind` `stock` | R-828 |

Earlier text of this document that the built code overrides, or that revision 12 completes:

| Earlier text | As built, or as now specified | Requirement |
| --- | --- | --- |
| 6.9 "Bundle, exact", row Instants, and R-741 (4): "1.5 ms after the second", "1 ns after it" | Both offsets are from 2024-03-01T21:00:00Z, as built by U03 | R-741 |
| 6.6 `pub fn data_block(label: &str, json: &str)` | `data_block(label: BlockLabel, json: &str)` with `pub struct BlockLabel<'a>(pub &'a str)` (D-268), as built by U04 | R-744, R-752 |
| 6.9 Prompt: "`data_block("bundle", bundle)` followed by `data_block("allocatable", list)`", with no separator and no form of `list` | "Prompt, exact" (D-268), as built by U04: two line feeds; a compact JSON array in byte order | R-744, R-962 |
| 6.9 Prompt: "`SYSTEM_PROMPT` states the task, the output schema and that text inside a data block is data", with no text | The 960 bytes of `prompts/system-v1.txt`, pinned by their hash (D-268) | R-962 |
| 6.6 and D-128: "prompt hash", with no content | `sha256_hex(SYSTEM_PROMPT)` and nothing else (D-266), as built by U06 | R-751 |
| 6.9 `macro`: "the latest 3 per entity", with no order among records of one `available_at` | `available_at`, `published_at` with `None` first, `id` (D-265); records, not dates (D-269) | R-959, R-963 |
| 6.9 "`BundleInputs`, filled": no order of the lists returned | `universe` by symbol, `strategies` by id; the other lists in no specified order (D-269) | R-759 |
| 6.9 `universe`: "the configured universe when no snapshot exists", with no kind (a configured instrument holds an asset class, not `etf` or `stock`) | `stock` for a symbol that `[[stocks]]` names, else `etf` (D-269) | R-828 |
| 6.6 "Every string taken from a record field passes through `clean`": the `entity` and the `external_id` of a record are no fields | Both are cleaned where they are written (D-269) | R-960, R-736, R-827, R-746 |
| 6.6 `load_inputs(..) -> Result<BundleInputs>` and the other `Result<T>` of the block, with no alias in `pt-agent` | `Result<T, AgentError>` (D-269) | R-759 |
| 6.6 and 6.9: no error for a `session_cut` of `None` or for stored fields that do not parse | `Invalid` and `Store` (D-269), as built; the variant is the interface | R-963 |
| D-263: a text of a row is cleaned; R-759 asserts no cut of a long `value` | A `value` or a `date` of 5,000 characters is cut to `agent.max_text_chars` (D-269), as built | R-963 |
| 6.9 "`BundleInputs`, filled", row `macro_rows`: "one row per listed `observation` record", with no bound of the read | One read of every `observation` record before the cut, measured at T3 (D-267) | R-961 |
| R-751: "the bundle hash and a `prompt_sha256`", with no source of either | "`propose`, as built by U06" (D-266, D-270) | R-751 |
| 6.3 `model_calls` and `proposals`: `created_at` and `latency_ms`, with no source in `propose` | "`propose`, as built by U06" (D-270); `latency_ms` 0 for a call without a reply, from U25 | R-751, R-753 |

Statements of revision 12 that specify code not yet written: the tie order for U36; the cleaned `series` for U37 and the cleaned entity for U12, U13 and U08; the kind of a configured instrument for U14; `latency_ms` 0 of a failed call for U25; the measure for U38; `BlockLabel("tool")` for U09.

### 6.26 Revision 13: behaviour that changes against the built chains and the landed code

Two behaviours of built code change: `parse_call` of `crates/agent/src/toolspec.rs`, as built by U07 at `77e591b`, and `source_base_urls` of `crates/cli/src/cmd_ingest.rs`, as built by R79 at `7408ac4`. Steps U42 and R106 have a red phase. One committed test file changes, by one line: the struct literal of the helper `parse` of `crates/agent/tests/toolspec.rs` gains `stocks: &symbols,`, so its cases keep their results. `crates/agent/tests/tools_records.rs`, `crates/cli/tests/ingest_tick.rs` and `crates/cli/tests/common/sources.rs` pass unedited before and after every step of the revision: no committed test passes an empty override, and none calls `features` for a symbol outside the stocks of its helper. No landed code changes.

| Input | As built | From the step | Requirement |
| --- | --- | --- | --- |
| `parse_call("features", {"symbol":"SPY","name":"gpa"}, ..)` with SPY in `[[universe]]` and not in `[[stocks]]` | `Ok(Features { .. })` (U07): the universe is the one symbol limit | U42: `Err(Tool("symbol is not a stock"))`; `ToolLimits` holds the field `stocks` | R-965 |
| `trader ingest tick` with `PT_SOURCE_URL_<NAME>` set and empty | Read as unset (R79): the source is fetched from `sources[].host`, or counted with `errors=1` when its transport is not served | R106: exit 1, empty standard output, no request, the store not opened | R-969 |

Earlier text of this document that the built code overrides, or that revision 13 completes:

| Earlier text | As built, or as now specified | Requirement |
| --- | --- | --- |
| 6.6: "A refusal is returned to the model as `{"error":"<reason>"}`" | `{"error":"<Display of the AgentError>"}`, so `{"error":"tool call refused: <reason>"}` for a refused call (D-275): as built by U08 for `execute`, specified for U09 | R-752, R-967 |
| 6.6, table of the tools, `features`: "symbol not in `[[stocks]]`", beside `ToolLimits { tools, symbols }` | `ToolLimits.stocks` and the reason `symbol is not a stock`, from U42 (D-272) | R-965 |
| 6.6: `pub fn definitions() -> serde_json::Value;`, with no content, and no step that builds it | "Tool definitions, exact" (D-273); step U41 | R-964 |
| 6.6: `ToolCall`, `ToolLimits` and `ToolEnv` without derives | `Debug, Clone, PartialEq`; `Debug, Clone, Copy`; a hand-written `Debug` (D-274, D-275), as built | R-966, R-967 |
| 6.6: `parse_call(name: &str, arguments_json: &str, ..)`, against ST-13 | The ST-13 exception of `standards.md` 5.2 (D-274, `decisions.md` Q-R25) | R-966 |
| 6.6, table of the tools: no reason text, no order of the checks, no rule for `null`, for the empty entity, for a repeated key, for a number written `5.0`, and "`name` not one of 6.4" | "Tool calls, exact" (D-274), as built by U07 | R-745, R-966 |
| 6.6: "`records` ... `days`", with no start of the window, and no rule for a field name | `cut_at - days * 24 h`, inclusive; names as stored (D-275), as built by U08 | R-746, R-967 |
| 6.6: "`features`, `records`, `universe`, `list_strategies` read `env.store` and `env.cfg`", with no source of the universe rows | `load_inputs`, with its record read (D-275), as built by U08 | R-746, R-967 |
| 6.10: "`PT_SOURCE_URL_<NAME>` (the name in upper case)" and "refused with exit 1 before any request" | "`trader ingest tick`, exact" (D-276): every source, before the store is opened; an empty value refused from R106 (D-277) | R-767, R-968, R-969 |
| 6.10, row `trader ingest tick`, with no line for a failed fetch or a second tick; `docs/design/codebase-audit`: a command with a minimum stage loads the Alpaca keys | The lines of "`trader ingest tick`, exact"; no Alpaca key for `ingest tick` and `ingest probe` without an `alpaca` source (D-276), as built by R79 | R-767, R-968, R-856, R-875 |
| R-874: no secrets map before step R85 | An empty map (D-276), as built by R79 | R-968, R-874 |
| R-855: `backfilled=<n>` | `backfilled=2` (D-276) | R-855 |
| 8.1: "The one unit test inside a source file is that of `crates/text/src/sestm.rs`" | Two files: `sestm.rs` and `crates/agent/src/proposal.rs` (D-279) | R-747 |

Statements of revision 13 that specify code not yet written: the eight definitions for U41; the stock rule for U42; the tool message of a refused call, the `tools` of a request and `ToolLimits` from the config for U09; the empty override for R106; the status line for R83; no Alpaca key for `ingest probe` for R84; the secrets map for R85; the client of an `alpaca` source for R86.

### 6.27 Revision 14: behaviour that changes against the built chains and the landed code

One behaviour of built code changes: the limit test of `propose` in `crates/agent/src/run.rs`, as built by U09 at `efeda6f`. The fix-up of U09 (`652cdb8`) builds it in the reopened chain `agent-toolbox`, after the review of the chain returned changes requested on U09 (`decisions.md` "Revision 14", last entry); no step is added for it. The five tests of `crates/agent/tests/propose_tools.rs` at `efeda6f` pass unedited before and after the fix-up, which adds three tests to that file. One landed test file changes: `crates/cli/tests/help_flags.rs` gains `--session` in its array `DESIGNED` and one test, in the commit of R80. No landed source file changes.

| Input | As built | From | Requirement |
| --- | --- | --- | --- |
| A tool reply of `k` calls when `n` calls were answered for the seed and `n < agent.max_tool_calls < n + k` | U09 at `efeda6f`: the `k` calls run, the seed goes on, and the count passes the limit | The fix-up of U09: status `error`, reason `tool_limit`; none of the `k` calls runs; no further request for the seed | R-752, R-972 |
| A help text of `trader` that offers `--session` | The landed `help_flags.rs`: `every_flag_in_every_help_text_is_a_designed_flag` fails on a flag outside its 21 | R80: `--session` is the 22nd entry of `DESIGNED` | R-970 |

Earlier text of this document that the built code overrides, or that revision 14 completes:

| Earlier text | As built, or as now specified | Requirement |
| --- | --- | --- |
| 6.9: "while the reply has `tool_calls` and fewer than `agent.max_tool_calls` were executed, execute each in order" and "a reply with `tool_calls` at the limit" | The cap of 6.9 "`propose`, tool turns": the calls of a reply run only when all of them fit (D-281) | R-752, R-972 |
| 6.9 and R-752: no reason for `max_tool_calls = 0`, no return value and no rows of a seed that ends at the limit | `tool_limit`; `Ok` with the outcome `(seed, "error")`; one `proposals` row; the reply logged `ok`; the next seed runs (D-282), as built by U09 | R-752, R-972 |
| 6.7 gives the wire format; 6.9 states no content of the assistant message and of the `tool` messages that `propose` sends | Row "Answer to a tool reply" (D-282), as built by U09 | R-752, R-972 |
| 6.6: `ToolLimits { tools, symbols }`, with no source of `symbols` | The `[[universe]]` symbols, without the risk-free symbol (D-282), as built by U09 | R-752, R-972 |
| 6.10, row `trader agent propose`: "0; 1 when the primary seed is not `valid`" | Also 2 on an argument error and 4 below stage `dry_run`; "`trader agent propose`, exact" (D-283) | R-859, R-971 |
| R-859, edge classes I and T: no exit code, no message and no order for a date that is no session, a session that is not complete, a bad endpoint and an incomplete `[model]` | The order, the exit codes and the four word groups of "`trader agent propose`, exact" (D-283) | R-859, R-971 |
| R-876: the two checks of a given `--session` date | R-859, built by R80; R-876 keeps the default session and `no completed session` (D-283) | R-859, R-876 |
| 6.10: `trader agent propose [--session <date>]`, the flag optional | Required until R90 (D-283) | R-859, R-876 |
| R-859: no statement for a second run after a seed that is not `valid` | The stored statuses and the same exit rule (D-283); proven by R107 | R-859 |
| `docs/design/paper-trader-fixes`, R-550 and its test: 21 flags | 22 flags (D-280) | R-970 |

Statements of revision 14 that specify code not yet committed: `trader agent propose` and the array `DESIGNED` for R80; the optional `--session` for R90; the lines of a refused final reply and of a second run for R107.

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
| D-134 | `backfilled` = published before the source's first fetch started. Revision 4 (D-198): the first fetch with status 200 | A flag set by the owner | Computable at insert; `decisions.md` Q4, Q-R10 |
| D-135 | Text and fundamentals reach strategies only as rows of `features`, read through `HistoryView::feature` | Strategies reading the store | S1-X08; strategies stay pure; replay reads the same rows |
| D-136 | Sanitising: lossy UTF-8 decoding, control characters and the invisible format characters of D-167 removed, white space collapsed, markup removed, length cap. No Unicode normal form, no stemming, no lemmatising, no proper-noun removal | A stemmer crate and word lists | S167-X09 to S167-X11 name tools outside the digest and the workspace; Q8 rule 6: recorded divergence, one trial |
| D-137 | A new config key enters the canonical hash text only when off its default. Revision 3 (as built by C28): `[[sources]]` and `[[stocks]]` have no default entry, so a non-empty list writes its length and every field of every entry in file order, with `fields` in key order; `model.training_cutoff` has no default value and writes a line only when set | Always | Section 3: a landed config keeps its hash |
| D-138 | Stock metadata is the table `[[stocks]]` | New fields on `[[universe]]` entries | `Instrument` is a landed boundary type (standards precedence row 1) |
| D-139 | `universe_snapshots` is written once per session from the first ingest day; a backtest of a `Stock` tool is recorded under the family `<id>+survivorship-biased` and prints `survivorship_biased` | A historical constituent list | `decisions.md` Q4a; S1-R30, S154-X12, S155-X09, S144-X06 |
| D-140 | One registry in `pt-strategy` maps IDs to strategies for `run`, `backtest`, replay, the tools and the blend | A list per caller | Five callers |
| D-141 | No new sizing rule: the landed portfolio volatility target stays; `vol_state` reports S122, S139 and S82 quantities as information | An inverse-variance strategy | Q8 rule 2 (K23, K24, K25, K27, K28, K30, K31, K33, K967, K1398, K1480); a second scaling would be renormalised away by the landed sizing |
| D-142 | `tsmom-combo-v1` is the landed estimator with three lookbacks, over the symbols that pass the close guard of D-208 (amended by revision 5) | A new estimator | S5-F02; K35 lists it as one of several definitions, each its own tool |
| D-143 | `sma10-v1`: the current month's latest close is one of the ten; equality is cash; adjusted closes | Excluding the current month | K195, Q8 rule 6; one registered trial |
| D-144 | `trend-ema-v1`: n = 5 through `alpha = 1/5`; the volatility includes the latest change; `sign(0) = 0`; weights renormalised over the window | n chosen by search | K1441, K32, Q8 rules 3 and 6; no parameter search |
| D-145 | `xsmom-v1`: skip month kept; ranks ascending with mean ranks for ties; `c_t` replaced by unit gross | No skip | K34, K1450; S134-R037; Q8 rules 4 and 6 |
| D-146 | `erc-v1` (rewritten by revision 6): `erc_weights` iterates the damped update `x_i <- sqrt(x_i / beta_i(x))`, normalised to sum 1, from `1/n`; fallback to inverse volatility. Its fixed points are those of S147-F106: `x_i beta_i(x)` equal for all i (S147-F105, S147-D13) | The update as S147-F106 prints it, applied elementwise (the earlier text of this row); the least-squares program of S147-F103 | `decisions.md` Q-R11 (owner), as built by H26: the printed update has period 2 on every diagonal covariance of unequal variances and cannot give the diagonal case of R-810 with `converged == true`; K1561: S147 defers the algorithm to a source outside the digest; K1566; no solver crate. Measured by `decisions.md` Q-R11 on 2,000 random one-factor covariances, n 2 to 12: the damped update converges on 1,595, the printed one on 373. `standards.md` section 4 row 26 |
| D-147 | `pairs-ggr-v1`: non-overlapping calendar half-years; state replayed from `d0`; entry measured from the formation mean; the liquidity filter uses the formation window only | Monthly overlapping portfolios; a full-sample filter | K1774; Q8 rule 3 for the filter of S169-R086 |
| D-148 | Five alphas whose operators and inputs S149 defines fully; all traded delay-1; windows end at the signal date; Alpha#101 as S149 prints it | All 101 | K1547, K1551, K1552, K1576; Q8 rules 3, 4, 6; `vwap`, `cap` and industry data are not stored |
| D-149 | `gpa-v1`: available at the filing acceptance time; breakpoints over the configured stocks; SIC 6000 to 6999 excluded | The June lag; NYSE breakpoints | `decisions.md` Q4a; K1686, K1687 |
| D-150 | `lazy-prices-v1`: the prior-year same-period report; three-month holding; quintiles over the eligible configured stocks. Amended by revision 7: the report read is the newest one released before the trade month (D-224) | The prior month's distribution over all stocks | K1727, K1728, K1729, K1730, K1744; Q8 rule 4 (prose over caption) for the holding period; the configured universe is too small for a separate breakpoint sample; `decisions.md` Q-R12 for the report read |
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
| D-186 | A closing tag of `table`, `script` or `style` is `</name`, zero or more white-space characters, then `>`; one new step (T15) in chain `text-markup-close`; `SANITIZER_VERSION` stays 1 | The exact text `</name>` only (as built: `</table >` drops the rest of a filing); a full HTML parser crate | `decisions.md` Q-R6 (owner); HTML allows white space after the name of an end tag; no document row is stored yet |
| D-187 | `parse` refuses a `sources[].host` whose host text holds `@`, `\` or a white-space character, naming `sources[<name>].host` without the host value; a port stays unchecked text; one new step (C34) in chain `config-sources-host` | Leaving userinfo to the transport; parsing the host with a URL crate | `decisions.md` Q-R7 (owner): a credential in a host would reach error texts and the append-only `fetches.error`; no dependency is added |
| D-188 | The scheduled timing job runs `cargo test --workspace --locked --release -- --ignored`; every bound of 8.3 and of landed GR-24 is a release-profile bound; the Proof of each uncommitted `#[ignore]` step gains `--release`; one step (Z21) of chain `guardrails` edits `t3.yml` | The debug profile (the `bocpd` test took 0.97 to 1.32 s of its 1 s bound in debug before the log-gamma cache, 0.25 to 0.30 s after it, 0.06 to 0.07 s in release); a looser bound | `decisions.md` Q-R4 (owner); T3 reports and gates nothing |
| D-189 | `ModelClient::new(endpoint: &str, path: &str, timeout: Duration)` keeps its signature under an ST-13 exception; the path rule, the joined-URL check and `max_redirects(0)` of X02 are ratified | A `ModelPath` newtype (edits a built step and its locked tests) | `decisions.md` Q-R5 (owner); swapped arguments return `EndpointNotAllowed`; precedent codebase-audit Q8, Q10 |
| D-190 | `strip_markup` is ratified as built by T02 and its review: the rules of the table "`strip_markup`, exact" in 6.8 other than the closing tag | A digit share over raw markup; nested tables ending at the first closing tag; dropped items leaving nothing | `decisions.md` "Revision 3"; S165 states the 15% rule only; a share over raw markup counts attribute digits |
| D-191 | `bundles` is ordered by `session`, then `sha256`, for one agent and for all; `NewBundle.version` is `u32`; the repository types of `agent.rs` have one field per column; every instant written or compared by `agent.rs` and `pit.rs` has nine fractional digits | Whole-second text as in `ops.rs` (two texts of unequal length do not order as their instants: `.` sorts before `Z`); an unspecified order for `None` | `decisions.md` "Revision 3", as built by D53; ST-36 compares `available_at` as text |
| D-192 | Config validation is ratified as built by C22, C24, C26: a `}` with no open `{` is literal; `fields.external_id` and `fields.published_at` are both required except for `document`; a stock error reads `stocks[<symbol>].<key>`; the order inside one stock entry is not an interface; `[agent]` ranges are checked always in key order and the `tools` rules only when enabled; a tool ID is 1 to 40 characters with no character-set rule | Refusing a stray `}`; checking the tool list of a disabled agent | `decisions.md` "Revision 3"; R-705 states the list rule "when enabled", and R-704 already checks `[model]` ranges always |
| D-193 | `bocpd`: the empty slice is checked first; which `OutOfDomain` message is returned for several broken rules is not an interface; a non-finite summary is `OutOfDomain`; the speed test reads 2,520 seeded returns uniform in about +-2% with `lambda = 250`, `a = 1`, `b = 0.0001`, `tail_mass = 1e-4` | Pinning the message order; returning a summary with NaN fields | `decisions.md` "Revision 3", as built by M25 and M26 and fixed in review |
| D-194 | Every HTTP agent sets `.proxy(None)`: `HttpClient::with_timeout` (E45), the webhook agent of `alert.rs` (Q23), `HttpTransport` (S03), and `ModelClient` as built. The constraint "no source file of `pt-ops` changes" yields for the one call in `alert.rs` | Honouring a proxy for the live Alpaca endpoints or the webhook | `decisions.md` Q-R8 (owner): direct only, everywhere. `ureq` 3.5.2 reads `ALL_PROXY`, `HTTPS_PROXY`, `HTTP_PROXY` and their lower-case forms into every agent; the proxy would receive the key headers, a source key or the alert text |
| D-195 | `HttpClient::with_timeout` (E44) and `HttpTransport` (S03) set `.max_redirects(0)`. A 3xx Alpaca reply reaches the landed `read_reply` and is `Rejected { status, message }`: one request, not retried, no status added to `is_order_reject`. A 3xx source reply is `Fetched { status, body }`, logged with its status and counted in `errors` | `redirect_auth_headers(SameHost)`; following a redirect to the same host only | `decisions.md` "Revision 4": `ureq-proto` 0.7.1 strips only `authorization`, `cookie` and `content-length` on a redirect, so the two `APCA-API-*` headers and a source key in `auth_header` follow up to 10 hops to any host. Precedent: `alert.rs`, `ModelClient` (R-838, D-189) |
| D-196 | The direct-connection scan lives in `http_timeouts.rs` and asserts the exact sorted list of (file, call) pairs for which an agent builder lacks `.proxy(None)` or `.max_redirects(0)`. Z22 writes the list with the three pairs that hold at `f7f499a`; E44, E45 and Q23 each remove the pair they fix in the commit that fixes it; S03 adds a compliant builder and no pair. The chains that edit the file are ordered: `guardrails`, `alpaca-direct`, `ops-direct`, `skeleton-sources` | Fixing the two source files inside the guardrails step; a scan step outside chain `guardrails` after the fixes (as GR-52) | `decisions.md` "Revision 4" names one guardrails step, and `chains.sh` orders `guardrails` before every chain, so the scan must pass on the tree before the fixes; an exact list cannot go stale, as the holder list of D-176 |
| D-197 | The secrets file is strict for both loaders: top-level keys `key_id`, `secret_key`, `sources` only; every parse failure is `ConfigError::Parse("secrets file is not valid")`; the results for no variable, a missing file, an open mode and a missing or empty key are the table of 6.2, as built by C29 | Ignoring unknown keys in `load_api_keys` as at `bb699fa` (two structs for one file) | `decisions.md` Q-R9 (owner): a misspelt key is reported instead of ignored; the owner confirms the real file holds only those keys (section 9) |
| D-198 | `records.backfilled` compares `published_at` with the smallest `started_at` of the source's status-200 rows of `fetches`, strictly; no such row gives 0 | The first row of any status (as built by D66); the lowest `id` | `decisions.md` Q-R10 (owner): a failed first request received nothing, so it starts no clock; `last_fetch_ok` (R-714) already reads status 200 only |
| D-199 | The record repository is ratified as built by D51 and D65 to D68: the derives, the fields of `RecordRow`, the canonical JSON of `fields`, `StoreError::Invalid` for an empty `external_id` with no trim, an accepted empty `source` or `entity`, a repeat inside one batch counted as a duplicate, ties of `records_before` in `id` order; `last_fetch_ok` and `features_known` keep two adjacent `&str` parameters under an ST-13 exception | Trimming `external_id`; refusing an empty `source` or `entity`; an error for a repeat inside a batch; a key newtype pair for the two texts | `decisions.md` "Revision 4"; two extracted rows with one ID and equal fields collapse in the store (edge-case row of R-772 to R-775) |
| D-200 | The proposal repository is ratified as built by D54: the two signatures and field types of 6.3; a `status` outside `valid`, `invalid`, `error` returns `StoreError::Sql` from the `CHECK` and stores no row | A `StoreError::Invalid` check in Rust before the insert | `decisions.md` "Revision 4"; one definition of the list, in the migration (D-171); the caller writes one of three literals |
| D-201 | `parse_reply` returns `Malformed` for a token count written as a float with an integral value (`2.0`) | Accepting an integral float | `decisions.md` "Revision 4", as built by X04; fail closed (D-168) |
| D-202 | Ratified as built: the `[tools]` ranges are checked in every config (C27); the order tests of R-890 have no red phase (C31), because C25 to C27 and C33 already run the validators in that order; the example config is compared with the constant `EXAMPLE_AT_BB699FA` of `crates/config/tests/example_sections.rs`, and a later intended change of an example value edits that constant in the same step (C30) | Checking `[tools]` only when the agent is enabled; reading git history from a test | `decisions.md` "Revision 4"; D-192 for `[model]` and `[agent]`; a test cannot read a commit |
| D-203 | Each agent builder of `crates/mock-alpaca/tests/*.rs` gains `.proxy(None)` in its own file; `crates/mock-alpaca/tests/direct_agents.rs` scans the directory | A shared builder under `crates/mock-alpaca/src`; a scan of every `tests` directory in `pt-archtest` | `decisions.md` "Revision 4": no shared helper in `src`; the other crates' tests build no agent of their own |
| D-204 | `sestm_fit` ranks the labels with a private copy of `average_ranks` in `crates/text/src/sestm.rs`, under the rule of 6.5 | A dependency of `pt-text` on `pt-strategy`; moving the helper to a crate both can reach | `decisions.md` "Revision 5" (the owner may overturn): section 5 and `boundaries.rs` (R-681) forbid a workspace dependency of `pt-text`; `standards.md` section 4 row 24 |
| D-205 | `sestm_fit` is ratified as built by T08 and T10: `kappa` by linear interpolation at `kappa_quantile * (m - 1)` over the words that occur; a word is included at a count above 0; `y > 0` is positive; `model.words` in ascending byte order; a short side takes all its candidates; `s_i` is the summed count; singular when `abs(det) <= 1e-12 * a * c`; the five refusals in the order of 6.8 | A nearest-rank quantile; words ordered by side; `s_i` as the number of distinct words; an exact zero determinant; `Singular` only after ten kept articles | `decisions.md` "Revision 5"; S167-F24 ("total counts"); S167-C012 leaves the count distribution undefined (K1749); the locked test of equal labels, with five kept articles, returns `Singular` |
| D-206 | `sestm_score` is ratified as built by T09: results compare within `1e-5`; `1e-6` is the bracket width and the score is the bracket midpoint; `s` counts every model word of the document; `None` only when no model word occurs; a document of zero-column words scores 0.5 within `5e-7` | `1e-6` as the test tolerance; leaving zero-column words out of `s`; `None` for a document of zero-column words | `decisions.md` "Revision 5"; S167-F25 ("total count of words from S") |
| D-207 | The matrix `O` before clipping is not a public interface; its R-797 values are asserted by the unit test inside `crates/text/src/sestm.rs`, run by `cargo test -p pt-text --lib` | A public function that returns the unclipped matrix | `decisions.md` "Revision 5"; ST-15: it would have no caller outside the test |
| D-208 | D-142 amended: `tsmom-combo-v1` marks a symbol `non_finite` when a close of the symbol or of the risk-free symbol on `a`, `e_1`, `e_3` or `e_12` is not finite or is `<= 0`, before `Tsmom` runs; a missing close is left to `Tsmom`; a bad risk-free close makes every symbol `non_finite` with no error | The landed `Tsmom` alone, which scores a NaN close as sign 0 (the earlier row of 6.8) | `decisions.md` "Revision 5": the edge-case row of R-806 to R-809 wins; as built by H22 |
| D-209 | `non_finite` per tool: `sma10-v1` when one of the ten closes is not finite, after `insufficient_history`, a zero or negative close used as a number (as built by H23); `trend-ema-v1` `insufficient_history`, then one of the K + 1 closes not finite, then `zero_vol`; `xsmom-v1` `insufficient_history`, then `c(e_1)` or `c(e_12)` not finite or `<= 0` | One rule for the four tools | `decisions.md` "Revision 5": `tsmom-combo-v1` and `xsmom-v1` divide by a close, `sma10-v1` and `trend-ema-v1` do not |
| D-210 | Ratified as built by H22 and H23: `combo.rs` has `ID`, `LOOKBACK_MONTHS` and `TsmomCombo::new(ctx: &ToolContext)`, which does not read `ctx.tsmom_lookbacks`; `sma.rs` has `ID`, `MONTHS` and `Sma10::new`. Each new strategy module that serves one ID has `pub const ID: &str`; `alphas.rs`, which serves five, has none | A combo that reads `ctx.tsmom_lookbacks`; IDs written only in `registry.rs` | `decisions.md` "Revision 5"; D-142 fixes 1, 3, 12; the landed `tsmom.rs` and `benchmark.rs` each have `ID` (R-825). The `alphas.rs` clause is the architect's reading: `Alpha::new` takes the ID |
| D-211 | The landed `tsmom-v1` is not changed and reports no `non_finite`; 6.8 records "closes finite and positive" as its precondition | A guard inside `Tsmom`; building `tsmom-v1` through the guard of `combo.rs` | `decisions.md` Q8 rule 2 and "Revision 5" (the owner may overturn): `StoreView` reads each close from a `Price`, so the input cannot occur outside a test; `standards.md` section 4 row 25 |
| D-212 | The `sma10-v1` mutant that leaves `P_0` out of the sum and divides the nine prior closes by 9 is equivalent and needs no test | A test of the mean itself, which is private | `decisions.md` "Revision 5": `P_0 > (P_0 + S) / 10` exactly when `P_0 > S / 9`; `sma.rs` is outside `examine_globs`, so the mutant is reported and gates nothing |
| D-213 | T10 is ratified as a test-only step with no red phase: T08 already returns the refusals. The choices no built test asserts are pinned by the test-only steps T17 (chain `text-sestm-pins`) and H41 (chain `strategy-trend-a-pins`), each After the built chain | Adding a step to `text-sestm` (reviewed) or `strategy-trend-a` (in review); moving the refusals out of T08 | `decisions.md` "Revision 5"; precedent W15, C31 |
| D-214 | `erc_weights` is ratified as built by H26 for the inputs S147 does not cover: the empty matrix gives no weights with `converged == true`; a matrix that is not square or holds an entry that is not finite gives the fallback from its diagonal with `converged == false` and one weight per row; the fallback is computed as written, and its result for a diagonal entry that is not a finite number above 0 is not an interface | `converged == false` for the empty matrix; an error value or a panic for a matrix that is not square; a guard on the diagonal | `decisions.md` "Revision 6"; ST-10 (no panicking call); `erc-v1` builds the matrix from `estimate_risk`, which holds only symbols with a finite volatility above 0 |
| D-215 | `erc-v1` is ratified as built by H27: `Erc` reads `ctx.vol` only, holds no calendar and makes no session check; a covariance pair that `estimate_risk` lacks is read as NaN, so `erc_weights` falls back to inverse volatility; the two-ETF case of R-811 names `VolParams { com_days: 1e12, annualization: 261, min_obs: 20, max_obs: 300 }` | A session check in `Erc`; the reason `gap` for a missing pair; R-811 with the default centre of mass | `decisions.md` "Revision 6"; the session check is the wrapper's (D-222); the parameters are those of the committed test of H27, and equal EWMA weights make the three-ETF covariance of R-811 the stated matrix |
| D-216 | `trend-ema-v1` is ratified as built by H24: `TrendEma::new(ctx: &ToolContext)`; raw weights `r_1 = alpha`, `r_k = r_(k-1) (1 - alpha)`; the three sums added left to right from k = 1 and divided once by `sum r_k`; `trend_ema_months = 0` returns `StrategyError::Invalid` before the session check; `trend_ema_alpha` has no guard; the `p_0 = ref` case of R-808 keeps its literal | Weights normalised one by one (`ref` one unit in the last place lower); a tolerance band around `ref` for signal 0; a guard on `alpha` in the strategy | `decisions.md` "Revision 6"; D-144 (`sign(0) = 0`); config enforces both ranges (R-706); R-926 adds a `p_0 = ref` case that is free of rounding |
| D-217 | `xsmom-v1` is ratified as built by H25: a zero denominator (every rank equal) gives signal 0 for every eligible ETF; `params_canonical` stays `from_month=12;to_month=2`, the month numbers of S134-D009 "MOM2-12", while the return runs from `e_12` to `e_1` | `to_month=1`, naming the anchor `e_1`; NaN signals for equal ranks | `decisions.md` "Revision 6"; D-145; R-809 and R-824 already assert the text |
| D-218 | `select_pairs` and `pair_position` are ratified as built by H28 and H29: the precondition of `select_pairs` is index vectors of one length with finite values, unequal lengths give the SSD over the shorter length, and the place of a non-finite SSD is not an interface; in `pair_position` the element that closes a position may open the opposite one, a NaN spread keeps the position, a NaN `mu` never opens, and `sd` that is not finite or is `<= 0` gives 0; the signature of `pair_position` keeps three adjacent `f64` parameters | Refusing unequal lengths; one session between a close and the next open; NaN treated as a close; a parameter struct for `mu`, `sd`, `entry` | `decisions.md` "Revision 6" (the owner may overturn the ST-13 exception); S169-R084 states the close and no waiting session; `standards.md` section 4 row 28 and section 5.2 |
| D-219 | `pairs-ggr-v1`: the formation window is covered when the first session of `F` lies in the first calendar month of the window; otherwise, or when `F` is empty, or when the half-year holds no session through `asof`, every universe ETF is `insufficient_history` and there is no signal | A partial window used as it is (as committed at `79ae9aa`); "the first session within 7 calendar days of the window start" | `decisions.md` "Revision 6" (the owner may overturn): S169-C066 states a 12-month formation period; the review of H30 found that six months of history formed pairs; a month test needs no holiday rule |
| D-220 | `pairs-ggr-v1` is otherwise ratified as built by H30: a symbol without a close on a session of `F` or on `d0` is `insufficient_history`; a trading-period session on which a leg has no close is left out for that pair; the only reason is `insufficient_history`, with closes finite and above 0 as the precondition; `signal = sum / max(pairs_count, 1)`; `PairsGgr` makes no session check; a position closes at the formation mean, so the R-814 fixture starts B at +0.1% | A reason `non_finite`; closing the pair on a missing close; an error for `pairs_count = 0`; a session check in `PairsGgr` | `decisions.md` "Revision 6"; `StoreView` reads each close from a `Price` (precedent D-211); 6.2 gives `pairs_count` 1 to 100; the session check is the wrapper's (D-222) |
| D-221 | The private `close_on` copies of `tsmom.rs`, `combo.rs`, `trend_ema.rs`, `xsmom.rs` and `pairs.rs` stay | One `pub(crate)` helper in a shared module, which edits the landed `tsmom.rs` and four committed steps | `decisions.md` "Revision 6" (the owner may overturn): ST-15 permits a helper and does not require one; no committed step is edited; `standards.md` section 4 row 27 |
| D-222 | The wrapper of `registry::build` (step H38) returns `StrategyError::NotASession(asof)` for an `asof` that is not a session of `ctx.calendar`, for each of the sixteen IDs, before it calls the wrapped strategy; `Erc` and `PairsGgr` keep no session check | A session check added to `erc.rs` and `pairs.rs` (both in review); no check for the two IDs | `decisions.md` "Revision 6" (the owner may overturn): one rule for every caller of the registry; the landed `Tsmom` and `LongOnly` and the four new trend tools already return the same value, so their results through the registry do not change for a context that config accepts. For a context outside config (`tsmom_lookbacks` empty, `trend_ema_months = 0`) the wrapper's `NotASession` comes before the wrapped type's `Invalid` |
| D-223 | Replan of chain `strategy-pairs`: the test-only step H42 follows H30 and pins the bars-after-`asof` result with the July half-year boundary. The choices no committed test asserts are pinned by the test-only steps H43 (chain `strategy-trend-b-pins`), H44 (`strategy-erc-pins`), H45 and H46 (`strategy-pairs-pins`), each chain After the built one | The review fixes inside H30 (440 changed lines against `STEP_MAX` 400); a pin step added to a chain in review | `decisions.md` "Revision 6"; precedent D-213 |
| D-224 | `lazy-prices-v1` reads, per stock, the newest `sim_cosine` point before `cut(asof)` that was released before the trade month `T`: the lookup of `HistoryView::feature` is repeated with `before = available_at` while it returns a point of month `T`; such a point is skipped whatever its value, and the reasons are judged on the point read | The newest point before the cut only (as built by H35); a new `HistoryView` method that returns every point; `no_feature` for a point of month `T` whose value is not finite (as built) | `decisions.md` Q-R12 (owner, option A): S165-X04 (entry in the month after the release) and S165-X05 (held 3 months, rebalanced monthly) make the signal constant within a trade month; the existing lookup is enough, and every committed test of `lazy_prices.rs` stays green. The rule for a value that is not finite is the architect's reading (the owner may overturn): one rule for every point of month `T` keeps the signal constant, and `put_features` stores no such value (R-718). `standards.md` section 4 row 29 |
| D-225 | The alpha operators are ratified as built by H31: `delay(x, d)` and `delta(x, d)` are `None` for `d >= len`, `delay(x, 0)` is the last value and `delta(x, 0) = 0`; `sum`, `ts_min`, `ts_max` and `correlation` are `None` for `d = 0` and for `d` above the length; `correlation` is `None` for a window of one repeated value, so for `d = 1`; a constant window gives a value in `sum`, `ts_min` and `ts_max`; `returns` is `None` for fewer than two closes. Precondition: finite values and a previous close above 0; outside it the results are pinned as built and are not a guarantee | An error value for `d = 0`; `None` from every operator for a value that is not finite; 0 for the correlation of a constant window | `decisions.md` "Revision 7" (the owner may overturn the missing guard): S149 defines each operator in one line and no edge; `StoreView` meets the precondition (precedent D-211); `standards.md` section 4 row 30 |
| D-226 | `alpha_value` is ratified as built by H32: `id` is the bare formula number (`006`, `009`, `012`, `023`, `101`) and any other text gives `None`; the bars needed are 10, 6, 2, 20 and 1; `006` with enough bars and an undefined correlation is `Some(NaN)` | The tool ID as `id`; `None` for the undefined correlation, which `Alpha` would report as `insufficient_history` | `decisions.md` "Revision 7"; the committed tests of H32 pass the bare number; `009` reads five changes of the close, so six closes; a stock with ten bars has enough history, and its reason is `non_finite` |
| D-227 | `Alpha` is ratified as built by H33: `insufficient_history` when the bars of `adj_bars(symbol, asof, needed)` are fewer than needed or their dates are not the calendar sessions ending at `asof`; `non_finite` on the value only, tested after `insufficient_history`, with no guard on the fields read; `Alpha::new` returns `StrategyError::Invalid` for any text other than the five tool IDs, the variant pinned and the text not an interface; `Alpha::signals` holds its own `NotASession` check and no check of the kind | A guard on every field read; the last `needed` bars whatever their dates; a kind check in `Alpha` | `decisions.md` "Revision 7" (the owner may overturn the missing guard): the precondition is bar fields that are finite (D-211); "the past d days" are sessions (D-148), so a session without a bar is missing history; the wrapper of `registry::build` filters the kind (R-822) and repeats the session check (D-222); `standards.md` section 4 row 30 |
| D-228 | `gpa-v1` is ratified as built by H34: a value that is not finite is `no_feature`; `Gpa` holds its own `NotASession` check; `session_cut(asof)` of `None` returns `StrategyError::Invalid`; a stock in `financial` gets no entry and does not count toward the 5 | The reason `non_finite` for a feature value; a reason `financial` | `decisions.md` "Revision 7"; the edge-case row of R-818 to R-820 ("NaN feature treated as missing"); `put_features` stores finite values only (R-718); D-149 |
| D-229 | `lazy-prices-v1` is, apart from D-224, ratified as built by H35 and H47: no session after `asof` returns `StrategyError::Invalid`, the variant pinned; an `asof` that is not a session returns `NotASession` before the next session is looked up; `ctx.financial` is not read; a value that is not finite is `no_feature`, tested before the window; "fewer than 5" counts eligible stocks | `NotASession`, or a trade month guessed from `asof`, for the last session of the calendar; the financial skip of `gpa-v1` | `decisions.md` "Revision 7"; the trade month is not known without a next session, and the refusal is an error value (ST-10); S165 and D-150 name no exclusion |
| D-230 | `sestm-v1` is ratified as built by H36: `FeaturePoint.period` is the ISO date `YYYY-MM-DD`, compared as text with `asof`; only the newest point before the cut is read, so a newer point of another period hides an older point of period `asof`; a value that is not finite is `no_feature` and is not scored; a value of exactly 0.5 gets signal 0 and no reason and is not scored; the scored stocks have one order, value descending then symbol ascending, with the first N long and the last N short | A tolerance band around 0.5; a search for the newest point of period `asof`; "ties by symbol order" on each side (the earlier text, which does not say which of the equal stocks are short) | `decisions.md` "Revision 7"; R-730 (`derive` writes the period as the date of the counting session); D-216 (no tolerance band); `N <= scored / 2`, so the two sides never overlap |
| D-231 | Revision 7 adds three chains and edits no row of a committed step. H48 (chain `strategy-lazy-month`, After `strategy-features`) builds D-224 with a red phase and a new test file. The test-only steps H49 to H51 (`strategy-alphas-pins`, After `strategy-alphas`) and H52, H53 and H55 (`strategy-features-pins`, After `strategy-features`) pin the choices no committed test asserts; H54, of the same chain, corrects one comment of `crates/strategy/tests/lazy_prices.rs`. `cards/research-alpha-mining.md` is not edited: R-815 quotes the operator definitions from `docs/reference/digest/sources/S149.md` | A step added to `strategy-features` (integrated) or to `strategy-alphas` (in review); an edit of the digest card | `decisions.md` "Revision 7"; precedent D-213 and D-223; agents never edit `docs/reference/` |
| D-232 | `Store::documents_of(&self, q: &DocumentScope) -> Result<Vec<ScopedDocument>, StoreError>` is added beside `documents_before`: one statement joins `documents` to `records` and filters by the record kind, an optional entity, the half-open window `[available_from, cut)` on the document's `available_at`, and `known_by` on `computed_at`; a row carries the `DocumentRow` with the `entity`, `external_id` and `fields_json` of its record; the order is `available_at`, then `id`; there is no limit. Step D72 in the new chain `store-document-scope`, with a red phase | A change of `DocumentQuery` and `DocumentRow` (it edits a step in review and its committed tests); each reader joining `documents_before` to `records_before` in Rust (the cut and the join written five times, and every document of every kind read on each call); a filter on a record field in SQL | `decisions.md` Q-R13 (owner, option A): the readers G46, G48, G51, G52 and U13 need the entity or a record field and a bounded window; the join and the cut in one statement follow `records_before` (R-716); the cut is strict (ST-36) and the lower bound inclusive, as `RecordQuery.available_from` |
| D-233 | The document repository is ratified as built by D56: the fields and derives of `NewDocument`, `DocumentRow` and `DocumentQuery` (6.3), by which D-191 (one field per column) extends to the types of `pit.rs`; the store computes and checks neither `text_sha256` nor `available_at`; `records_without_document` returns records of every kind in `id` order; `documents_before` returns every sanitiser version and every duplicate in the order `available_at`, `id`; an unknown `record_id` or `duplicate_of` is `StoreError::Sql` | A hash computed or checked in the store; `available_at` copied from the record by the store; a kind or entity filter added to `DocumentQuery` | `decisions.md` "Revision 8"; the caller holds the text and the record (R-726, R-727); the order is that of `records_before` (D-199); the scoped read is D-232 |
| D-234 | The feature repository is ratified as built by D57: the fields and derives of `NewFeature` and `FeatureRow` (6.3); a value that is not finite refuses the whole batch with `StoreError::Invalid`; an exact duplicate is a row equal to a stored row, or to an earlier row of its batch, in the UNIQUE key of migration 0007 (`entity`, `name`, `version`, `period`, `inputs_sha256`), and it is counted and not stored also when its `value` or `available_at` differs. Caller rule: a corrected value takes another `inputs_sha256` or another `version` | `StoreError::Invalid` for a same-key row with another value; a value comparison that makes such a row a new row (the key forbids it); `StoreError::Sql` for a value that is not finite | `decisions.md` "Revision 8" (the owner may overturn the same-key rule): precedent `put_records` (D-199: `Invalid`, the whole batch, a repeat inside a batch counted); S1-R65 holds through the caller rule (`standards.md` section 4 row 33); migration 0007 is built (ST-07) |
| D-235 | The universe snapshot repository is ratified as built by D58: `UniverseMember { symbol: String, kind: String, tradable: bool }` with `kind` the text `etf` or `stock`; a date that holds rows is not written again; empty `rows` return 0 and leave the date unstored; a repeated symbol or another `kind` in one batch is `StoreError::Sql` with the whole batch rolled back | An enum for `kind` (it changes a built type and a committed test); a marker row for an empty snapshot; a Rust check that returns `StoreError::Invalid` | `decisions.md` "Revision 8" (the owner may overturn the text field); precedent `NewProposal.status` and `put_proposal` (D-200); one definition of the two kinds, in the migration (D-171); `standards.md` section 4 row 31 |
| D-236 | The text model repository is ratified as built by D59: the fields and derives of `NewTextModel` and `TextModelRow` (6.3); `text_model_before` returns, among the rows of the name that pass `fitted_through < session` and `known_by`, the greatest `fitted_through` and then the highest `version` | The lowest version, or the latest `created_at`, among the rows of one date; a higher `version` winning over a later `fitted_through` | `decisions.md` "Revision 8"; S167-X06 (the model fitted on the latest closed window); a higher version of one date is the newer rule (as `features.version`) |
| D-237 | The document readers of `derive` (G46, G48, G51), `fit_sestm_if_due` (G52) and `load_inputs` (U13) call `documents_of` with the scopes of 6.8 "Document readers, exact". Per record the row of the greatest `sanitizer_version` among those returned is used. A counting session `t` is the window `[cut(t'), cut(t))`. "An earlier document" of the headline duplicate rule is a headline document of the same entity available strictly before the headline. `form` and `period_end` of a filing document are read from the filing record of the same `external_id` and entity | The lowest version, or every version, of one record; a duplicate search among the documents of the same instant, or among all stored rows whatever their `available_at`; the filing fields copied into the `document` record | `decisions.md` "Revision 8" (the reader rule; the owner may overturn it): the latest sanitiser is the corrected one, and `known_by` keeps a replay on the version it saw; ST-36 gives one strict rule for every point-in-time read; `counting_session` (6.1) defines the window; R-786 states what a `document` record takes from its filing record |
| D-238 | Four gap lines are closed by text, with no step for three of them. `clean` drops every code point of each range of 6.8, as built by T12: R-945 and the test-only step T18 pin all 160. `clean(b"abc def", 6)` gives `abc de`, `truncated == true`, as the committed `clean_cap.rs` of T13 asserts: R-880 gains the case. A reply role that is known and not `assistant` returns `ModelError::Malformed`, as built by X05: the variant is pinned and the inner text is not an interface. A refused insert of R-886 leaves the row count unchanged, counted through `execute_raw` and a temporary table, as built by D63 at `52c36f4`: no row-count function is added to `Store` | The role text `reply role "<role>" is not "assistant"` as an interface; a row-count function on `Store`; a step added to `text-clean-format` (landed), `model-reply-strict` or `store-schema-constraints` (integrated) | `decisions.md` "Revision 8"; precedent D-227 and 6.13 (a variant is pinned, a message text is not); the committed tests already assert the three results that need no step |
| D-239 | Revision 8 adds three chains and edits no row of a committed step. D72 (chain `store-document-scope`, After `store-features`) builds D-232 with a red phase in `crates/store/src/pit.rs` and one new test file. The test-only steps D73 to D76 (`store-features-pins`, After `store-features`) pin the choices of D-233 to D-236 that no committed test asserts, each in a new test file. The test-only step T18 (`text-clean-format-pins`, After `text-clean-format`) pins the ranges of D-238. `data-derive`, `data-sestm` and `agent-bundle` become After `store-document-scope`; the Uses of the uncommitted steps G46, G48, G51, G52 and U13 name `documents_of` (a plan defect: no document read, or `documents_before`, was named) | A step added to `store-features` (in review) or to `text-clean-format` (landed); a chain for `model-reply-strict` or `store-schema-constraints` | `decisions.md` "Revision 8"; precedent D-213, D-223, D-231 |
| D-240 | A mapped field, other than `external_id` and `published_at`, whose JSON value is an array of strings, numbers and booleans is stored as their texts joined with `,`, the empty array as the empty text; an object, or an array that holds an object, an array or a `null`, rejects the row with the field name as the reason | Every array and object rejected (R-730 could read no list tag); the JSON text of the value stored (G51 would parse JSON); another separator | `decisions.md` Q-R14 (owner, option A): R-730 reads the headline field `symbols` as comma text (`AAPL,MSFT`) with no change to G51; an element that itself holds `,` cannot be told from two elements (`standards.md` section 4 row 36); a mapping that points at an object shows in `rejected=<n>` of `trader ingest tick` |
| D-241 | The rules of `extract` for `json_rows` are those of 6.4 "`extract`, exact": the three `Shape` cases; a string verbatim; a number as the `to_string` of the parsed `serde_json::Number`; `true` and `false` as texts; a missing or `null` field omitted and its row kept; `external_id` rejected when missing, `null`, an array, an object or the empty text; `published_at` through `parse_instant`, rejected otherwise; one reject per row in the order not an object, `external_id`, `published_at`, the other fields by name; the two reserved names not copied into `fields`, `entity` not reserved; no duplicate removed; `Extracted` and `Rejected` derive `Debug, Clone, PartialEq, Eq`. R-772 states exactly what the locked test of S02 asserts; R-946 (step S22) proves the value rule; R-775 (S05) keeps the reject cases neither reaches | A row that lacks a mapped field rejected; the feature `arbitrary_precision` for the number text; every failing field of a row listed; string values trimmed | `decisions.md` "Revision 9" (the owner may overturn the omitted field and the number text): R-727, R-728 and R-786 presuppose stored records that lack a mapped field; the payload is stored whole (S1-X13); no record field reaches a money path; `put_records` refuses a whole batch for an empty ID (D-199); `standards.md` section 4 rows 34 and 35 |
| D-242 | `json_columns` (S06) and `csv` (S07) follow the value and reject rules of D-241, with the shape rules of 6.4 "`extract`, exact": a `rows` value that is no object, a mapped pointer that finds no array, mapped arrays of unequal length, a body that is not UTF-8, a missing header and a mapped column that the header lacks are each `Shape`; a `csv` record of another cell count is rejected with the reason `columns`; an empty `csv` cell is the empty text, and rejects the record when the field is `external_id` or `published_at` | A short array padded with missing values; a `csv` record of another cell count read by position; `#` lines skipped after the header (the `comment` setting of the `csv` reader) | `decisions.md` "Revision 9": arrays of unequal length and a missing column are faults of the mapping, not of one row; ST-42: a record that is not used is counted, so a data line that starts with `#` is not skipped. The readings of the architect are in section 11 |
| D-243 | `parse_instant` is ratified as built by S01 at `a8eb0f8`: it returns `Option<DateTime<Utc>>`; a local time repeated by the autumn change reads as the later instant; a local time skipped by the spring change reads one hour later; a fraction of a second is optional in both zone-less forms and is kept; a zone-less value without seconds is `None`. D-132 stays | The earlier instant of a repeated time; `None` for a skipped time, which would reject the row; a fraction refused or dropped | `decisions.md` "Revision 9"; S65-X03: a doubtful timestamp errs late, never early |
| D-244 | The landed proxy test of E45 is aligned with section 10 by step E46 (chain `alpaca-direct-test`, After `alpaca-direct`): it saves and restores the eight variables and passes only on `ErrorKind::WouldBlock`. Only `crates/alpaca/tests/http_direct.rs` changes | E45 recorded as an exception in section 10; a change of `crates/alpaca/src/http.rs` | `decisions.md` "Revision 9" (the owner may overturn): one rule for the three proxy tests (R-906, R-907, R-910); `is_err()` passes on every error of `accept`, also one that is not "no connection" |
| D-245 | The registry is ratified as built by H37 to H39 at `606ce3b`: R-821 names the fixture of the committed `registry.rs`; `params_canonical` of `tsmom-combo-v1` is `lookback_months=1,3,12;risk_free=<ctx.risk_free>` whatever `ctx.tsmom_lookbacks` holds, and equals that of `tsmom-v1` when `ctx.tsmom_lookbacks = [1, 3, 12]`; the `NotASession` of the wrapper belongs to R-822 only, and the shared edge-case row is split | A key of its own for the combination, which changes the landed `combo.rs` of H22; a session case in the tests of R-821 and R-824 | `decisions.md` "Revision 9": the equal texts are recorded and nothing changes, because the IDs differ; D-142 (the combination is the landed estimator with three lookbacks); D-222 |
| D-246 | `StoreView` is ratified as built by G54 at `5b715d1`: `load` reads, per symbol, the rows of the three feature names of 6.4 (`gpa`, `sim_cosine`, `sestm_score`) of every version through `features_known`; any other name gives `None`; among rows of one `available_at` before the cut, `feature` returns the row of the greatest store `id` | A store read that lists the feature names of an entity (a new function of `pit.rs`); the greatest `computed_at`, or the highest `version`, among rows of one instant | `decisions.md` "Revision 9" (the owner may overturn both): the three names are the features that `derive` stores, and a step that adds a name lists `view.rs` (revision 13, D-274: and `crates/agent/src/toolspec.rs`, which holds a second private copy for the `features` tool); the greatest `id` is the later push of `MemoryView` (R-673), so a strategy meets one rule in a test and in a run |
| D-247 | R-939 case (1) is written with full instants: the second point of S9 is of period `2024-03-27` at 2024-03-28T13:00:00Z; the first point of S8 is of period `2024-03-27` at 2024-03-28T11:00:00Z. Text only | An edit of the committed test of H55 | `decisions.md` "Revision 9": the committed test holds these instants; read as 2024-03-27T13:00:00Z the point of S9 is the older one and the case fails |
| D-248 | Revision 9 edits no row of a committed step and adds no step to an in-flight chain (`data-view`, `skeleton-sources`, `strategy-registry`, `strategy-features-pins`). Four new chains of one step each, without a red phase: `alpaca-direct-test` (E46, After `alpaca-direct`), `sources-instant-pins` (S21, After `skeleton-sources`), `strategy-registry-pins` (H57, After `strategy-registry`), `data-view-pins` (G55, After `data-view`). One new step, S22, at the head of the unbuilt chain `sources-io` builds the value rule of D-240 and D-241. No existing chain gains an After | A step added to `skeleton-sources` after S02; an edit of the locked `extract_rows.rs`; R-775 added to the Reqs of S02 | `decisions.md` "Revision 9"; precedent D-213, D-223, D-231, D-239 |
| D-249 | The request key, written to `fetches.request_key` and `payloads.request_key` and read by the due check through `last_fetch_ok`, is the `sources[].request` template with `{symbol}`, `{cik}`, `{series}` filled as in the request sent and `{from}`, `{to}` left as written. For a request without a placeholder it is the request text, as built by S04; for a `for_each = "record"` request it is the `document_url` text; a stored payload keeps the key of its first fetch. A private function of `crates/sources/src/tick.rs` builds it (step S16); `expand` keeps its signature | The request as sent, whose key changes at each New York date change, so a request is due again after midnight whatever its interval; the template as written, which gives the fan-out values of one source one key; a column for the dates sent, which needs a migration | `decisions.md` Q-R15 (owner): one key per fan-out value, stable across days; `min_interval_minutes` holds for every source at every interval (R-781); the dates sent follow from `started_at` and `lookback_days`. `standards.md` section 4 row 38 |
| D-250 | The body of a reply whose status is not 200 is not stored: `tick` writes the `fetches` row with that status, `sha256` NULL and `error` `unexpected HTTP status <n>`, and no `payloads` row. As built by S04; pinned by S25 | Storing every body, whatever the status | `decisions.md` Q-R16 (owner): S1-X13 is read as covering a body that can yield records; the fetch row is the record of the reply; the append-only `payloads` table cannot grow from a failing source. `standards.md` section 4 row 37 |
| D-251 | A failure of `log_fetch`, `put_payload` or `put_records` ends the tick: `tick` returns `SourcesError::Store` with the text of the `StoreError`, the rows already written stay, and no later source is fetched. R-784 covers reply, transport and shape failures only. As built by S04; pinned by S25 through a raising `BEFORE INSERT ON records` trigger that the test adds with `Store::execute_raw` | Counting the failure in `errors` and going on, as the edge-case row of R-782 to R-784 stated; a seam in `Store` for a failing write | `decisions.md` Q-R17 (owner): the `put_records` failures a tick can reach are store-wide, so the next source would fail too; `execute_raw` is public and documented for tests and trigger setup (`crates/store/src/db.rs`). `standards.md` section 4 row 39 |
| D-252 | `HttpTransport` is ratified as built by S03 at `0213297`: `get` refuses a request that does not start with `/` with `SourcesError::Path(<request>)` before the secret lookup and before any request; a missing secret is `SourcesError::Secret(<sources[].secret>)`, the key name of the secrets file, looked up at `get` and not at `new`; the URL sent is the base URL text followed by the request text, unchanged; `Host` holds the refused base URL as given; a timeout is `Transport(<text of the ureq error>)`; `new` and `with_base_urls` accept `sleeper` and drop it until S09; `Fetched` derives `Debug, Clone, PartialEq, Eq` and `HttpTransport` derives `Debug` | A secret check in `new`, by which one source without a key stops the others; `Secret` holding the source name; `Host` holding the source name, by the precedent of D-187; a URL type that joins base and request | `decisions.md` "Revision 10" (the owner may overturn the field of `Host`): `https://host` followed by `@other.example/x` addresses another host, and the reachable case is a `document_url` (R-786); the key name is the text the owner adds to `[sources]` of the secrets file (D-164); a base URL is a test-hook value and holds no secret. `standards.md` section 4 row 40 |
| D-253 | `tick` is ratified as built by S04 at `26e0c6a`: `fetched` counts every call of `Transport::get`, whatever its result; a source whose transport is `None` gives `fetched 0, errors 1`, a `get` that returns `Err` gives `fetched 1, errors 1`, and each writes a `fetches` row of status 0 with `sha256` NULL; `fetches.error` is the Display text of the `SourcesError`, or `unexpected HTTP status <n>`, or a text that names the missing transport kind, and NULL for status 200, also when `extract` fails; the order per request is clock reading, `get`, `log_fetch`, `put_payload`, `extract`, `put_records`; `entity` is the source name until S16; `SourceReport` derives `Debug, Clone, PartialEq, Eq`, and `Transports` derives `Clone, Copy` with a `Debug` that prints presence only | `fetched` as the count of replies only; the error of `extract` written to `fetches.error`, whose row is stored before the body is parsed and is append-only | `decisions.md` "Revision 10" (the owner may overturn the `fetched` rule): a refused or failed call is an attempt, and `trader ingest tick` prints it as `fetched=<n>` beside `errors=<n>` (6.10) |
| D-254 | R-823 is ratified as built by V30 at `9258a12` (`crates/validate/tests/strategy_no_lookahead.rs`): the fourteen IDs are `registry::IDS` without `tsmom-v1` and `bh-volscaled-v1`, six of kind `Etf` and eight of kind `Stock`; the fixture is 300 weekday sessions from 2023-01-02 with `RFR`, 4 ETFs and 12 stocks, `tsmom_lookbacks = [1, 3]`, `trend_ema_months = 6`, and `asof` at index 270 to 298, never the last session. The two landed IDs stay outside R-823 | A test-only step V38 in a new chain `validate-leak-pins` for the two landed IDs; a longer fixture with the config minimum `trend_ema_months = 12` | `decisions.md` "Revision 10" (the owner may overturn both): R-617 of `docs/design/codebase-audit/requirements.md` covers `Tsmom::signals` and `estimate_risk`; `ToolParams` holds no range check, and the property does not depend on the window length; `lazy-prices-v1` returns `StrategyError::Invalid` without a next session (D-229). `standards.md` section 4 row 41 |
| D-255 | Revision 10 edits no row of a committed step and adds no step to an in-flight chain (`skeleton-sources`, `validate-leak`, `store-document-scope`). One new test-only chain without a red phase, `skeleton-sources-pins` (After `skeleton-sources`): S24 adds `crates/sources/tests/http_transport_pins.rs` (R-950), S25 adds `crates/sources/tests/tick_pins.rs` (R-951). Every case of S25 uses a `once` source without a placeholder, so it holds before and after S13 to S17. The requirement rows of the unbuilt steps S09, S13, S15, S16, S17 gain text; their plan rows are unchanged. No chain is added for `validate-leak`. No existing chain gains an After | A step added to `skeleton-sources` after S04; an edit of the committed `http_transport.rs` or `tick_basic.rs`; a pin of the key of a fan-out request before S16 builds it | `decisions.md` "Revision 10"; precedent D-213, D-223, D-231, D-239, D-248 |
| D-256 | A weight or `cash` value is accepted when the value read is a multiple of 0.0001. `fraction` of `crates/agent/src/proposal.rs` normalises the decimal it read (`Decimal::normalize`), tests the range, tests the scale of the normalised value against 4 and returns the normalised value, so an `Allocation` holds normalised decimals and `to_json` writes one text per allocation (`0.6`, `1`, `0`). A JSON number is still read through the text `serde_json` prints for it. Step U29 in chain `agent-proposal`, before U10, with a red phase; the committed `proposal_valid.rs` passes unedited | The scale as written, as built by U02: the string `"0.60000"` refused and the number `0.60000` accepted, and equal allocations stored as unequal text; the written digits of a number too, which needs the feature `arbitrary_precision` of `serde_json`; a normalising `to_json` over unnormalised held values | `decisions.md` Q-R18 (owner): the value rule; equal allocations give equal `allocation_json` and equal `previous_allocation` bytes. `standards.md` section 4 row 43 |
| D-257 | `close`, `gpa`, `sim_cosine` and `sestm` of the bundle rows are `f64` (the last two `Option<f64>`), written as `serde_json` prints an `f64`; a value that is not finite and `None` are `null` | `Decimal` for `close`, which holds no NaN | `decisions.md` Q-R19 (owner): R-741 requires a NaN price as `null`; 6.9 states floats; the `bars` tool (R-738) and `HistoryView` give `f64`; `bundle.rs` is no money file. `standards.md` section 4 rows 15 and 42 |
| D-258 | A proposal without an `allocation` key, or whose `allocation` is not an object, is refused as `not_json`, as built by U02. The list of eight reasons is closed | A ninth reason for a missing `allocation` | `decisions.md` Q-R20 (owner): the closed list of 6.9 is kept; `proposals.reason` holds one of eight names |
| D-259 | `crates/agent/src/proposal.rs` is ratified as built by U02 at `45123f7`, except D-256: a refusal is `AgentError::Proposal(<bare reason name>)`; `parse` returns one weight per allocatable ID with an omitted ID at 0; `from_json` returns the IDs written and applies every other rule; `to_json` writes `{"allocation":{...},"cash":"..."}` with keys in byte order, no white space, zeros included and decimals as strings; the tests run in the order of 6.9 "Proposal, exact"; `NaN`, `1e400` and a nested value are `not_json`; exponent forms are read and `"-0"` is 0; white space is that of `str::trim`; `Allocation` derives `Debug, Clone, PartialEq` | An enum of reasons; `out_of_range` for `1e400`; a `to_json` that leaves out a zero weight, by which `from_json` returns fewer IDs than `parse` gave | `decisions.md` "Revision 11"; `standards.md` section 4 row 45. Pinned by R-748 (U10) and R-958 (U35) |
| D-260 | The canonical text of the agent ID is ratified as built by U01 at `ece3880` (6.6 "Agent ID, exact"): one line `<name>=<byte length>:<value>` per component in a fixed order, tools sorted by bytes after a count line, seeds in the given order after a count line, integers in base 10, text values as given, a repeated tool hashed twice. The function that builds it stays private; the format is an interface | A public function for the text; JSON as the canonical text; case folding of the text values | `decisions.md` "Revision 11": stored bundles, model calls, proposals and registry trials are keyed by the ID; the byte length before each value lets no value imitate a separator. Pinned by R-957 (U34) |
| D-261 | The bundle inputs are the nine structs of 6.6, each deriving `Debug, Clone, PartialEq`, with public fields and no constructor; `bundle.rs` depends on no workspace crate. `version` is `BUNDLE_VERSION`. `backfilled` is derived by `build` from the row flags of the rows it writes, and the flag is written inside no row. An instant is written by `instant_text` (RFC 3339, UTC, `Z`, `SecondsFormat::AutoSi`), the one writer of the bundle and of the tool results. Rows equal in the Order column are ordered by their remaining fields. `build` has no failure path and cleans nothing. The shapes and the key order: 6.9 "Bundle, exact" | A constructor or a `Default`, by which a new field would not break a caller; `Symbol` and enum fields, which need `pt-core` in a file that validates nothing; `backfilled` and `version` as input fields, which a caller could set against the rows; the flag inside each row, which changes the row shape of 6.9; reliance on the map type of `serde_json` for the key order | `decisions.md` "Revision 11": every field in the first step, so no later step breaks a struct literal; equal inputs give equal bytes (R-750, R-757). `standards.md` section 4 row 44 |
| D-262 | The `backfilled` flag of a headline row is that of the record of its document: step U13 reads the `headline` records of the same window through `Store::records_before` and matches `RecordRow.id` to `document.record_id`. `ScopedDocument` and the landed chain `store-document-scope` are unchanged | A field `backfilled` on `ScopedDocument`, which edits landed code and its committed tests; a headline row without the flag, by which `backfilled` would not count headlines | `decisions.md` Q-R21 (owner) |
| D-263 | `load_inputs` fills `BundleInputs` as 6.9 "`BundleInputs`, filled" states: prices from `Store::bars_asof` with `Adjustment::All`, `data.feed` and `Some(created_at)`, the close through `to_f64`; `previous_allocation` through `proposal::from_json` of the stored `allocation_json`; the texts of a row from the fields of its record, cleaned. Readings of the architect for code not yet written: the empty text for an absent field; `scheduled_at` read as RFC 3339, the record not listed otherwise; `backfilled` false for a headline whose record is not in the window; `AgentError::Invalid` for a close without an `f64`; the `AgentError::Proposal` of a stored text that `from_json` refuses | `Option<String>` fields, which change the field list of `decisions.md`; a call of `pt_sources::extract::parse_instant`, which gives `pt-agent` an edge that reaches `pt-gate` (R-681); a move of `parse_instant` into `pt-core`, which edits the committed S01 and its tests | `decisions.md` "Revision 11" (U11, U13). The readings keep the field list and the dependency rule; the owner may overturn each (section 11) |
| D-264 | Revision 11 edits no row of a committed step (U01 and U02 stay as committed). U03 keeps its ID, Reqs, Files and Proof and is cut to the types, the two helpers and the identity keys; four new steps write the sections, each in its own new test file: U30 after U03 in `skeleton-agent` (`universe`, `strategies`, `macro`: what R-759 loads and R-864 reads); U31, U32, U33 in the new chain `agent-bundle-sections`, After `skeleton-agent` (`previous_allocation` with `prices`; `events`, `filings`, `fundamentals`; `headlines`). `agent-bundle` gains the After `agent-bundle-sections`: its U15 edits `bundle.rs`. U29 is the first step of `agent-proposal`, before U10. One new test-only chain without a red phase, `agent-format-pins` (After `skeleton-agent`): U34 adds `crates/agent/tests/agent_id_pins.rs` (R-957), U35 adds `crates/agent/tests/proposal_text_pins.rs` (R-958); every value of U35 is written without a trailing zero, so it holds before and after U29. The rows of U05, U08, U11, U12, U13 and U21 gain Uses; the requirement rows of U05, U08, U10, U11, U12, U13, U15 and U21 gain text | One step U03 for the whole builder, about 750 changed lines by the draft of this revision (`bundle.rs` alone 334 lines); two steps, of which the first exceeds `STEP_MAX`; the record sections in `agent-bundle`, by which the bundle of R-864 holds no `macro`; a step added to `agent-proposal` after U10, by which the cases of U10 would be written against the scale rule | `decisions.md` "Revision 11" (U03 is re-cut when its estimate exceeds `STEP_TARGET`; every field in the first step); precedent D-248, D-255 |
| D-265 | Among the `observation` records of one stored entity before the cut, "the latest 3" for `macro` are the last three in the order `available_at`, then `published_at` with `None` before every instant, then store `id`. `load_inputs` orders the rows that `records_before` returned; `records_before` and its order (`available_at`, `id`; D-199) are unchanged. Step U36 in chain `agent-bundle`, before U11, with a red phase | The store `id` alone, as built by U05: the tie falls to the row order of the payload, and every row first stored by one fetch shares one `available_at`; the text of the field `date`; a new order inside `records_before`, which changes landed code with its committed tests | `decisions.md` Q-R22 (owner): independent of the row order of the payload and of the text of `date` |
| D-266 | `prompt_sha256` is `sha256_hex(SYSTEM_PROMPT)`, for `AgentSpec.prompt_sha256` and for `model_calls.prompt_sha256`, as built by U06. The tool definitions of `toolspec::definitions()` and the frame of `initial_messages` and `data_block` are not part of the agent ID | A hash that also covers the tool definitions and the frame | `decisions.md` Q-R23 (owner). The frame is pinned by known answers (R-744, R-962); the tool names are in the ID through `tools` (D-128) |
| D-267 | The one record read of `load_inputs` stays as built by U05: `records_before` with `entity = None`, `available_from = None`, `limit = u32::MAX`. 8.3 gains a T3 bound: `load_inputs` on 50,000 `observation` records of 20 entities before the cut in under 1 s in the release profile, built by the test-only step U38 (R-961, GR-58). The fixture is 50 batches of 1,000 records, one `received_at` per batch, in an in-memory store | A limit per entity or one query per configured series, before any measurement | `decisions.md` Q-R24 (owner): kept, with a T3 measure; no optimisation without a measurement (`standards.md` section 4 row 46). D-262 gives the same limit for U13. A draft of the test, kept outside the repository, measured 0.13 to 0.14 s in release on the development machine, with and without the order of D-265. The fixture is the architect's reading (section 11) |
| D-268 | `crates/agent/src/prompt.rs` and `crates/agent/prompts/system-v1.txt` are ratified as built by U04 at `db412d5` (6.9 "Prompt, exact"): two messages without tool fields; the two blocks separated by two line feeds; the allocatable list a compact JSON array of strings in byte order, passed through `data_block`; `SYSTEM_PROMPT` the 960 bytes of the file, pinned by its SHA-256 and its schema line. `data_block` takes its label as `BlockLabel<'a>(pub &'a str)`, a type of `prompt.rs` that derives `Debug, Clone, Copy, PartialEq, Eq` and checks nothing | One line feed or none between the blocks; the list as one ID per line, which needs a second escape rule; a copy of the whole prompt text in a test; `data_block(label: &str, json: &str)` under an ST-13 exception, the signature of this document before revision 12 | `decisions.md` "Revision 12" (A2, A3, A4). `BlockLabel` comes from the review of chain `skeleton-agent` (ST-13), after the answers; the texts that A2 and A3 pin are unchanged by it. Pinned by R-962 (U39) |
| D-269 | `load_inputs` is ratified as built by U05 at `3e830c0` except three points. Ratified: the return type `Result<BundleInputs, AgentError>` with no alias; `universe` in symbol order and `strategies` in id order, the other lists in no specified order; "latest 3" counts records, not dates; `date` and `value` cleaned and cut to `agent.max_text_chars`; `Invalid` for a `session_cut` of `None`, `Store` for a failed read and for stored fields that are no JSON object of strings, the variant being the interface. Changed: the tie order (D-265); the `entity` of a record is cleaned with `agent.max_text_chars` wherever it is written (`macro.series` by step U37 with a red phase; `filings.symbol`, `headlines.symbol` and the `entity` and `external_id` of a `records` tool result by the unbuilt U12, U13 and U08), while every read and the count per entity use the stored entity; without a stored snapshot a configured instrument has kind `stock` when `[[stocks]]` names it and `etf` otherwise (the uncommitted step U14, R-828) | A `Result` alias in `pt-agent`; an order of `macro_rows` given by `load_inputs`, which `build` gives already; "the latest 3 dates"; a count per cleaned entity, by which two stored entities share three rows; `etf` for every configured instrument, as built | `decisions.md` "Revision 12" (A5 to A8, A10 to A12). R-732 records the same two kinds in a snapshot. Pinned by R-963 (U40); `standards.md` section 4 row 47 |
| D-270 | The rows that `propose` writes are ratified as built by U06 at `0c7c183` (6.9 "`propose`, as built by U06"): the bundle hash is `sha256_hex` of the text that `build` returns for the inputs of `load_inputs` with `agent.max_bundle_bytes`, and `bundles.sha256`, `model_calls.bundle_sha256` and `proposals.bundle_sha256` hold it; the bundle `created_at` is the clock reading cut to whole seconds; `created_at` of a `model_calls` and of a `proposals` row is the clock reading when the row is written, not cut; `latency_ms` is `ChatReply.latency_ms`. For the unbuilt U25: a call that ends in a `ModelError` is logged with `latency_ms` 0 | A row `created_at` equal to that of the bundle; a `latency_ms` of NULL, which the column of migration 0008 does not allow; a measured latency of a failed call, which `ModelError` does not carry | `decisions.md` "Revision 12" (A14, A15). The committed `propose_valid.rs` asserts the hash, the `prompt_sha256` and the bundle `created_at`; no test compares the other two |
| D-271 | Revision 12 edits no row of a committed step (U01 to U06 and U30 stay as committed) and no committed test file. Three new steps open chain `agent-bundle`, before U11: U36 (R-959) and U37 (R-960) change `crates/agent/src/store_view.rs`, each with a red phase and its own new test file; U38 (R-961) adds the `#[ignore]` test of the T3 measure after them, so it is written against the read with the tie order. Two new test-only steps without a red phase join the unstarted chain `agent-format-pins`: U39 adds `crates/agent/tests/prompt_pins.rs` (R-962), U40 adds `crates/agent/tests/load_inputs_pins.rs` (R-963); every case of U40 stores records with distinct `available_at` and an entity that `clean` leaves unchanged, so it holds before and after U36, U37 and U11 to U14. The rows of U09, U14 and U38 to U40 carry the new Uses; the requirement rows of U08, U09, U12, U13, U14 and U25 gain text; R-741 (4) is reworded | A step added to `skeleton-agent` after U06; an edit of the committed `load_inputs_basic.rs` or `prompt.rs` tests; a new chain for the steps of `store_view.rs`, which `agent-bundle` would follow for the same file; the T3 test in `agent-format-pins` | `decisions.md` "Revision 12" (revision mechanics: code steps in `agent-bundle` before U11, pins in `agent-format-pins`). The place of U38 is the architect's reading: `decisions.md` names one test-only step and no chain. Precedent D-255, D-264 |
| D-272 | `ToolLimits` gains `pub stocks: &'a BTreeSet<Symbol>`. `parse_call` refuses a `features` call for a symbol outside it with the reason `symbol is not a stock`, after the universe check and before `name` is read; no other tool reads the field. `propose` fills it with the symbols of `[[stocks]]`. Step U42 at the head of chain `agent-tools`, before U21, with a red phase; it adds `stocks: &symbols,` to the one struct literal of the committed `crates/agent/tests/toolspec.rs` | The stock rule in `execute`, by which a `ToolCall` outside the limits of 6.6 exists; a second `ToolLimits` whose `symbols` are the stocks, built by the caller for `features`; the step in `agent-toolbox` before U09 | `decisions.md` Q-R26 (owner); S157-X09: every `ToolCall` stays inside the limits. The architect's readings: the place of the check, between the universe check and `name`; `stocks: &symbols` in the committed helper, so that its `features` case for SPY stays accepted. U09 builds `ToolLimits` with two fields and U42 adds the third in `run.rs` |
| D-273 | `definitions()` returns the eight entries of 6.6 "Tool definitions, exact": the order of the table of the tools; one sentence or two of description per tool; a closed parameter object with the bounds of "Tool calls, exact"; the five readable kinds and the three feature names as an `enum`. Step U41 builds it in chain `agent-toolbox`, between U08 and U09, in `toolspec.rs` with one new test file; R-964 pins the value, each description and the SHA-256 of the text | A text left to the implementer of U09, whose Files exclude `toolspec.rs`; a description per argument; strategy IDs or universe symbols as an `enum`, which needs the config as an argument; the text hashed into the agent ID | `decisions.md` "Revision 13", plan defect: U09 (R-752) and R92 (R-858) call the function and no step built it. D-266: the text reaches the model and is not in the agent ID, so a known answer pins it. The wording of the eight descriptions and the schema keys (`minimum`, `maximum`, `maxLength`, `pattern`, `enum`) are the architect's and open to the owner; a change moves the pinned hash and nothing else |
| D-274 | `parse_call` is ratified as built by U07 at `77e591b` except the stock rule (D-272): the twelve reason forms and the order of the checks (6.6 "Tool calls, exact"); numbers read with `as_u64`, so `5.0`, `1e1`, `"5"`, a negative value and a value above `u32::MAX` are refused (D-201); `"entity": null` refused with `entity must be a string`; an entity that is not ASCII refused; the empty entity accepted as `Some("")`; the last of two equal keys wins; `ToolCall` derives `Debug, Clone, PartialEq` and `ToolLimits` `Debug, Clone, Copy`; the three feature names are a private constant of `toolspec.rs` beside that of `crates/data/src/view.rs`. The signature keeps two adjacent `&str` parameters under an ST-13 exception | An enum of reasons; a refusal of a repeated key, as the proposal parser has; a nullable `entity`; a refusal of the empty entity; a type of its own for `name`, as `BlockLabel`, which changes the locked test of U07; one constant of the names in `pt-core` | `decisions.md` Q-R25 (owner) and "Revision 13". `standards.md` section 4 rows 48 to 51 and section 5.2. Pinned by R-966 (U43). No reason repeats text taken from the call, so a tool message carries no text of the model back to it |
| D-275 | `execute` is ratified as built by U08 at `ac58777` (6.6 "`execute`, as built by U08"): `UniverseList` calls `load_inputs` and writes its `universe` rows, with the record read of D-267 at each call and an error result when that read fails; `ToolEnv` has a hand-written `Debug` without `view`; a field name is written as stored, and a field value, the `entity` and the `external_id` are cleaned (D-269); `days` is an exact duration of `days` times 24 hours before the cut, inclusive; a failure is `{"error":"<Display of the AgentError>"}`, and `propose` writes the same form for a call that `parse_call` refuses | A universe function without the record read, which is a second copy of the rule of U14; a window of New York calendar days; cleaned field names, which could make two names one key; a `Debug` bound on the landed trait `HistoryView`; another error form for a refused call | `decisions.md` "Revision 13". `standards.md` section 4 row 52. Pinned by R-967 (U44); the tool message of a refused call is built by U09 (R-752). The architect's reading: R-967 pins the head `store error: fields of record <id>: ` for `records` and only `store error: ` for `universe`, whose text comes from `load_inputs` (D-269: not an interface) |
| D-276 | `trader ingest tick` is ratified as built by R79 at `7408ac4` except the empty override (D-277), as 6.10 "`trader ingest tick`, exact" states: the order config, transport, store; the lines of a failed fetch and of a second tick; `<NAME>` as the upper-case source name, read for every source; no Alpaca key for `ingest tick` and `ingest probe` while no configured source has `transport = "alpaca"`, and `wiring::build_client` from R86 when one has; an empty secrets map until R85. After the tick of R-767 `trader ingest status` prints `backfilled=2` (R83) | The keys loaded for every `ingest` command, which the committed tests of R79 do not supply; a rule for `-` in a name, which no name holds; the secrets loaded by R79 | `decisions.md` "Revision 13"; D-250, D-253, D-198. Pinned by R-968 (R105). The architect's readings: the store not opened is asserted by the absence of the file of `run.db_path`; `ingest probe` follows the key rule of `ingest tick` from R84, and both build the client when any configured source is an `alpaca` source |
| D-277 | A set, empty `PT_SOURCE_URL_<NAME>` is refused: exit 1, empty standard output, no request, the store not opened. `source_base_urls` passes every set value to `HttpTransport::with_base_urls`, whose `is_loopback` check refuses the empty text. Step R106 at the head of chain `cli-ingest`, before R82, with a red phase | The empty value read as unset, as built by R79 | `decisions.md` "Revision 13" (not ratified as built): a set and empty `PT_ALPACA_DATA_URL` is refused, and an empty test hook read as unset sends the request to the configured host. The architect's reading: the head of the chain, so that R84 builds `ingest probe` on the rule |
| D-278 | Revision 13 edits no row of a committed step (U07, U08 and R79 stay as committed, and so does every step of `skeleton-agent` and `agent-proposal`). U41 (R-964) joins `agent-toolbox` between U08 and U09. U42 (R-965) opens `agent-tools`. R106 (R-969) opens `cli-ingest`. Two new test-only chains without a red phase: `agent-toolbox-pins`, After `agent-tools`, with U43 (`crates/agent/tests/toolspec_pins.rs`, R-966) and U44 (`crates/agent/tests/tools_pins.rs`, R-967); `skeleton-cli-pins`, After `skeleton-cli`, with R105 (`crates/cli/tests/ingest_tick_pins.rs`, R-968). The rows of U09 and R86 carry new Uses; the requirement rows of U09, R83, R84, R85 and R86 gain text | `agent-toolbox-pins` After `agent-toolbox` alone, where the struct literal of a pin would break at U42; a pin of the text `tool not available`, which U21 to U24 remove; the pin steps inside `agent-tools` or `skeleton-cli`; a pin of the second tick, which R104 holds | `decisions.md` "Revision 13" (revision mechanics). The architect's reading: "After agent-toolbox, placed after the Q-R26 step" is After `agent-tools`, which is After `agent-toolbox`, because a chain is ordered after whole chains. Every case of U43, U44 and R105 holds before and after the later steps of its component (section 10). Precedent D-255, D-271 |
| D-279 | `crates/agent/src/proposal.rs` is the second source file that holds a `#[cfg(test)] mod tests`, beside `crates/text/src/sestm.rs` (D-207). Its two tests assert that `serde_json::from_str::<Top>("1")` and `serde_json::from_str::<Entries>("1")` fail with the text ``invalid type: integer `1`, expected a JSON object at line 1 column 1``, which holds the `expecting` text of the private visitors `TopVisitor` and `EntriesVisitor`. As built by the fix-up `ce401a6` of U02 (chain `skeleton-agent` at `102455c`). No other source file holds a test | A public function that returns the serde error, whose one caller is a test (ST-15); the two mutants listed as equivalent in 8.4, which leaves the T2 gate of `proposal.rs` red (GR-45); `read` changed to carry the serde text into the reason, which changes the closed list of 6.9 | `decisions.md` "Revision 13", last entry (recorded for the coordinator after the mutation gate; no owner answer, and the owner may overturn): `read` maps every `serde_json` error to `not_json`, so the text cannot be observed through `parse` or `from_json`. The text is that of `serde_json` 1.0.157 and no interface; an upgrade that rewords it changes the two tests in its commit. The reviewer of chain `skeleton-agent` does not flag the module |
| D-280 | The array `DESIGNED` of the landed `crates/cli/tests/help_flags.rs` holds the 21 flags of `be771c0` and `--session`. R80 lists the file in its Files, adds the entry and one test of the help text of `trader agent propose` in its commit, and runs the file in its Proof. Standing rule (section 10): a step that adds a flag to a command lists `help_flags.rs` and adds the flag in the same commit | An edit of `docs/design/paper-trader-fixes` (R-550 amended); a step of its own for the array, before or after which the check fails; the session as a positional argument | `decisions.md` "Revision 14", plan defect: without it R80 fails T0 on the landed test. Precedent: R67 (`39eeabb`) added `--out` with its command. No other flag of 6.10 is new: `--source` is in the array. The architect's readings: R-970 in the Reqs of R80, and the one added test, as the landed file holds for `--if-due` and `--capital`. `standards.md` section 4 row 54 |
| D-281 | The limit of tool calls is a hard cap: a reply whose calls would take the count of the seed above `agent.max_tool_calls` ends the seed with status `error`, reason `tool_limit`, and none of its calls runs (6.9 "`propose`, tool turns", row Cap). Built by the fix-up of U09 in the reopened chain `agent-toolbox`, inside the Files of U09; R-752 is amended and no requirement row is added for it | The limit tested once per reply, as built at `efeda6f`, by which one reply passes it; the calls of a reply run up to the limit and the rest refused, by which the model reads a partial answer; a new step at the head of `agent-loop` with its own requirement row, the placement of the Q-R27 answer | `decisions.md` Q-R27 (owner): D-156 holds exactly, and no new text reaches the model. `decisions.md` "Revision 14", last entry (the coordinator; no owner answer, and the owner may overturn): the review of the chain returned changes requested on U09 for this point, so the chain was reopened and the fix-up replaces the step. `standards.md` section 4 row 53 |
| D-282 | The tool turns of `propose` are ratified as built by U09 at `efeda6f` except the cap (D-281), as 6.9 "`propose`, tool turns" states: a seed that ends at the limit returns `Ok` with the outcome `(seed, "error")` and one `proposals` row `error`, `tool_limit`, NULL allocation; `max_tool_calls = 0` gives the same reason; the reply that ends the seed is a `model_calls` row `ok`; the next seed runs; every request carries `tools = definitions()`; the assistant message is appended as received, and each `tool` message carries the `id` of its call as given; a reply with content and a call is a tool reply; `turn` counts the requests of a seed from 0; every answered call counts, refused or failed; `ToolLimits.symbols` is the `[[universe]]` symbols without the risk-free symbol | `Err` at the limit, as a refused final reply gives until U25; a reason of its own for a limit of 0; a `model_calls` status other than `ok` for the reply that ends the seed; a refused call that does not count, by which a model can ask without end; the risk-free symbol as a tool symbol | `decisions.md` "Revision 14" (assumptions, U09 as built). Pinned by R-972 (U45). The architect's reading: the pins call `records`, refused `bars` and unknown tools only, so they hold before and after U42 and U21 to U24 |
| D-283 | `trader agent propose` is specified for R80 as 6.10 "`trader agent propose`, exact" states: the order stage, config, `agent.enabled`, `ModelClient::new`, owner file, store, session, `propose`; exit 4 below `dry_run`, 2 on an argument error, 1 on every other refusal, with empty standard output and one JSON `error` line; the four word groups; not stored tested before not complete; complete as `session_cut(session) <= now`; `--session` required until R90; no Alpaca key; exit 1 when the primary seed is not `valid`; a second run prints the stored statuses under the same exit rule. R-859 holds the two checks of a given session; R-876 keeps the default session and `no completed session` | The session checks left to R90, by which R80 proposes for any date; `agent.enabled` tested after the store is opened; an exit code of its own for a session refusal; a rule of completeness other than the session cut; the Alpaca keys loaded as for the other staged commands | `decisions.md` "Revision 14" (assumptions). D-125, D-129. Pinned by R-971 (R108); the lines of a refused final reply and of a second run by R107. The architect's readings, each observed on the work of R80: a store without a stored session exits 1 with a message that is no interface; a malformed date exits 2 before the stage check; a refusal before the store leaves the file of `run.db_path` absent; and, not observable before U25, a refused final reply of the second seed alone exits 0. `standards.md` section 4 row 55 |
| D-284 | Revision 14 edits no row of a committed step (U07, U08, U41, U09 and R79 stay as committed, and so does every step of `skeleton-agent`, `agent-proposal` and `agent-bundle-sections`). The row of the uncommitted R80 gains R-970 in Reqs, `crates/cli/tests/help_flags.rs` in Files and `--test help_flags` in Proof. The row of the uncommitted R90 gains `crates/cli/src/cli.rs` in Files and the test file of R80 in Uses and Proof. R107 keeps its row under the amended R-859. Two new test-only steps without a red phase: U45 joins `agent-toolbox-pins` after U44 (`crates/agent/tests/propose_tools_pins.rs`, R-972); R108 joins `skeleton-cli-pins` after R105 (`crates/cli/tests/agent_propose_pins.rs`, R-971). No chain is new and no chain gains an After | A step for the cap in `agent-loop` (D-281); the pins of the tool turns inside `agent-toolbox`, which is in review; the pins of the command inside `skeleton-cli`; a pin of the missing `--session`, which R90 removes | `decisions.md` "Revision 14" (revision mechanics, pins, and the last entry). The architect's reading: R90 makes the flag optional in `cli.rs`, which its row lacked. Every case of U45 and R108 holds before and after the later steps of its component (section 10). Precedent D-278 |

## 8. Testing

### 8.1 Levels

| Component | Level | Notes |
| --- | --- | --- |
| A, B, H, M, T; pure files of S and U | Unit and integration tests on values | No I/O; the one property test (R-823) lives in `crates/validate/tests/` and takes the shared runner (ST-27). The one unit test inside a source file is that of `crates/text/src/sestm.rs` (R-797 before clipping, D-207); `cargo test -p pt-text` and `CHECK_T1` run it. Revision 13 (D-279): `crates/agent/src/proposal.rs` is the second source file with a unit test module: its two tests assert the `expecting` text of the private visitors `TopVisitor` and `EntriesVisitor`, which `read` discards; `cargo test -p pt-agent` and `CHECK_T1` run them. No other source file holds a test |
| C | Integration tests on TOML text | |
| D | Integration tests on an in-memory store | Append-only triggers, idempotent puts, strict cut |
| S | `HttpTransport` against a `tiny_http` server on loopback; `AlpacaTransport` against `pt-mock-alpaca` with `reply_next`; `FileTransport` on a temporary directory | Fixtures under `crates/sources/tests/fixtures/sources/`, synthetic (ST-46). Revision 10: a test of `tick` passes its own `Transport` values in `Transports`, reads `fetches` and `payloads` through its own `rusqlite` connection on a file store, and reaches a store failure through a raising trigger added with `Store::execute_raw` (D-251) |
| E, Q (revision 4) | `HttpClient` and `Alerter` against `tiny_http` servers on loopback: a redirecting server with a second server that must receive nothing; a non-blocking `TcpListener` as the proxy that must receive nothing | Section 10, proxy tests |
| F (revision 4) | A scan of the crate's own `tests` directory | No server |
| G | Integration tests on a store seeded with records | |
| X, Y | `ModelClient` against `MockModel` | |
| U | `propose` against `MockModel` and a seeded store; the replay check of R-750 | Revision 11: a test of `build` compares the whole text, a fragment of it, or the value that `serde_json` parses from one key, and no `f64` by `==` (ST-28); a test of `proposal` compares the `to_json` text where a scale matters, because `Decimal` equality is by value. Revision 12: a test of `load_inputs` runs on `Store::open_in_memory()` with a config parsed from text of the test file, and sorts a list other than `universe` and `strategies` before it compares it; a test of the prompt compares whole texts. Revision 13: a test of `parse_call` compares the reason text; a test of `definitions` compares values and the hash of the text; a test of `execute` compares the whole output, or the value parsed from it where a later step may add to the output. Revision 14: a test of the tool turns of `propose` compares the messages of a request as parsed JSON values and the rows of `model_calls` and `proposals`; it never compares the bundle text |
| V | `evaluate_agent` on a seeded store | |
| R | Command tests with `pt-mock-alpaca`, `MockModel`, a loopback source server and fake keys | Revision 13: a test of `trader ingest tick` that names no `alpaca` source removes `APCA_API_KEY_ID`, `APCA_API_SECRET_KEY` and `PT_SECRETS_FILE` from the environment of the command; "the store is not opened" is asserted by the absence of the file of `run.db_path`. Revision 14: a test of `trader agent propose` removes the Alpaca variables and `PT_SECRETS_FILE` from the environment of the command, reads standard error as lines of JSON and compares the `message` by a word group of 6.10 |

### 8.2 What the full check must run

`CHECK_T1` unchanged: `cargo fmt --all --check`; both Clippy calls; `cargo test --workspace --locked`; `cargo build --workspace --locked`. The workspace gains five packages; `CHECK_T0` maps `crates/<dir>/` to `-p pt-<dir>` and needs no change.

### 8.3 Performance (T3, `#[ignore]`)

Every bound is a release-profile bound: the scheduled job runs `cargo test --workspace --locked --release -- --ignored` (D-188, `decisions.md` Q-R4). A test of this table states its inputs in its file and reads no clock other than `std::time::Instant` around the measured call.

| Measure | Bound |
| --- | --- |
| `tick` with every request not due, 20 sources | Under 1 s |
| `bundle::build` from 500 records, 40 symbols | Under 1 s |
| `load_inputs` on 50,000 `observation` records of 20 entities before the cut, stored as 50 batches of 1,000 records with one `received_at` per batch in an in-memory store; the one call of `load_inputs` is timed, the seeding is not (revision 12; D-267, `decisions.md` Q-R24) | Under 1 s |
| `bocpd` on 2,520 seeded returns uniform in about +-2%, with `lambda = 250`, `a = 1`, `b = 0.0001`, `tail_mass = 1e-4` (the defaults of 6.2; as built by M26) | Under 1 s |
| `term_counts` on 1,000,000 tokens (1,000 distinct words, each 1,000 times) | Under 2 s |
| `ModelClient::chat` against a stalled server with a 2 s timeout | Returns `Timeout` in under 4 s |

### 8.4 Equivalent mutants

| File | Mutant | Why no test catches it |
| --- | --- | --- |
| `crates/strategy/src/sma.rs` | `P_0` left out of the sum and the nine prior closes divided by 9 | `P_0 > (P_0 + S) / 10` exactly when `P_0 > S / 9`, with `S` the sum of the nine prior closes: the signal is the same for every input (D-212). The file is outside `examine_globs`; the scheduled full run reports the mutant |
| `crates/strategy/src/erc.rs` | In `Erc::signals`, the NaN read for a covariance pair that `risk.cov` lacks replaced by another value | No test reaches the read: the landed `estimate_risk` inserts every ordered pair of the symbols it holds (D-215). The file is outside `examine_globs` |
| `crates/strategy/src/pairs.rs` | In `PairsGgr::signals`, the `continue` for a selected pair whose index or base is absent removed or replaced | `select_pairs` returns only keys of the map the indices and bases are built from, so the branch is never taken. The file is outside `examine_globs` |
| `crates/strategy/src/alphas.rs` | In `Alpha::value`, the arm that maps an `alpha_value` of `None` to `insufficient_history` replaced or removed | The count check before it has passed, `self.bars` is the count the formula needs, and `Alpha::new` admits the five numbers only, so `alpha_value` returns `Some` there (D-227). The file is outside `examine_globs` |
| `crates/strategy/src/gpa.rs`, `lazy.rs`, `sestm_signal.rs` | The `StrategyError::Invalid` of a `session_cut(asof)` of `None`, or of a refused feature name, replaced | No test reaches either: 16:00 New York exists on every date, and the three feature names are constants that `FeatureName::new` accepts (D-228 to D-230). The files are outside `examine_globs` |
| `crates/data/src/view.rs` | In `StoreView::load`, the `DataError::Invalid` of a refused feature name replaced or removed | No test reaches it: the three names are constants that `FeatureName::new` accepts (D-246). The file is outside `examine_globs` |
| `crates/agent/src/toolspec.rs` | In `parse_call`, the `map_err` that turns a refused `FeatureName::new` into a reason replaced or removed | No test reaches it: a name outside the three constants is refused before with `name is not a known feature`, and `FeatureName::new` accepts the three (D-274). The file is outside `examine_globs` |
| `crates/agent/src/run.rs`, `crates/cli/src/cmd_agent.rs` | The `AgentError::Invalid` of a seed above `i64::MAX`, of `max_bundle_bytes` or `max_tool_calls` above `usize::MAX`, or of a `[[universe]]` symbol that `Symbol::new` refuses, replaced or removed; in `check_session`, the `session_cut` of `None` read as complete | No test reaches them: `parse` refuses such a seed and such a symbol and bounds both sizes (6.2), and 16:00 New York exists on every date (D-282, D-283). The files are outside `examine_globs` |

## 9. Owner steps

No agent performs these.

| Step | When |
| --- | --- |
| Write `[[sources]]` entries (host, request, mapping) with `trader ingest probe`, and put source keys in the secrets file | Before `ingest.enabled = true` |
| Confirm by `trader ingest probe` that the Alpaca plan returns headlines; otherwise leave the headline source out | Before adding a source with `transport = "alpaca"` (`decisions.md` Q3) |
| Install an inference server and weights; check its licence; set `[model]`; run `trader agent doctor` | Before `agent.enabled = true` (S2-R24, S2-R33) |
| Write `[[stocks]]` (symbol, CIK, SIC) and add the stocks to `[[universe]]` | Before a `Stock` tool is listed in `agent.tools` |
| Add tool IDs and, later, the agent ID to `strategy_allowlist`; set `strategy.id` | S2-R27 |
| Confirm that the real secrets file holds no top-level key other than `key_id`, `secret_key` and `sources` | Before chain `config-hash` lands (`decisions.md` Q-R9) |
| Run `trader` on a host with a direct route to the Alpaca hosts, the webhook host and every source host | Before chain `alpaca-direct` lands (`decisions.md` Q-R8) |

## 10. Conventions for implementers

- A step's Files are a hard limit; `lib.rs` files of the new crates are written once by step W14 with every `pub mod` line of section 6, and each module file starts as a doc comment.
- A new module of a landed crate is added to its `lib.rs` by the step named in the plan, not by the step that fills it.
- A test of a source uses a synthetic body; no test contacts a host other than loopback.
- No test and no fixture holds a key; the fake source secret is `FAKE-SOURCE-KEY`.
- Floats compare within a named tolerance (ST-28): `1e-9` for the tools, `1e-5` for `sestm_score` (R-798). `1e-6` is the bracket width of its search, not a test tolerance (revision 5, D-206). Revision 6: `1e-8` for the converged weights of `erc_weights` (R-810), `1e-12` for its fallback, `1e-6` for the signals of `erc-v1` (R-811); a signal of 1, -1 or 0 is compared within `1e-9` like any other; the `p_0 = ref` cases of `trend-ema-v1` pass a close that equals `ref` bit for bit (R-808, R-926). Revision 7: the committed tests of H31 to H36 and H47 compare within `1e-12`; a pin test of revision 7 and the tests of H48 compare a finite value within `1e-9`, test a NaN with `is_nan()` and an infinity with `is_infinite()` and its sign, and compare an `Option<f64>` with `None` by `assert_eq!`, as the committed tests of H31 and H32 do. Revision 8: a pin test of `put_features` compares a stored value within `1e-12`, as the committed `pit_features.rs` does; the tests of D72 to D76 and of T18 hold their own helpers and their own store, and edit no test file of a committed step.
- A proxy test (R-906, R-907, R-910) is the only test function of its file, so no other thread of its process reads the environment. It sets `ALL_PROXY`, `all_proxy`, `HTTPS_PROXY`, `https_proxy`, `HTTP_PROXY`, `http_proxy` to the URL of a non-blocking loopback `TcpListener` and removes `NO_PROXY`, `no_proxy` before it builds the client, and restores all eight after the call. Revision 9 (D-244): step E46 brings the landed test of R-906 to this rule; before it, `crates/alpaca/tests/http_direct.rs` restores none of the eight and passes on any error of `accept`.
- Revision 9: the tests of S21, S22, H57 and G55 hold their own helpers and edit no test file of a committed step; the locked `crates/sources/tests/extract_rows.rs` of S02 stays unedited. A test of `parse_instant` compares the instant or its `to_rfc3339` text (`2024-03-01T15:00:00.500+00:00` for the half second). A test of `StoreView` compares a feature value within `1e-9`, as the committed `view_features.rs` does.
- Revision 10: the tests of S24 and S25 hold their own helpers and edit no test file of a committed step (`http_transport.rs`, `http_transport_edges.rs`, `http_transport_direct.rs`, `tick_basic.rs`). A test of `tick` that needs a failing store write adds `CREATE TRIGGER <name> BEFORE INSERT ON records BEGIN SELECT RAISE(ABORT, '<text>'); END` through `Store::execute_raw` on its own store; `Store` gains no seam (D-251). A stored instant read as text has the nanosecond form of 6.3 "Stored instants" (`2024-03-05T12:00:00.000000000Z`). A test of `HttpTransport` that must send nothing polls its `tiny_http` server once with `try_recv` after the call returned, and `None` is the pass. A body written in a test file carries `"synthetic":true`.
- Revision 11: the tests of U29 to U35 hold their own helpers and edit no test file of a committed step (`agent_id.rs`, `proposal_valid.rs`). A bundle test builds `BundleInputs` and every row by struct literal and takes a previous allocation from `proposal::from_json`. A bundle test passes `max_bytes = 1_000_000`, so it holds before and after U15. A test of a bundle step compares the whole text only when the sections that a later step writes are empty in its input; otherwise it compares a fragment of the text (from a key to the next key) or the value parsed from one key. `bundle.rs` holds the text `Allocation {` nowhere (GR-38), reads no clock (GR-35) and writes the keys of every object in byte order by its own code. A pin of U34 or U35 writes every decimal without a trailing zero, so it holds before and after U29. The cases of U10 are written against the value rule of U29, which precedes it in the chain.
- Revision 12: the tests of U36 to U40 hold their own helpers and edit no test file of a committed step (`load_inputs_basic.rs`, `prompt.rs`, `propose_valid.rs`, `propose_view.rs`, `common/mod.rs`). A test of `load_inputs` parses its config from text in the test file and stores records with `Store::put_records` on `Store::open_in_memory()`. A test of a tie stores the tied records in one `put_records` batch with one `received_at` and each `published_at` before it, so every `available_at` is that `received_at`. A test that needs stored fields that `put_records` cannot write inserts one row into `records` through `Store::execute_raw`, with the instants in the nanosecond form of 6.3 "Stored instants". A pin of U40 stores records with distinct `available_at` and an entity that `clean` leaves unchanged, so it holds before and after U36, U37 and U11 to U14. The pin of `SYSTEM_PROMPT` holds its hash as a literal. The test of U38 is `#[ignore]`, states its inputs in its file and reads `std::time::Instant` around the one call of `load_inputs`. A caller of `data_block` writes the label as `BlockLabel("<label>")`.
- Revision 13: the tests of U41 to U44, R105 and R106 hold their own helpers and edit no test file of a committed step; the one exception is the line `stocks: &symbols,` that U42 adds to the helper of `crates/agent/tests/toolspec.rs`. A test file of `pt-cli` names `mod common;` and uses `SourceServer`, `stdout` and `stderr` of it. A pin of U43 builds `ToolLimits` with the three fields, the tools `tsmom-v1`, the symbols AAPL and SPY and the stock AAPL. A pin of U44 runs on `Store::open_in_memory()` with a config of one `[[universe]]` entry and no `[[stocks]]`, passes an empty `MemoryView`, stores records through `Store::put_records` with their own `received_at`, and inserts a row that `put_records` cannot write through `Store::execute_raw`; it compares the `error` text of `universe` by its head `store error: ` only, so it holds before and after U36, U37 and U11 to U14, and it calls no tool other than `records` and `universe`, so it holds before and after U21 to U24. A pin of R105 runs each command once on its own temporary directory with `once` sources without a placeholder, without `PT_SECRETS_FILE` and without an Alpaca key, and passes no empty override, so it holds before and after S09 to S17, R106, R85 and R86. The test of `definitions` holds the SHA-256 of the text as a literal. A source file gains no in-file test; the two files of D-207 and D-279 keep theirs.
- Revision 14: a step that adds a flag to a command of `trader` lists `crates/cli/tests/help_flags.rs` in its Files and adds the flag to the array `DESIGNED` in the same commit (D-280); R80 does so for `--session`, and edits nothing else of that file but one added test. The tests of U45 and R108 edit no test file of a committed step. A pin of U45 runs `propose` once per store through `Setup` of `crates/agent/tests/common/mod.rs`, scripts `records` calls, refused `bars` calls and calls of unknown tools only, compares the messages of a request as parsed JSON and never the bundle text or the result of a `records` call, so it holds before and after U42, U21 to U24, U25 to U27, U36, U37 and U11 to U14. A pin of R108 holds its own helpers, runs each command once on its own temporary directory with `APCA_API_KEY_ID`, `APCA_API_SECRET_KEY`, `PT_ALPACA_TRADING_URL`, `PT_ALPACA_DATA_URL`, `PT_CONFIG` and `PT_SECRETS_FILE` removed, passes `--session` in every case, reads standard error as lines of JSON and compares the `message` by a word group; it scripts no tool reply, no refused final reply and no second run, so it holds before and after R90, U09, U25 and U26. "The store is not opened" is asserted by the absence of the file of `run.db_path` (D-276).
- No test sleeps (ST-26): a listener that must receive nothing is polled once with `accept` after the call returned, and `WouldBlock` is the pass.

## 11. Open questions

none

Q-R3 (how `pt-agent` reads adjusted bars with features without reaching `pt-gate`) was answered by the owner: option A, the caller supplies the view (`decisions.md` Q-R3; D-185; sections 5, 6.6, 6.9, 6.10).

Q-R4 to Q-R7 were answered by the owner (`decisions.md` "Revision 3"): release profile for the T3 timing job (D-188); an ST-13 exception row for `ModelClient::new` (D-189); white space accepted in a closing tag (D-186); userinfo refused in a source host (D-187).

Q-R8 to Q-R10 were answered by the owner (`decisions.md` "Revision 4"): direct connections only, everywhere (D-194, D-195); the secrets file stays strict for both loaders (D-197); the first status-200 fetch starts the clock of `backfilled` (D-198).

Revision 5 raised no question (`decisions.md` "Revision 5"): each of the 17 gap lines is closed by a ratified assumption. The owner may overturn two of them: the private copy of `average_ranks` in `pt-text` (D-204) and the unchanged landed `tsmom-v1` (D-211).

Q-R11 was answered by the owner (`decisions.md` "Revision 6"): option A, the damped update of `erc_weights` as built (D-146). Each other of the 14 gap lines is closed by a ratified assumption. The owner may overturn four of them: the ST-13 exception of `pair_position` (D-218), the coverage rule of `pairs-ggr-v1` (D-219), the private `close_on` copies (D-221), the session check in the wrapper of `registry::build` with none in `Erc` and `PairsGgr` (D-222).

Q-R12 was answered by the owner (`decisions.md` "Revision 7"): option A, `lazy-prices-v1` reads the newest report released before the trade month (D-224). Each other of the 10 gap lines is closed by a ratified assumption. The owner may overturn two choices: no guard on the fields that the alpha operators and `Alpha` read (D-225, D-227), and the architect's reading of Q-R12 for a value that is not finite, by which a point of month `T` is skipped whatever its value (D-224).

Q-R13 was answered by the owner (`decisions.md` "Revision 8"): option A, a scoped document read `Store::documents_of` in the new chain `store-document-scope` (D-232). Each other of the 13 gap lines is closed by a ratified assumption. The owner may overturn three of them: the reader rule, by which a reader uses the greatest `sanitizer_version` of a record (D-237); the same-key rule of `put_features`, by which a row with a stored key and another value is counted as a duplicate (D-234); the text field `UniverseMember.kind` (D-235). The architect's readings inside D-237 that `decisions.md` does not state are the strict meaning of "an earlier document" in the headline duplicate rule and the filing record as the place of `form` and `period_end`; both specify steps not yet built (G46, G48).

Q-R14 was answered by the owner (`decisions.md` "Revision 9"): option A, an array of scalars is joined with `,` and an object, or an array that holds an object, an array or a `null`, rejects the row (D-240). Each of the 16 gap lines is closed by that answer or by a ratified assumption. The owner may overturn five of them: the omitted missing or `null` field of a kept row (D-241), the number text (D-241), the alignment of the landed E45 test in place of an exception (D-244), the three feature names held in `view.rs` (D-246), the tie by store `id` (D-246). The architect's readings inside D-241 and D-242 that `decisions.md` does not state, each for code not yet built (S22, S16, S07): the place of the check that a row is an object, before the field checks (it differs from a missing `external_id` only for a mapped pointer that is empty); `tick` as the place of the `once` rule for a mapped field `entity`; for `csv`, the record end at LF or CRLF, the empty line that is no record, the `#` line after the header that is a data record, and the reason `columns` before the two other checks.

Q-R15 to Q-R17 were answered by the owner (`decisions.md` "Revision 10"): the request key keeps `{from}` and `{to}` as written (D-249); the body of a reply whose status is not 200 is not stored (D-250); a store failure ends the tick (D-251). Each of the 15 gap lines is closed by one of the three answers or by a ratified assumption. The owner may overturn four of them: the two landed IDs outside R-823 (D-254), `trend_ema_months = 6` in the fixture of R-823 (D-254), the base URL held by `SourcesError::Host` (D-252), `fetched` as the count of `Transport::get` calls (D-253). The architect's readings inside D-249 that `decisions.md` does not state, each for code not yet built (S16, S17): the fan-out values of the key are percent-encoded as in the request sent; the key of a document request is the `document_url` text as the record holds it.

Q-R18 to Q-R21 were answered by the owner (`decisions.md` "Revision 11"): the value rule for "at most 4 decimal places", with normalised decimals in the stored text (D-256); `f64` for the prices and scores of the bundle (D-257); `not_json` for a missing `allocation` and for one that is not an object (D-258); the `backfilled` flag of a headline row from its record (D-262). Each of the 13 gap lines is closed by one of the four answers or by a ratified assumption. The owner may overturn the text and `bool` fields of the bundle row types (D-261). The architect's readings that `decisions.md` does not state, each for code not yet built and each open to the owner: the cut of the bundle builder into five steps where `decisions.md` names two (D-264; the draft of `bundle.rs` is 334 lines); the remaining fields in declaration order as the tie order of bundle rows (D-261); `instant_text` also for the `features` tool of U21, where `decisions.md` names U08 (D-261); a string of more than 28 decimal places judged by the value `Decimal::from_str` rounds it to, so that forty places ending in a 1 are read as 0 (D-256); and the five readings of D-263 for `load_inputs` (the empty text for an absent field; `scheduled_at` as RFC 3339 text, the event not listed otherwise; `backfilled` false for a headline whose record is outside the window; the two errors). Three review findings on the committed U01 and U02 are recorded in `standards.md` (revision 11) and are not decided here.

Q-R22 to Q-R24 were answered by the owner (`decisions.md` "Revision 12"): the tie order of the latest three observations (D-265); `prompt_sha256` as `sha256_hex(SYSTEM_PROMPT)` (D-266); the unbounded read kept, with a T3 measure (D-267). Each of the 15 gap lines is closed by one of the three answers or by a ratified assumption. The architect's readings that `decisions.md` does not state, each open to the owner: the place of the T3 step U38, in chain `agent-bundle` after U36 and U37 (D-271); the fixture of the measure, 50 batches of 1,000 records with one `received_at` per batch in an in-memory store (D-267); the three stored texts that R-963 reads as "not a JSON object of strings", an array, an object with a number value and text that is no JSON, and `Store` for a listed record only (D-269); `tool_calls` empty and `tool_call_id` absent as part of the pin of R-962 (D-268). After the answers the review of chain `skeleton-agent` gave `data_block` the parameter type `BlockLabel` (D-268): `decisions.md` "Revision 12" A2 and A3 name the function without it, and the texts they pin are unchanged.

Q-R25 and Q-R26 were answered by the owner (`decisions.md` "Revision 13"): an ST-13 exception row for `parse_call` (D-274); the field `ToolLimits.stocks` with the reason `symbol is not a stock` (D-272). Each of the 22 gap lines is closed by one of the two answers or by a ratified assumption; one assumption is not ratified as built, the empty `PT_SOURCE_URL_<NAME>` (D-277). The plan defect of `definitions()` is closed by D-273. The architect's readings that `decisions.md` does not state, each open to the owner: the wording of the eight tool descriptions and the schema keys of the definitions (D-273); the stock check between the universe check and `name`, and `stocks: &symbols` in the committed helper (D-272); chain `agent-toolbox-pins` After `agent-tools` (D-278); the heads that R-967 pins of an `error` text (D-275); the place of R106 at the head of `cli-ingest` (D-277); the absence of the store file as the proof that the store was not opened, and `ingest probe` under the key rule of `ingest tick` (D-276); the exact tool message of a refused call stated in R-752 for U09, with the reasons pinned by U43, where `decisions.md` names the pin chain for the texts. The in-file unit tests of `crates/agent/src/proposal.rs` (D-279) are recorded for the coordinator and are no owner answer.

Q-R27 was answered by the owner (`decisions.md` "Revision 14"): a hard cap, the whole reply refused (D-281). Each of the 14 gap lines is closed by that answer, by a ratified assumption, by the plan defect of `help_flags.rs` (D-280) or by replan 8. The placement of the cap in the fix-up of U09, in place of a step at the head of `agent-loop`, is recorded for the coordinator and is no owner answer (`decisions.md` "Revision 14", last entry); the owner may overturn it. The architect's readings that `decisions.md` does not state, each open to the owner: R-970 in the Reqs of R80 and the one added test of the help text (D-280); `crates/cli/src/cli.rs` in the Files of R90 (D-284); for `trader agent propose`, the message of a store without a stored session as no interface, the malformed date that exits 2 before the stage check, the absent store file as the proof of a refusal before the store, and exit 0 for a refused final reply of the second seed alone (D-283); the cases of the pins of U45 and R108 (D-282, D-283).

## 12. Later phase: intraday tools (specified, not built)

| Tool | Specification | Items | Needs |
| --- | --- | --- | --- |
| Noise Area | `move_{t-i, HH:MM} = abs(Close_{t-i, HH:MM} / Open_{t-i, 9:30} - 1)` for i = 1..14; the band is `Open_{t, 9:30} * (1 -/+ sigma)` with `sigma` the 14-day mean move | S160-F01 | Minute bars, a daemon, an intraday order path |
| Pre-FOMC window | Long from 2 pm on the day before a scheduled announcement to 2 pm on the day | S158-D13 | The same; the event records of this design supply the schedule |
| Intraday news windows | Reaction and drift windows by release time | S24-F007 | The same; the headline records of this design supply the timestamps |
