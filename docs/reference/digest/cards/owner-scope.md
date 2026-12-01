# Owner decisions, scope and owner-only steps

What is fixed by the owner, what the team decides, and which steps need a human. Each line: item ID, locator, verbatim item text from `sources/`.

## What the brief is

- S2-R35 (l.3): The brief is source material for the agent team building a self-hosted systematic trading system.
- S2-R36 (l.3): The system is validated on Alpaca paper trading.
- S2-I50 (l.7 Companion): Companion: the literature review "Algorithmic and Systematic Trading: A Literature Review for Builders".
- S2-I51 (l.7 Companion): Companion: the PDFs in `trading-papers/`.
- S2-D01 (§0 l.11): The brief holds three things only: the owner's decisions, findings from the literature, and facts about external systems.
- S2-X01 (§0 l.11): The brief contains no architecture, requirements, parameters, thresholds or task breakdown; "Those are the team's to decide."
- S2-R01 (§0 l.13): Check anything not marked OPENED against its primary source before depending on it.
- S2-X08 (l.212): This brief is research guidance for a paper-trading system. It is not investment advice.
- S1-X17 (§Sources L351): The 2026 preprints in the cutting-edge section are not yet peer reviewed, and the review is research and engineering guidance, not investment advice.

## Owner decisions (fixed)

- S2-X02 (§1 l.17): Owner decisions "are fixed. Do not reopen them without asking the owner."
- S2-R02 (§1 table row Language, l.21): Language: Rust. Minimize Python as far as possible.
- S2-R03 (§1 table row Engine, l.22): Engine: The team writes its own engine.
- S2-R04 (§1 table row Paper venue, l.23): Paper venue: Alpaca paper trading. The account already exists.
- S2-R05 (§1 table row Database, l.24): Database: SQLite.
- S2-R06 (§1 table row First strategy, l.25): First strategy: Time-series momentum on a wide set of instruments.
- S2-R07 (§1 table row Delivery, l.26): Delivery: An extensive roadmap with a phased rollout. No one-shot build.
- S2-R08 (§1 table row Task grain, l.27): Task grain: Work broken down as finely as possible.
- S2-R09 (§1 table row Owner steps, l.28): Owner steps: The owner handles everything that needs a human; the team says clearly at which step each is needed and isolates those steps from other work.
- S2-X03 (§1 table row Live trading, l.29): Live trading: Out of scope.
- S2-D02 (§1 l.31): Open (team decides): universe, parameters, data plan, order handling, risk limits, acceptance thresholds, crate choices, crate layout, interfaces, phases and tickets.

## Precedence inside S1

- S1-R50 (§Rust stack L222): Where the Rust-first stack section conflicts with the Python-leaning choices in the next two sections (data, engines and frameworks; paper trading and validation), the Rust-first section wins.

## Owner-only steps

- S2-R20 (§6 l.137): The owner performs the owner-only steps; the team's plan should place each at a specific step and keep other work from blocking on it.
- S2-R21 (§6 bullet 1, l.139): Owner-only step: Creating the repository and its access rules.
- S2-R22 (§6 bullet 2, l.140): Owner-only step: Generating Alpaca paper API keys and placing them where the system reads them.
- S2-R23 (§6 bullet 3, l.141): Owner-only step: Choosing or changing the Alpaca market data plan.
- S2-R24 (§6 bullet 4, l.142): Owner-only step: Choosing the machine the system runs on and where alerts go.
- S2-R25 (§6 bullet 5, l.143): Owner-only step: Approving the first order sent to the paper account.
- S2-R26 (§6 bullet 6, l.144): Owner-only step: Reviewing validation results and signing off.
- S2-R27 (§6 bullet 7, l.145): Owner-only step: Approving any new strategy before it trades on paper.
- S2-R28 (§6 bullet 8, l.146): Owner-only step: Anything involving a live account.
- S2-X07 (§6 bullet 8, l.146): Agents never hold live credentials.
- S1-X15 (§Paper trading L337): Broker credentials are kept out of the repository.

## Confidence labels and things to verify

- S2-D06 (§8 l.159): OPENED: the page was fetched and read.
- S2-D07 (§8 l.159): LISTING: confirmed through a search listing or abstract only.
- S2-D08 (§8 l.159): MEMORY: cited from memory and should be checked.
- S2-R29 (§7 item 1, l.150): To verify: which ETFs are tradable on Alpaca and have history back to 2016.
- S2-R30 (§7 item 2, l.151): To verify: the bars endpoint parameters for feed selection and for split and dividend adjustment.
- S2-R31 (§7 item 3, l.152): To verify: whether fractional shares are still limited to market day orders.
- S2-R32 (§7 item 4, l.153): To verify: the websocket framing and message schema for `trade_updates`.
- S2-R33 (§7 item 5, l.154): To verify: current versions and licenses of every crate considered.
- S2-R34 (§7 item 6, l.155): To verify: current Alpaca data plan terms, which change.
