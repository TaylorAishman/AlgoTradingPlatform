# Rust crates and the offline Python boundary

Each line: item ID [locator] text, verbatim from sources/<ID>.md.
Owner decision S2-X03: Rust, minimize Python. To verify (S2-R26): versions and licenses of every crate.

## Crates by role

S1-I6 [§Rust-first stack crates table L239] Async runtime: tokio; use at the edges: feeds, broker sockets, timers.
S1-I7 [§Rust-first stack crates table L240] Research data: polars with the `lazy` and `parquet` features; lazy queries over Parquet, larger-than-memory streaming; expect long compile times.
S2-D15 [§5 table row 4, l.129] `polars` supports lazy queries over Parquet and larger-than-memory streaming from Rust (LISTING).
S2-C53 [§8 Rust row 2, l.204] polars: https://docs.rs/crate/polars; LISTING.
S1-I8 [§Rust-first stack crates table L241] SQL over files: duckdb, datafusion; ad hoc queries on the same Parquet store.
S1-I9 [§Rust-first stack crates table L242] Ledger: sqlx with PostgreSQL or SQLite; compile-time checked queries for orders, fills and positions.
S1-I10 [§Rust-first stack crates table L243] Money and time: rust\_decimal, chrono or jiff.
S1-I11 [§Rust-first stack crates table L244] Portfolio optimizer: clarabel; Rust-native conic solver for LP, QP and SOCP, Apache-2.0; the same solver CVXPY uses by default, so Boyd's formulations port directly.
S2-C25 [§5 table row 3, l.128] `clarabel`: Rust-native interior-point solver for linear, quadratic and second-order cone programs, Apache-2.0; default solver in CVXPY for linear and second-order cone programs (LISTING).
S2-C52 [§8 Rust row 1, l.203] clarabel: https://docs.rs/crate/clarabel/latest; LISTING.
S1-I12 [§Rust-first stack crates table L245] Linear algebra and statistics: faer, nalgebra, ndarray, statrs; covariance shrinkage, HAR regressions, HRP.
S1-I13 [§Rust-first stack crates table L246] Interactive Brokers: ibapi (rust-ibapi, docs.rs 3.1.0); MIT; async Tokio client by default plus a blocking client.
S1-C18 [§Rust-first stack crates table L246] IBKR paper ports are 4002 on IB Gateway and 7497 on TWS.
S1-I14 [§Rust-first stack crates table L247] Alpaca: apca (0.30.0), alpaca-trade; community crates, no official Rust SDK; apca is async and GPL-3.0-or-later; alpaca-trade defaults to the paper endpoint.
S2-D14 [§5 table row 1, l.126] Alpaca publishes no official Rust SDK; community crates on docs.rs include `apca`, `alpaca-trade`, `alpacars`, `rpaca` and `alpaca_api_client` (LISTING).
S2-C24 [§5 table row 2, l.127] `apca` is async and licensed GPL-3.0-or-later (LISTING).
S2-C54 [§8 Rust row 3, l.205] apca: https://docs.rs/crate/apca/latest; LISTING.
S2-C55 [§8 Rust row 4, l.206] alpaca-trade: https://docs.rs/alpaca-trade; LISTING.
S1-I15 [§Rust-first stack crates table L248] Model inference: ort; ONNX Runtime wrapper; still on 2.0 release candidates.
S2-C28 [§5 table row 8, l.133] `ort` wraps ONNX Runtime for model inference in Rust and is still on 2.0 release candidates (LISTING).
S2-C59 [§8 Rust row 8, l.210] ort: https://docs.rs/crate/ort/latest; LISTING.
S1-I16 [§Rust-first stack crates table L249] Model training in Rust: burn (0.22.1), linfa, smartcore; Burn for neural networks, linfa and smartcore for classical models.
S1-I17 [§Rust-first stack crates table L250] Operations: tracing, serde, clap; structured logs, typed config, command-line entry points.
S1-I18 [§Rust-first stack crates table L251] Testing: proptest, criterion; property tests for accounting invariants, benchmarks for the hot path.

## Python only offline

S1-R45 [§Rust-first stack Python table L284] Training gradient-boosted trees or neural networks: train in Python once and export ONNX for ort, or train with Burn or linfa and accept a smaller toolbox.
S1-R46 [§Rust-first stack Python table L285] Replicating published results: port the method to Polars and clarabel; check your numbers against the published tables.
S1-D73 [§Rust-first stack L288] The costs are slower research iteration and porting work, since almost all published replication code is Python.
S1-R48 [§Rust-first stack L288] Prototype a study as a small Rust binary that writes Parquet, inspect it in the DuckDB command line, and promote it into the strategy crate only once it survives the overfitting checks.
