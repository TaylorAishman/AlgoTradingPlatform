# Engine choice: adopt or write, candidate engines

Each line: item ID [locator] text, verbatim from sources/<ID>.md.
Open conflict: K02 (S1-D74 adopt vs S2-R02 own engine).

## Owner decision

S2-R02 [§1 table row Engine, l.22] Engine: the team writes its own engine.

## Decision framing

S1-D66 [§Rust-first stack L224] The first decision is engine: adopt a Rust engine or write a thin one.
S1-D74 [§Data, engines and frameworks L292] The main decision is whether to adopt an existing event-driven engine or write your own, and for a system meant to reach a broker, adopting one saves the hardest work.
S1-D68 [§Data, engines and frameworks L292] Order state machines, reconnection handling and fill simulation are where home-built systems fail; a small vectorized research layer on top of an adopted engine is the common split.
S1-D67 [§Rust-first stack L233] Two combinations fit: Nautilus Rust crates with an Interactive Brokers paper account (most engine for least code), or a thin own engine with an Alpaca crate (free paper venue, simplest stack, suits daily-bar ETF strategies).

## Rust engines

S1-I2 [§Rust-first stack table L228] NautilusTrader Rust crates: strategies, backtests and live trading in pure Rust; data, execution and risk engines, matching engine, portfolio, cache and indicators; Rust adapters for Interactive Brokers and Databento among 18 venues; limits: no Alpaca adapter, Rust API still changing between releases, LGPL-3.0.
S2-C26 [§5 table row 5, l.130] NautilusTrader's Rust crates run strategies, backtests and live trading without Python, with no Alpaca adapter; its docs say the Rust API is still changing; LGPL-3.0 (OPENED).
S2-C56 [§8 Rust row 5, l.207] NautilusTrader Rust docs: https://nautilustrader.io/docs/latest/concepts/rust/; OPENED.
S1-I3 [§Rust-first stack table L229] Barter: MIT-licensed engine for live, paper and backtest with pluggable Strategy and RiskManager traits and mock execution; limits: market-data integrations are crypto exchanges, license text says it is not intended for production use.
S2-C27 [§5 table row 6, l.131] Barter: MIT-licensed Rust engine for live, paper and backtest; market data integrations are crypto exchanges; its license text says it is not intended for production use (LISTING).
S2-C57 [§8 Rust row 6, l.208] Barter: https://docs.rs/crate/barter/latest; LISTING.
S1-I4 [§Rust-first stack table L230] hftbacktest: tick-level backtests modeling feed latency, order latency and queue position, same code runs a live bot; limits: built for order-book strategies, needs full depth data, overkill for daily bars.
S2-D16 [§5 table row 7, l.132] `hftbacktest` is a Rust backtester that models latency and queue position from full order-book data (LISTING).
S2-C58 [§8 Rust row 7, l.209] hftbacktest: https://docs.rs/hftbacktest/; LISTING.
S1-I5 [§Rust-first stack table L231] Your own thin engine: full control and smallest dependency surface, a daily-bar event loop is a few hundred lines; limits: you own the order state machine, reconnection and fill simulation.

## Other engines and frameworks

S1-I29 [§Data, engines and frameworks table L296] NautilusTrader (pypi nautilus-trader): Rust-native engine with a Python API; deterministic event-driven backtests and live trading from the same strategy code; LGPL-3.0; closest match to the architecture, steepest learning curve.
S1-I30 [§Data, engines and frameworks table L297] QuantConnect LEAN: open-source C# engine running Python or C# algorithms; runs locally through Docker and the LEAN CLI; many brokerage plugins including Interactive Brokers; local data is your responsibility.
S1-I31 [§Data, engines and frameworks table L298] Qlib: Microsoft's ML research platform for equities (datasets, model zoo, evaluation); research loop for ML signals, not an execution system.
S1-I32 [§Data, engines and frameworks table L299] cvxgrp markowitz-reference: reference implementation of the modern Markowitz problem; drop-in portfolio construction layer.
S1-I33 [§Data, engines and frameworks table L300] vectorbt, zipline-reloaded, backtrader: Python backtesters (vectorized sweeps in vectorbt, older event-driven designs); fast idea screening; cross-check results against your main engine.
S1-R49 [§Data, engines and frameworks L302] Check each project's current adapters and license before committing, since both change between releases.
S1-R47 [§Rust-first stack Python table L286] Cross-checking the backtest against a second engine: use Nautilus or Barter as the second engine against your own, or the reverse.
