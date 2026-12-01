# Quick reference

| Topic | Card | Contains |
| --- | --- | --- |
| Owner decisions and scope | cards/owner-scope.md | Fixed owner decisions (Rust, own engine, Alpaca paper, SQLite, TSMOM, phased delivery), what the team decides, owner-only steps, confidence labels, things to verify |
| First strategy | cards/strategy-tsmom.md | Time-series momentum signal, EWMA ex ante volatility (60-day center of mass, 261), 40% vol target, critiques, ETF adaptation, AQR replication data |
| Foundations and strategy families | cards/strategy-families.md | Summary claims, market efficiency and factor models, the seven strategy-family rows |
| Costs and execution | cards/costs-execution.md | Cost model (half spread + fees + square-root impact), microstructure papers, engine cost divergence (3.71%) |
| Portfolio and risk | cards/portfolio-risk.md | Markowitz, Kelly, shrinkage, equal weight, HRP, Boyd convex optimization, the four risk controls, risk gate placement, expected shortfall |
| Volatility and options | cards/volatility-options.md | GARCH, realized volatility, HAR, rough volatility, option pricing models, variance risk premium |
| Backtest methodology | cards/backtest-methodology.md | Trust conditions, data snooping, t near 3, Deflated Sharpe Ratio, PBO, post-publication decay, t = SR * sqrt(years) |
| Machine learning and LLMs | cards/ml-llm.md | ML evidence, LLM look-ahead, beta-not-alpha findings, LLM testing rules |
| Reading list | cards/reading.md | Ten-item reading list, eleven open books, source access notes |
| Architecture | cards/architecture.md | Event-driven parity, six components, `trader/` crate layout, Clock trait, decimals, single-threaded core |
| Engine choice | cards/rust-engine.md | Rust-only runtime, adopt vs thin engine, Nautilus, Barter, hftbacktest, other frameworks, offline Python |
| Rust crates | cards/rust-crates.md | Crates by role (tokio, polars, sqlx, rust_decimal, clarabel, apca, ort, ...) with licenses and links |
| Data and market data | cards/data-storage.md | Never-overwrite data rule, Parquet store, ledger database, Alpaca data plans (IEX vs SIP, since 2016, rate limits) |
| Alpaca paper venue | cards/alpaca-paper.md | Paper fill simulation, partial fills, what is not simulated, endpoints, `client_order_id`, `trade_updates`, auth headers, IBKR paper |
| Paper validation | cards/paper-validation.md | What paper validates, six-step daily protocol, failure drills, heartbeat, kill switch, credentials |
| Roadmap | cards/roadmap.md | Five phases with exit checks, delivery and task-grain rules |
