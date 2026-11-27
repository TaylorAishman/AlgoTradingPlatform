# Quick reference

Topic to card. Cards cover S1 and S2 only; S3 to S144 are deferred stubs (see INDEX.md). Open conflicts are in conflicts.md (K01 to K20).

| Topic | Card | Contains |
| --- | --- | --- |
| Owner decisions and scope | cards/owner-decisions.md | Fixed owner decisions (Rust, own engine, Alpaca paper, SQLite, TSMOM, phased delivery, no live), owner-only steps, credentials, precedence rules |
| Architecture | cards/architecture.md | Backtest-paper parity, six components, risk gate placement, crate layout, enum order lifecycle, newtypes, Clock trait, single-threaded core |
| Engine choice | cards/engine-choice.md | Adopt-or-write framing, NautilusTrader, Barter, hftbacktest, thin own engine, Python engines, second-engine cross-check |
| Rust crates | cards/rust-crates.md | tokio, polars, duckdb, sqlx, rust_decimal, clarabel, faer/nalgebra, ibapi, apca, ort, burn/linfa, tracing/serde/clap, proptest/criterion; offline Python boundary |
| Data storage | cards/data-storage.md | Append-only point-in-time storage, Parquet research store, ledger database, survivorship, free data sources, Alpaca history limits |
| Alpaca paper venue | cards/alpaca-paper-venue.md | Paper fill simulation, partial fills, what is not simulated, borrow fees, IEX vs SIP, $100k balance, IBKR paper, paper fill realism |
| Alpaca API | cards/alpaca-api.md | Data plans and limits, base URLs, POST /v2/orders, client_order_id, trade_updates stream, auth headers, fractional shares, items to verify |
| Time-series momentum | cards/tsmom-strategy.md | TSMOM definition, ex ante volatility (60-day center of mass, 261), 40% vol target, supporting evidence, volatility-scaling critiques, replication data |
| Strategy families | cards/strategy-families.md | Efficiency, factor models, momentum, adaptive markets, stylized facts, the seminal strategy families table |
| Costs and microstructure | cards/costs-microstructure.md | Cost model (half spread + fees + square-root impact), impact literature, engine divergence with costs, what paper does not simulate |
| Portfolio and risk | cards/portfolio-risk.md | Markowitz, Kelly, Ledoit-Wolf, 1/N benchmark, HRP, Boyd convex frameworks, four risk controls, risk gate, expected shortfall |
| Volatility and quant | cards/volatility-quant.md | GARCH, realized volatility, HAR, rough volatility, option pricing models, variance risk premium, CVaR, deep hedging |
| Backtest methodology | cards/backtest-methodology.md | Trustworthy-backtest conditions, look-ahead rule, multiple testing, t-stat near 3, publication decay, Deflated Sharpe, PBO, replication |
| ML and LLMs | cards/ml-llm.md | Tree models on tabular features, over-parameterization debate, order-book and RL references, LLM look-ahead, beta not alpha, safe uses |
| Paper validation | cards/paper-validation.md | t ~= SR * sqrt(years), six-step shadow-backtest protocol, heartbeat, kill switch, clocks, phase 4 exit check, owner sign-off |
| Roadmap | cards/roadmap.md | Five build phases with exit checks, delivery decisions, top-ten reading order |
| Reading list | cards/reading-list.md | Eleven open-access books, non-open references, reading order |
