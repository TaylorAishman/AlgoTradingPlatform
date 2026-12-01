# Paper trading validation protocol

What paper trading proves, the daily protocol, drills and operations. Each line: item ID, locator, verbatim item text from `sources/`.

## What paper trading validates

- S1-X14 (§Paper trading L317): Paper trading validates plumbing and costs; it cannot validate alpha in any reasonable time.
- S1-F05 (§Paper trading L317): t ≈ SR * sqrt(years); t = t-statistic, SR = Sharpe ratio, years = years of returns; a true Sharpe ratio of 1 needs about four years of returns to reach a t-statistic of 2.
- S2-X05 (§3 l.65): A paper run of a few months can validate a system. It cannot validate a strategy.
- S1-R68 (§Paper trading L317): Success for the paper phase is agreement with the backtest, not profit.
- S1-R04 (§Summary L14): Paper trading tests the system, not the strategy; its pass condition is daily agreement with a shadow backtest.

## Protocol

- S1-R71 (§Paper trading protocol L330): Validation step 1: freeze the strategy, parameters and cost model, and record the commit hash and the number of variants tried.
- S1-R72 (§Paper trading protocol L331): Validation step 2: each day, rerun the backtest over the same day using the data the live process actually received.
- S1-R73 (§Paper trading protocol L332): Validation step 3: reconcile signals, orders, fill prices and end-of-day positions; signals and orders should match exactly, and any mismatch is a bug.
- S1-R74 (§Paper trading protocol L333): Validation step 4: compare realized slippage per trade with the cost model, and recalibrate the model, not the strategy.
- S1-R75 (§Paper trading protocol L334): Validation step 5: track the difference between paper and shadow-backtest daily returns; a small, unbiased difference is the pass condition.
- S1-R76 (§Paper trading protocol L335): Validation step 6: run failure drills (kill the process mid-order, drop the data feed, restart with open positions) and confirm the ledger and broker agree afterward.

## Operations

- S1-R77 (§Paper trading L337): The system needs a heartbeat with alerting.
- S1-R78 (§Paper trading L337): The system needs a kill switch that flattens or freezes positions.
- S1-R79 (§Paper trading L337): The system needs synchronized clocks.
- S1-X15 (§Paper trading L337): Broker credentials are kept out of the repository.
- S2-R25 (§6 bullet 5, l.143): Owner-only step: Approving the first order sent to the paper account.
- S2-R26 (§6 bullet 6, l.144): Owner-only step: Reviewing validation results and signing off.
