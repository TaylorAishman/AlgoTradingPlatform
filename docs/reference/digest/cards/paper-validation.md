# Paper trading validation protocol and operations

Each line: item ID [locator] text, verbatim from sources/<ID>.md.
Open conflicts: K13 (no numeric pass criteria), K14 ("a full month"), K15 (kill switch), K16 (SR annualisation).

## What paper trading can validate

S1-R5 [§Summary L14] Paper trading tests the system, not the strategy; its pass condition is daily agreement with a shadow backtest.
S1-X15 [§Paper trading and validation L317] Paper trading validates plumbing and costs; it cannot validate alpha in any reasonable time.
S1-F5 [§Paper trading and validation L317] t ~= SR * sqrt(years); t = t-statistic, SR = true Sharpe ratio, years = years of returns; a strategy with SR = 1 needs about four years of returns to reach t = 2.
S2-F01 [§3 l.65] t ≈ SR * sqrt(years); t = t-statistic; SR = Sharpe ratio; years = number of years of returns ("a t-statistic is roughly the Sharpe ratio times the square root of years").
S2-C14 [§3 l.65] A strategy with a true Sharpe ratio of 1 needs about four years of returns to reach a t-statistic of 2.
S2-X08 [§3 l.65] A paper run of a few months can validate a system; it cannot validate a strategy.
S1-R51 [§Paper trading and validation L317] Define success for the paper phase as agreement with the backtest, not profit.

## Protocol

S1-R54 [§Paper trading and validation L330] Protocol 1: freeze the strategy, parameters and cost model, and record the commit hash and the number of variants tried.
S1-R55 [§Paper trading and validation L331] Protocol 2: each day, rerun the backtest over the same day using the data the live process actually received.
S1-R56 [§Paper trading and validation L332] Protocol 3: reconcile signals, orders, fill prices and end-of-day positions; signals and orders should match exactly, and any mismatch is a bug.
S1-R57 [§Paper trading and validation L333] Protocol 4: compare realized slippage per trade with the cost model, and recalibrate the model, not the strategy.
S1-R58 [§Paper trading and validation L334] Protocol 5: track the difference between paper and shadow-backtest daily returns; a small, unbiased difference is the pass condition.
S1-R59 [§Paper trading and validation L335] Protocol 6: run failure drills (kill the process mid-order, drop the data feed, restart with open positions) and confirm the ledger and broker agree afterward.

## Operations

S1-R60 [§Paper trading and validation L337] The system needs a heartbeat with alerting.
S1-R61 [§Paper trading and validation L337] The system needs a kill switch that flattens or freezes positions.
S1-R62 [§Paper trading and validation L337] The system needs synchronized clocks.
S1-X13 [§Paper trading and validation L337] Broker credentials are kept out of the repository.

## Exit check and sign-off

S1-R67 [§Build roadmap L346] Phase 4 Paper trading: connect the same strategy core to Alpaca or IBKR paper and run the validation protocol; read Hasbrouck's notes on order handling; exit check: signals and orders match the shadow backtest every day for a full month, and failure drills pass.
S2-R19 [§6 bullet 5, l.143] Owner-only step: approving the first order sent to the paper account.
S2-R20 [§6 bullet 6, l.144] Owner-only step: reviewing validation results and signing off.
