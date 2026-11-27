# Machine learning and LLM research

Each line: item ID [locator] text, verbatim from sources/<ID>.md.

## Machine learning

S1-R4 [§Summary L12] Machine learning helps combine signals; tree models on tabular features remain the benchmark; claims for very large models are contested.
S1-R25 [§Machine learning L147] Machine learning adds modest, real value in combining many weak signals, and far less in finding new ones from price history alone; the evidence favors tree ensembles and small neural networks on tabular features, evaluated with strict time ordering.
S1-R26 [§Machine learning table L151] Gu, Kelly and Xiu (2020), Review of Financial Studies: trees and neural networks beat linear models at predicting stock returns by capturing interactions; all methods lean on momentum, liquidity and volatility signals; use: the benchmark study; start with gradient-boosted trees.
S1-D36 [§Machine learning table L152] Kelly and Xiu (2023), "Financial Machine Learning" (https://papers.ssrn.com/abstract=4501707): 159-page survey of return prediction, risk models and portfolio choice with ML; read after the foundations.
S1-D37 [§Machine learning table L153] Kelly, Malamud and Zhou (2024), Journal of Finance: argues heavily over-parameterized models improve market-timing.
S1-R27 [§Machine learning table L154] Nagel (2025): the over-parameterized result is an illusion, the model behaves like a volatility-timed momentum rule; use: check what simple rule your complex model has rediscovered.
S1-D38 [§Machine learning table L155] Zhang, Zohren and Roberts (2019), DeepLOB: CNN plus LSTM predicts short-horizon moves from the order book and transfers to unseen stocks; reference architecture for order-book data.
S1-D39 [§Machine learning table L156] Lim, Zohren and Roberts (2019), Journal of Financial Data Science 1(4): networks trained directly on Sharpe ratio learn trend and sizing together; a natural ML upgrade to a trend system.
S1-D40 [§Machine learning table L157] Hambly, Xu and Yang (2023), Mathematical Finance: survey of reinforcement learning for execution, market making, portfolio choice and hedging; read before attempting RL; execution is its strongest use case.
S1-D41 [§Machine learning table L158] Yang et al. (2020), Qlib: open platform for the ML research loop on equities; reusable design for datasets, models and evaluation.
S1-C15 [§Machine learning L160] A model explaining well under 1% of monthly return variance can still be valuable, and a model that explains much more is usually leaking future data.
S1-R28 [§Machine learning L160] Treat a surprisingly good ML backtest as a bug report first.

## LLMs and foundation models

S1-X1 [§Summary L13] LLM trading agents have not shown alpha under look-ahead-free testing as of November 2026; their defensible uses are text features and research automation.
S1-X16 [§Cutting edge L164] The newest work is strongest as a warning about evaluation: LLMs can read news usefully, but autonomous LLM trading agents and general time-series foundation models have not shown alpha under clean testing.
S1-D42 [§Cutting edge L164] The recurring flaw in LLM trading evaluation is look-ahead, since a model trained on text from the test period already knows what happened.
S1-D43 [§Cutting edge table L168] Lopez-Lira and Tang (2023, revised 2025): ChatGPT scores of news headlines predict next-day stock returns, more for small stocks and bad news; strategy returns fall as LLM adoption rises.
S1-D44 [§Cutting edge table L169] Glasserman and Lin (2023): backtests of LLM sentiment are biased when training and test periods overlap; they test by stripping company identifiers from the text.
S1-D45 [§Cutting edge table L170] Xiao et al. (2024), TradingAgents: multi-agent framework with analyst, bull and bear researcher, trader and risk roles; reports gains over baselines in its own backtests.
S1-D46 [§Cutting edge table L171] "Agentic Trading: When LLM Agents Meet Financial Markets" (2026): survey treating look-ahead and timestamp leakage as the field's central methodological risk.
S1-D47 [§Cutting edge table L172] Look-Ahead-Bench (2026): proposes a standard benchmark for measuring look-ahead bias in point-in-time financial LLMs.
S1-D48 [§Cutting edge table L173] "Can Blindfolded LLMs Still Trade?" (2026): anonymizes tickers and dates to test whether agent signals survive without memorized associations.
S1-C16 [§Cutting edge table L174] Wang (November 2026), "LLM Trading Agents Earn Beta, Not Alpha": 91 runs of six models over three US market regimes; market and style exposure explained a median 78% of returns, no alpha was significant, and picks did no better than random same-sector stocks.
S2-C13 [§3 table row 8, l.63] Wang (2026), "LLM Trading Agents Earn Beta, Not Alpha", arXiv:2611.19530: in 91 runs of six models, market and style exposure explained a median 78% of returns and no alpha was significant; same-model runs differing only in random seed ended 5.2 points apart on average.
S2-C38 [§8 Methodology row 2, l.179] Wang (2026), LLM Trading Agents Earn Beta, Not Alpha: https://arxiv.org/abs/2611.19530; OPENED.
S1-D49 [§Cutting edge table L175] Li et al. (2025), R&D-Agent-Quant: LLM agents that propose and test factors and models inside a fixed research pipeline.
S1-D50 [§Cutting edge table L176] Rahimikia et al. (2025): off-the-shelf pretrained time-series foundation models do poorly on return forecasting, zero-shot or fine-tuned; models pretrained from scratch on financial data do much better.
S1-D51 [§Cutting edge table L177] Noguer i Alonso and Pereira Franklin (2026): benchmarks TimesFM, Moirai, Chronos and others on five US stocks; beating a zero-return forecast happens in a minority of cases.

## How to use them

S1-R29 [§Cutting edge L179] Use an LLM as a feature extractor over timestamped text, or as a research assistant that writes and tests code, with a deterministic engine doing all evaluation.
S1-X7 [§Cutting edge L179] Test any LLM signal only on dates after the model's training cutoff.
S1-R30 [§Cutting edge L179] Report every result as factor exposure plus alpha, across several random seeds.
S1-C17 [§Cutting edge L179] Same-model runs differing only by seed ended 5.2 points apart on average.
