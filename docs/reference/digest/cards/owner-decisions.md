# Owner decisions, scope and owner-only steps

Each line: item ID [locator] text, verbatim from sources/<ID>.md.
Precedence stated in the sources: S2-X02 (owner decisions are fixed) and S1-R39 (Rust-first section wins over L290-L337). Open conflicts: K01, K02, K03 in conflicts.md.

## Brief scope and confidence labels

S2-D01 [header l.3] Purpose: source material for the agent team building a self-hosted systematic trading system, validated on Alpaca paper trading.
S2-C01 [header l.5] Date: 2026-11-22.
S2-D02 [header l.7] Companion: the literature review "Algorithmic and Systematic Trading: A Literature Review for Builders" and the PDFs in `trading-papers/`.
S2-X01 [§0 l.11] The brief holds three things only (the owner's decisions, findings from the literature, facts about external systems) and contains no architecture, requirements, parameters, thresholds or task breakdown; those are the team's to decide.
S2-R01 [§0 l.13] Each fact carries a confidence label (explained in section 8); check anything not marked OPENED against its primary source before depending on it.
S2-D17 [§8 l.159] OPENED: the page was fetched and read.
S2-D18 [§8 l.159] LISTING: confirmed through a search listing or abstract only.
S2-D19 [§8 l.159] MEMORY: cited from memory and should be checked.
S2-X14 [footer l.212] This brief is research guidance for a paper-trading system; it is not investment advice.

## Owner decisions (fixed)

S2-X02 [§1 l.17] Owner decisions are fixed; do not reopen them without asking the owner.
S2-X03 [§1 table row Language, l.21] Language: Rust. Minimize Python as far as possible.
S2-R02 [§1 table row Engine, l.22] Engine: the team writes its own engine.
S2-X04 [§1 table row Paper venue, l.23] Paper venue: Alpaca paper trading. The account already exists.
S2-X05 [§1 table row Database, l.24] Database: SQLite.
S2-R03 [§1 table row First strategy, l.25] First strategy: time-series momentum on a wide set of instruments.
S2-R04 [§1 table row Delivery, l.26] Delivery: an extensive roadmap with a phased rollout; no one-shot build.
S2-R05 [§1 table row Task grain, l.27] Task grain: work broken down as finely as possible.
S2-R06 [§1 table row Owner steps, l.28] The owner handles everything that needs a human; the team says clearly at which step each is needed and isolates those steps from other work.
S2-X06 [§1 table row Live trading, l.29] Live trading: out of scope.
S2-D03 [§1 l.31] Open (team decides): universe, parameters, data plan, order handling, risk limits, acceptance thresholds, crate choices, crate layout, interfaces, phases and tickets.

## Language precedence in the literature review

S1-X8 [§Rust-first stack L222] The whole runtime can be Rust today: engine, data layer, optimizer, risk gate and broker connection, with no Python process anywhere in backtest or paper trading.
S1-R38 [§Rust-first stack L222] Python is only hard to avoid in one offline step, training ML models, and that step can hand its result to Rust as an ONNX file.
S1-R39 [§Rust-first stack L222] Where the Rust-first stack section conflicts with the Python-leaning choices in the next two sections, this section wins.
S1-X14 [§Rust-first stack L280] Python remains useful in three offline places, none of them in the runtime.

## Owner-only steps and credentials

S2-R14 [§6 l.137] The owner performs the owner-only steps; the team's plan should place each at a specific step and keep other work from blocking on it.
S2-R15 [§6 bullet 1, l.139] Owner-only step: creating the repository and its access rules.
S2-R16 [§6 bullet 2, l.140] Owner-only step: generating Alpaca paper API keys and placing them where the system reads them.
S2-R17 [§6 bullet 3, l.141] Owner-only step: choosing or changing the Alpaca market data plan.
S2-R18 [§6 bullet 4, l.142] Owner-only step: choosing the machine the system runs on and where alerts go.
S2-R19 [§6 bullet 5, l.143] Owner-only step: approving the first order sent to the paper account.
S2-R20 [§6 bullet 6, l.144] Owner-only step: reviewing validation results and signing off.
S2-R21 [§6 bullet 7, l.145] Owner-only step: approving any new strategy before it trades on paper.
S2-X13 [§6 bullet 8, l.146] Anything involving a live account is owner-only; agents never hold live credentials.
S1-X13 [§Paper trading and validation L337] Broker credentials are kept out of the repository.

## Review framing

S1-R1 [§Summary L7] The build is a small number of well-documented strategies, an event-driven engine whose strategy code is identical in backtest and paper trading, and more effort on cost modeling and overfitting control than on signal discovery.
S1-C19 [§Summary L7] This review covers about 60 papers and 11 open books.
S1-D70 [§Sources and access notes L351] The 2026 preprints in the cutting-edge section are not yet peer reviewed; the review is research and engineering guidance, not investment advice.
S1-D75 [§Sources and access notes L351] Findings quoted with numbers come from the linked abstracts or papers.
S1-D77 [§Sources and access notes L351] Links go to open versions where one exists: arXiv, SSRN, NBER, author pages or institutional repositories; classics listed with journal, volume and year but no link are behind publisher access, though working-paper copies of most are easy to find by title.
