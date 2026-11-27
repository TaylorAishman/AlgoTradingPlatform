# Build roadmap and reading order

Each line: item ID [locator] text, verbatim from sources/<ID>.md.
Owner decisions S2-R04 and S2-R05 govern delivery. Open conflicts: K03, K13, K14.

## Delivery decisions

S2-R04 [§1 table row Delivery, l.26] Delivery: an extensive roadmap with a phased rollout; no one-shot build.
S2-R05 [§1 table row Task grain, l.27] Task grain: work broken down as finely as possible.

## Phases

S1-R63 [§Build roadmap L341] Build in five phases, each ending in a check that can fail, with the reading attached to the phase that needs it.
S1-R64 [§Build roadmap L343] Phase 1 Data and replication: stand up the Parquet store and reproduce a published factor from raw prices; read Tidy Finance and Fama and French (1993); exit check: your momentum series tracks the Kenneth French series closely.
S1-R65 [§Build roadmap L344] Phase 2 First strategy: time-series momentum on a small set of liquid ETFs with a spread-plus-fees cost model in an event-driven backtest; read Moskowitz, Ooi and Pedersen (2012) and Boyd et al. (2017); exit check: results agree with a second engine once costs are switched on.
S1-R66 [§Build roadmap L345] Phase 3 Sizing and risk: add volatility targeting, exposure caps and the drawdown halt; read Moreira and Muir (2017), Lopez de Prado (2016) and Boyd et al. (2024); exit check: the risk gate blocks a deliberately oversized test order.
S1-R67 [§Build roadmap L346] Phase 4 Paper trading: connect the same strategy core to Alpaca or IBKR paper and run the validation protocol; read Hasbrouck's notes on order handling; exit check: signals and orders match the shadow backtest every day for a full month, and failure drills pass.
S1-R68 [§Build roadmap L347] Phase 5 Research discipline: add the trial log, Deflated Sharpe Ratio and overfitting probability before testing new ideas; read Bailey and Lopez de Prado (2014), Harvey, Liu and Zhu (2016), then Kelly and Xiu (2023); only after that add ML signal combination or LLM text features, tested on post-cutoff dates.

## Reading order

S1-R6 [§Summary L16-27] Top-ten reading order: 1 Tidy Finance with Python; 2 Moskowitz, Ooi and Pedersen (2012); 3 McLean and Pontiff (2016); 4 Harvey, Liu and Zhu (2016); 5 Bailey and Lopez de Prado (2014); 6 Boyd et al. (2017); 7 Almgren and Chriss (2000); 8 Hasbrouck, Securities Trading: Principles and Procedures; 9 Kelly and Xiu (2023); 10 Wang (2026).
