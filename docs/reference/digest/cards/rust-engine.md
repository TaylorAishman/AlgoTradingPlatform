# Engine choice and Rust-only runtime

Adopt or write the engine, and where Python may remain. Each line: item ID, locator, verbatim item text from `sources/`.

## Rust-only runtime

- S1-X09 (§Rust stack L222): The whole runtime can be Rust today: engine, data layer, optimizer, risk gate and broker connection, with no Python process anywhere in backtest or paper trading.
- S1-R49 (§Rust stack L222): Python is only hard to avoid in one offline step, training ML models, and that step can hand its result to Rust as an ONNX file.
- S1-R50 (§Rust stack L222): Where the Rust-first stack section conflicts with the Python-leaning choices in the next two sections (data, engines and frameworks; paper trading and validation), the Rust-first section wins.
- S2-R02 (§1 table row Language, l.21): Language: Rust. Minimize Python as far as possible.

## Engine decision

- S2-R03 (§1 table row Engine, l.22): Engine: The team writes its own engine.
- S1-R51 (§Rust stack L224): The first decision is engine: adopt a Rust engine or write a thin one.
- S1-C25 (§Rust stack engine table L228): NautilusTrader Rust crates (https://nautilustrader.io/docs/latest/concepts/rust/): strategies, backtests and live trading in pure Rust; data, execution and risk engines, matching engine, portfolio, cache and indicators; Rust adapters for Interactive Brokers and Databento among 18 venues; limits: no Alpaca adapter; the docs warn the Rust API is still changing between releases; LGPL-3.0.
- S2-I15 (§5 table row 5, l.130): NautilusTrader's Rust crates run strategies, backtests and live trading without Python, with no Alpaca adapter; its docs say the Rust API is still changing; LGPL-3.0 (OPENED).
- S1-C26 (§Rust stack engine table L229): Barter (https://docs.rs/crate/barter/latest): MIT-licensed engine for live, paper and backtest with pluggable Strategy and RiskManager traits and mock execution; limits: market-data integrations are crypto exchanges, and its license text says it is not intended for production use.
- S2-I16 (§5 table row 6, l.131): Barter is an MIT-licensed Rust engine for live, paper and backtest; its market data integrations are crypto exchanges and its license text says it is not intended for production use (LISTING).
- S1-D45 (§Rust stack engine table L230): hftbacktest (https://docs.rs/hftbacktest/): tick-level backtests modelling feed latency, order latency and queue position, same code runs a live bot; limits: built for order-book strategies, needs full depth data, overkill for daily bars.
- S2-I17 (§5 table row 7, l.132): `hftbacktest` is a Rust backtester that models latency and queue position from full order-book data (LISTING).
- S1-C27 (§Rust stack engine table L231): Own thin engine: full control and the smallest dependency surface, a daily-bar event loop is a few hundred lines; limits: you own the order state machine, reconnection and fill simulation.
- S1-R52 (§Rust stack L233): Two combinations fit the goal: Nautilus Rust crates with an Interactive Brokers paper account gives the most engine for the least code, and a thin engine of your own with an Alpaca crate gives the free paper venue and the simplest stack, and suits daily-bar ETF strategies well.
- S1-R63 (§Data and engines L292): The main decision is whether to adopt an existing event-driven engine or write your own, and for a system meant to reach a broker, adopting one saves the hardest work; order state machines, reconnection handling and fill simulation are where home-built systems fail; a small vectorized research layer on top of an adopted engine is the common split.
- S1-R64 (§Data and engines L302): Check each project's current adapters and license before committing, since both change between releases.

## Other engines and frameworks (Python-leaning section)

- S1-D46 (§Data and engines table L296): NautilusTrader (https://pypi.org/project/nautilus-trader): Rust-native engine with a Python API; deterministic event-driven backtests and live trading from the same strategy code; LGPL-3.0; fit: closest match to the architecture above; steepest learning curve.
- S1-D47 (§Data and engines table L297): QuantConnect LEAN (https://github.com/QuantConnect/Lean): open-source C# engine that runs Python or C# algorithms; runs locally through Docker and the LEAN CLI; many brokerage plugins including Interactive Brokers; fit: mature and broad; local data is your responsibility.
- S1-D48 (§Data and engines table L298): Qlib (https://github.com/microsoft/qlib/blob/main/README.md): Microsoft's ML research platform for equities (datasets, model zoo, evaluation); a research loop for ML signals, not an execution system.
- S1-D49 (§Data and engines table L299): cvxgrp markowitz-reference (https://github.com/cvxgrp/markowitz-reference): reference implementation of the modern Markowitz problem; drop-in portfolio construction layer.
- S1-D50 (§Data and engines table L300): vectorbt, zipline-reloaded, backtrader: Python backtesters (vectorized sweeps in vectorbt, older event-driven designs); fit: fast idea screening, cross-check results against your main engine.

## Offline Python

- S1-X19 (§Rust stack L280): Python remains useful in three offline places, none of them in the runtime.
- S1-R59 (§Rust stack offline table L284): Training gradient-boosted trees or neural networks: why Python is tempting: mature LightGBM, XGBoost and PyTorch tooling; Rust-only alternative: train in Python once and export ONNX for ort, or train with Burn or linfa and accept a smaller toolbox.
- S1-R60 (§Rust stack offline table L285): Replicating published results: why Python is tempting: Tidy Finance, Qlib and the Boyd reference code are Python; Rust-only alternative: port the method to Polars and clarabel; check your numbers against the published tables.
- S1-R61 (§Rust stack offline table L286): Cross-checking the backtest against a second engine: why Python is tempting: vectorbt and similar are quick; Rust-only alternative: use Nautilus or Barter as the second engine against your own, or the reverse.
- S1-X18 (§Rust stack L288): The costs are slower research iteration and porting work, since almost all published replication code is Python.
- S1-R62 (§Rust stack L288): A practical rule is to prototype a study as a small Rust binary that writes Parquet, inspect it in the DuckDB command line, and promote it into the strategy crate only once it survives the overfitting checks.
