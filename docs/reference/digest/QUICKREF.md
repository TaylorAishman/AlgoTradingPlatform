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
| Research: Trend following and time-series momentum | cards/research-trend.md | Key items and the full item list of S5, S20, S48, S77, S111, S115, S126, S127, S130, S131, S132, S142 |
| Research: Cross-sectional momentum, value, carry, low risk and factor timing | cards/research-factors.md | Key items and the full item list of S19, S25, S49, S75, S76, S96, S110, S118, S134 |
| Research: Backtest overfitting, multiple testing and replication | cards/research-backtest-stats.md | Key items and the full item list of S3, S10, S30, S60, S61, S119, S124 |
| Research: Anomalies, their costs and post-publication decay | cards/research-anomalies.md | Key items and the full item list of S18, S43, S104 |
| Research: Return and equity-premium prediction with ML | cards/research-return-prediction.md | Key items and the full item list of S6, S37, S47, S50, S94, S109, S125 |
| Research: Volatility estimation, forecasting, targeting and variance premia | cards/research-volatility.md | Key items and the full item list of S14, S44, S74, S82, S122, S136, S137, S138, S139 |
| Research: Portfolio construction and optimisation | cards/research-portfolio.md | Key items and the full item list of S13, S22, S36, S46, S69, S78, S85 |
| Research: Price impact and optimal execution | cards/research-impact-execution.md | Key items and the full item list of S11, S45, S59, S83, S84, S114, S123, S129 |
| Research: Limit order books, market making and market simulators | cards/research-lob-mm.md | Key items and the full item list of S4, S31, S40, S55, S57, S58, S62, S64, S68, S72, S73, S133 |
| Research: Statistical arbitrage, liquidity crises and operational failures | cards/research-statarb-crises.md | Key items and the full item list of S38, S67, S86, S108, S113, S140 |
| Research: Time-series forecasting and foundation models | cards/research-ts-foundation.md | Key items and the full item list of S7, S27, S95, S105, S117 |
| Research: LLM trading agents, sentiment and look-ahead in LLMs | cards/research-llm.md | Key items and the full item list of S9, S15, S23, S24, S51, S52, S53, S65, S66, S99, S100, S128 |
| Research: Reinforcement learning applied to trading and portfolios | cards/research-rl-finance.md | Key items and the full item list of S8, S29, S41, S54, S101, S107, S121 |
| Research: Continuous-time RL and HJB methods | cards/research-rl-continuous.md | Key items and the full item list of S21, S79, S87, S93, S98, S103 |
| Research: Model-based and offline RL, world models | cards/research-rl-general.md | Key items and the full item list of S28, S42, S70, S71, S81, S89, S90, S91, S112, S116, S141 |
| Research: Physics-informed and physics-structured neural networks | cards/research-pinn.md | Key items and the full item list of S12, S16, S17, S26, S33, S35, S56, S63, S80, S88, S120 |
| Research: Option pricing, hedging and calibration with ML and simulation | cards/research-options-hedging.md | Key items and the full item list of S32, S34, S39, S92, S97, S106, S135 |
| Research: Reference index of the paper collection | cards/research-reference-index.md | Key items and the full item list of S102 |
| Research: Formulaic alphas, alpha mining and strategy catalogues | cards/research-alpha-mining.md | Key items and the full item list of S149, S150, S151, S153, S159 |
| Research: LLM trading agents: tools, workflows and honest evaluation | cards/research-llm-agents-eval.md | Key items and the full item list of S152, S154, S155, S156, S157 |
| Research: News, social-media and filing text as return signals | cards/research-text-signals.md | Key items and the full item list of S145, S165, S167 |
| Research: Commodity, currency, profitability and factor momentum; FOMC drift | cards/research-factors-2.md | Key items and the full item list of S158, S161, S162, S163, S166 |
| Research: Pairs trading, mean reversion exits and evaporating liquidity | cards/research-statarb-2.md | Key items and the full item list of S144, S148, S164, S169 |
| Research: Changepoints, technical patterns, intraday momentum, online portfolios and risk parity | cards/research-signals-portfolio.md | Key items and the full item list of S143, S146, S147, S160, S168 |
