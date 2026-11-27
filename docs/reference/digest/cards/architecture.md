# Event-driven architecture, components and crate layout

Each line: item ID [locator] text, verbatim from sources/<ID>.md.
Open conflicts: K01 (ledger database), K02 (engine), K12 (risk-gate thresholds).

## Backtest-paper parity

S1-R31 [§Technical implementation: architecture L203] Build an event-driven system in which the strategy code cannot tell whether it is in a backtest or connected to a broker, so any gap between backtest and paper results comes from data, fills or costs, not from two diverging codebases.
S1-I1 [§Technical implementation: architecture L207] Only the data source and the venue change between modes; everything the strategy knows arrives as timestamped events, and everything it does leaves as orders.
S1-I41 [§Technical implementation: architecture L209] Six components make up the core, each behind a narrow interface.
S1-D65 [§Technical implementation: architecture L218] Boyd et al.'s multi-period trading paper specifies the simulation accounting precisely; NautilusTrader documents the same backtest-to-live parity design in a production codebase (https://nautilustrader.io/docs/).

## Components

S1-R32 [§Technical implementation: architecture L211] Data handler: turns stored or streamed data into one ordered event stream.
S1-R33 [§Technical implementation: architecture L212] Strategy: maps events to target positions; holds no broker or storage code.
S1-R34 [§Technical implementation: architecture L213] Portfolio and sizing: converts targets to trades using the methods in the portfolio section.
S1-R35 [§Technical implementation: architecture L214] Risk gate: enforces exposure caps, order-size limits and the drawdown halt before any order leaves.
S1-X4 [§Portfolio construction L95] Put the risk controls in code that sits between the strategy and the order manager, so no strategy can bypass them.
S1-R36 [§Technical implementation: architecture L215] Order manager: tracks each order's state, makes submissions idempotent with client order IDs, and recovers open orders after a restart.
S1-R37 [§Technical implementation: architecture L216] Ledger: an append-only record of events, orders, fills and positions, which is the only source of truth for P&L.

## Crate layout

S1-I19 [§Rust-first stack layout L258] `trader/crates/core/`: events, orders, fills, Price and Qty newtypes, Clock trait.
S1-I20 [§Rust-first stack layout L259] `trader/crates/data/`: Parquet readers, live feed adapters -> one event stream.
S1-I21 [§Rust-first stack layout L260] `trader/crates/strategy/`: signals and target positions; depends only on core.
S1-I22 [§Rust-first stack layout L261] `trader/crates/portfolio/`: sizing, clarabel optimizer, volatility target.
S1-I23 [§Rust-first stack layout L262] `trader/crates/risk/`: pre-trade checks, exposure caps, drawdown halt.
S1-I24 [§Rust-first stack layout L263] `trader/crates/execution/`: Venue trait; SimVenue, IbkrVenue, AlpacaVenue.
S1-I25 [§Rust-first stack layout L264] `trader/crates/ledger/`: append-only store, reconciliation.
S1-I26 [§Rust-first stack layout L266] `trader/bins/backtest/`: wires data + SimVenue.
S1-I27 [§Rust-first stack layout L267] `trader/bins/paper/`: wires live feed + broker venue.
S1-I28 [§Rust-first stack layout L268] `trader/bins/research/`: one-off studies writing Parquet and plots.
S1-X10 [§Rust-first stack L273] If `strategy` does not list a broker crate in its Cargo.toml, strategy code cannot touch a broker (crate boundaries checked by the compiler).

## Rust-enforced invariants

S1-R40 [§Rust-first stack L274] The order lifecycle is an enum with exhaustive matches, so an unhandled state such as a partial fill after a cancel request is a compile error.
S1-R41 [§Rust-first stack L275] Newtypes for price, quantity and cash stop unit mix-ups, and fixed-point decimals remove float drift from the ledger.
S1-X9 [§Rust-first stack crates table L243] No floats for prices, quantities or cash.
S1-R42 [§Rust-first stack L276] A `Clock` trait injected everywhere, a single-threaded core loop and a seeded random generator make backtests bit-for-bit repeatable, which the daily paper reconciliation depends on.
S1-R43 [§Rust-first stack L278] Keep the core loop synchronous and single-threaded, with async only for I/O.
S1-R44 [§Rust-first stack L278] Run parameter sweeps as many independent single-threaded backtests in parallel with rayon.
