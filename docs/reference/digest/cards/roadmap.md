# Build roadmap and phases

Phases, exit checks and delivery rules. Each line: item ID, locator, verbatim item text from `sources/`.

- S2-R07 (§1 table row Delivery, l.26): Delivery: An extensive roadmap with a phased rollout. No one-shot build.
- S2-R08 (§1 table row Task grain, l.27): Task grain: Work broken down as finely as possible.
- S2-R09 (§1 table row Owner steps, l.28): Owner steps: The owner handles everything that needs a human; the team says clearly at which step each is needed and isolates those steps from other work.
- S1-R80 (§Roadmap L341): Build in five phases, each ending in a check that can fail, with the reading attached to the phase that needs it.
- S1-R81 (§Roadmap L343): Phase 1, data and replication: stand up the Parquet store and reproduce a published factor from raw prices; read Tidy Finance and Fama and French (1993).
- S1-R82 (§Roadmap L343): Phase 1 exit check: your momentum series tracks the Kenneth French series closely.
- S1-R83 (§Roadmap L344): Phase 2, first strategy in an event-driven backtest: time-series momentum on a small set of liquid ETFs with a spread-plus-fees cost model; read Moskowitz, Ooi and Pedersen (2012) and Boyd et al. (2017).
- S1-R84 (§Roadmap L344): Phase 2 exit check: results agree with a second engine once costs are switched on.
- S1-R85 (§Roadmap L345): Phase 3, sizing and risk: add volatility targeting, exposure caps and the drawdown halt; read Moreira and Muir (2017), Lopez de Prado (2016) and Boyd et al. (2024).
- S1-R86 (§Roadmap L345): Phase 3 exit check: the risk gate blocks a deliberately oversized test order.
- S1-R87 (§Roadmap L346): Phase 4, paper trading: connect the same strategy core to Alpaca or IBKR paper and run the validation protocol; read Hasbrouck's notes on order handling.
- S1-C33 (§Roadmap L346): Phase 4 exit check: signals and orders match the shadow backtest every day for a full month, and failure drills pass.
- S1-R88 (§Roadmap L347): Phase 5, research discipline then extensions: add the trial log, Deflated Sharpe Ratio and overfitting probability before testing new ideas; read Bailey and Lopez de Prado (2014), Harvey, Liu and Zhu (2016), then Kelly and Xiu (2023).
- S1-X16 (§Roadmap L347): Only after phase 5's research discipline is in place, add ML signal combination or LLM text features, tested on post-cutoff dates.
- S2-R27 (§6 bullet 7, l.145): Owner-only step: Approving any new strategy before it trades on paper.
