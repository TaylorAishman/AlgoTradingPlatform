# System architecture and workspace layout

Event-driven core, the six components and the crate layout. Each line: item ID, locator, verbatim item text from `sources/`.

## Core property

- S1-R41 (§Architecture L203): Build an event-driven system in which the strategy code cannot tell whether it is in a backtest or connected to a broker; that single property is what makes paper trading a real validation step: any gap between backtest and paper results then comes from data, fills or costs, not from two diverging codebases.
- S1-I02 (§Architecture L207): Only the two outer columns change between modes: the data source on the left and the venue on the right; everything the strategy knows arrives as timestamped events, and everything it does leaves as orders.
- S1-R48 (§Architecture L218): Boyd et al.'s multi-period trading paper (https://arxiv.org/abs/1705.00109) specifies the simulation accounting precisely; NautilusTrader documents the same backtest-to-live parity design in a production codebase (https://nautilustrader.io/docs/).

## Six components

- S1-R42 (§Architecture L209): The core is six components, each behind a narrow interface.
- S1-R43 (§Architecture L211): Data handler: turns stored or streamed data into one ordered event stream.
- S1-X08 (§Architecture L212): Strategy: maps events to target positions; holds no broker or storage code.
- S1-R44 (§Architecture L213): Portfolio and sizing: converts targets to trades using the methods in the portfolio section.
- S1-R45 (§Architecture L214): Risk gate: enforces exposure caps, order-size limits and the drawdown halt before any order leaves.
- S1-R46 (§Architecture L215): Order manager: tracks each order's state, makes submissions idempotent with client order IDs, and recovers open orders after a restart.
- S1-R47 (§Architecture L216): Ledger: an append-only record of events, orders, fills and positions, which is the only source of truth for P&L.

## Workspace layout

- S1-R90 (§Rust stack L253): A workspace layout that enforces the architecture: the `trader/` layout at L255-269 is meant to enforce the architecture.
- S1-I11 (§Rust stack layout L256-258): Workspace root `trader/` with `crates/core/`: events, orders, fills, Price and Qty newtypes, Clock trait.
- S1-I12 (§Rust stack layout L259): `crates/data/`: Parquet readers, live feed adapters -> one event stream.
- S1-X11 (§Rust stack layout L260): `crates/strategy/`: signals and target positions; depends only on core.
- S1-I13 (§Rust stack layout L261): `crates/portfolio/`: sizing, clarabel optimizer, volatility target.
- S1-I14 (§Rust stack layout L262): `crates/risk/`: pre-trade checks, exposure caps, drawdown halt.
- S1-I15 (§Rust stack layout L263): `crates/execution/`: Venue trait; SimVenue, IbkrVenue, AlpacaVenue.
- S1-I16 (§Rust stack layout L264): `crates/ledger/`: append-only store, reconciliation.
- S1-I17 (§Rust stack layout L266): `bins/backtest/`: wires data + SimVenue.
- S1-I18 (§Rust stack layout L267): `bins/paper/`: wires live feed + broker venue.
- S1-I19 (§Rust stack layout L268): `bins/research/`: one-off studies writing Parquet and plots.

## What Rust enforces

- S1-R91 (§Rust stack L271): Rust gives this design four things the Python version only gets by discipline (L273-276).
- S1-X12 (§Rust stack L273): Crate boundaries are checked by the compiler: if `strategy` does not list a broker crate in its Cargo.toml, strategy code cannot touch a broker.
- S1-R54 (§Rust stack L274): The order lifecycle is an enum with exhaustive matches, so an unhandled state such as a partial fill after a cancel request is a compile error.
- S1-R55 (§Rust stack L275): Newtypes for price, quantity and cash stop unit mix-ups, and fixed-point decimals remove float drift from the ledger.
- S1-X10 (§Rust stack crates table L243): Money and time: rust_decimal, chrono or jiff; no floats for prices, quantities or cash.
- S1-R56 (§Rust stack L276): A `Clock` trait injected everywhere, a single-threaded core loop and a seeded random generator make backtests bit-for-bit repeatable, which the daily paper reconciliation depends on.
- S1-R57 (§Rust stack L278): Keep the core loop synchronous and single-threaded, with async only for I/O.
- S1-R58 (§Rust stack L278): Run parameter sweeps as many independent single-threaded backtests in parallel with rayon.
