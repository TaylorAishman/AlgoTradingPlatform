# Rust crate choices

Crates named in the sources, with licenses and status. Each line: item ID, locator, verbatim item text from `sources/`.

## Crates by role

- S1-I03 (§Rust stack crates table L239): Async runtime: tokio; use at the edges: feeds, broker sockets, timers.
- S1-I04 (§Rust stack crates table L240): Research data: polars (https://docs.rs/crate/polars) with the `lazy` and `parquet` features; lazy queries over Parquet, larger-than-memory streaming; expect long compile times.
- S2-I14 (§5 table row 4, l.129): `polars` supports lazy queries over Parquet and larger-than-memory streaming from Rust (LISTING).
- S1-I05 (§Rust stack crates table L241): SQL over files: duckdb, datafusion; ad hoc queries on the same Parquet store.
- S1-I06 (§Rust stack crates table L242): Ledger: sqlx with PostgreSQL or SQLite; compile-time checked queries for orders, fills and positions.
- S1-X10 (§Rust stack crates table L243): Money and time: rust_decimal, chrono or jiff; no floats for prices, quantities or cash.
- S1-I07 (§Rust stack crates table L244): Portfolio optimizer: clarabel (https://docs.rs/crate/clarabel/latest), Rust-native conic solver for LP, QP and SOCP, Apache-2.0, the same solver CVXPY uses by default, so Boyd's formulations port directly.
- S2-I13 (§5 table row 3, l.128): `clarabel` is a Rust-native interior-point solver for linear, quadratic and second-order cone programs, Apache-2.0; it is the default solver in CVXPY for linear and second-order cone programs (LISTING).
- S1-I08 (§Rust stack crates table L245): Linear algebra and statistics: faer, nalgebra, ndarray, statrs; for covariance shrinkage, HAR regressions, HRP.
- S1-C28 (§Rust stack crates table L246): Interactive Brokers: ibapi (rust-ibapi) (https://docs.rs/crate/ibapi/3.1.0), MIT; async Tokio client by default plus a blocking client; paper ports are 4002 on IB Gateway and 7497 on TWS.
- S1-C29 (§Rust stack crates table L247): Alpaca: apca (https://docs.rs/crate/apca/0.30.0/source/README.md) and alpaca-trade (https://docs.rs/alpaca-trade), community crates, no official Rust SDK; apca is async and GPL-3.0-or-later; alpaca-trade defaults to the paper endpoint.
- S2-I11 (§5 table row 1, l.126): Alpaca publishes no official Rust SDK; community crates on docs.rs include `apca`, `alpaca-trade`, `alpacars`, `rpaca` and `alpaca_api_client` (LISTING).
- S2-I12 (§5 table row 2, l.127): `apca` is async and licensed GPL-3.0-or-later (LISTING).
- S1-C30 (§Rust stack crates table L248): Model inference: ort (https://docs.rs/crate/ort/latest), ONNX Runtime wrapper, still on 2.0 release candidates.
- S2-I18 (§5 table row 8, l.133): `ort` wraps ONNX Runtime for model inference in Rust and is still on 2.0 release candidates (LISTING).
- S1-I09 (§Rust stack crates table L249): Model training in Rust: burn (https://docs.rs/crate/burn/0.22.1) for neural networks; linfa and smartcore for classical models.
- S1-I10 (§Rust stack crates table L250): Operations: tracing, serde, clap for structured logs, typed config, command-line entry points.
- S1-R53 (§Rust stack crates table L251): Testing: proptest for property tests of accounting invariants; criterion for benchmarks of the hot path.

## Sources

- S2-I42 (§8 Rust table, l.203): clarabel: https://docs.rs/crate/clarabel/latest (LISTING).
- S2-I43 (§8 Rust table, l.204): polars: https://docs.rs/crate/polars (LISTING).
- S2-I44 (§8 Rust table, l.205): apca: https://docs.rs/crate/apca/latest (LISTING).
- S2-I45 (§8 Rust table, l.206): alpaca-trade: https://docs.rs/alpaca-trade (LISTING).
- S2-I46 (§8 Rust table, l.207): NautilusTrader Rust docs: https://nautilustrader.io/docs/latest/concepts/rust/ (OPENED).
- S2-I47 (§8 Rust table, l.208): Barter: https://docs.rs/crate/barter/latest (LISTING).
- S2-I48 (§8 Rust table, l.209): hftbacktest: https://docs.rs/hftbacktest/ (LISTING).
- S2-I49 (§8 Rust table, l.210): ort: https://docs.rs/crate/ort/latest (LISTING).
- S2-R33 (§7 item 5, l.154): To verify: current versions and licenses of every crate considered.
