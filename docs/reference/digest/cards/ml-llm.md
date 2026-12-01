# Machine learning and LLMs

What ML and LLMs can and cannot do, and how to test them. Each line: item ID, locator, verbatim item text from `sources/`.

## Machine learning

- S1-R34 (§Machine learning L147): Machine learning adds modest, real value in combining many weak signals, and far less in finding new ones from price history alone; the evidence favors tree ensembles and small neural networks on tabular features, evaluated with strict time ordering.
- S1-R35 (§Machine learning table L151): Gu, Kelly and Xiu (2020), Review of Financial Studies (https://www.nber.org/papers/w25398): trees and neural networks beat linear models at predicting stock returns by capturing interactions; all methods lean on momentum, liquidity and volatility signals; use: the benchmark study; start with gradient-boosted trees.
- S1-C18 (§Machine learning table L152): Kelly and Xiu (2023), "Financial Machine Learning" (https://papers.ssrn.com/abstract=4501707): 159-page survey of return prediction, risk models and portfolio choice with ML; use: the single best open overview, read after the foundations.
- S1-D23 (§Machine learning table L153): Kelly, Malamud and Zhou (2024), Journal of Finance (https://www.nber.org/papers/w30217): argues heavily over-parameterized models improve market-timing; use: the case for large models.
- S1-D24 (§Machine learning table L155): Zhang, Zohren and Roberts (2019), DeepLOB (https://arxiv.org/abs/1808.03668): CNN plus LSTM predicts short-horizon moves from the order book and transfers to unseen stocks; use: reference architecture for order-book data.
- S1-R37 (§Machine learning table L157): Hambly, Xu and Yang (2023), Mathematical Finance (https://arxiv.org/abs/2112.04553): survey of reinforcement learning for execution, market making, portfolio choice and hedging; use: read before attempting RL; execution is its strongest use case.
- S1-D26 (§Machine learning table L158): Yang et al. (2020), Qlib (https://arxiv.org/abs/2009.11189): open platform for the ML research loop on equities; use: reusable design for datasets, models and evaluation.

## LLMs, agents and foundation models

- S1-X06 (§LLMs L164): The newest work is strongest as a warning about evaluation: LLMs can read news usefully, but autonomous LLM trading agents and general time-series foundation models have not shown alpha under clean testing; the recurring flaw is look-ahead, since a model trained on text from the test period already knows what happened.
- S1-D27 (§LLMs table L168): Lopez-Lira and Tang (2023, revised 2025) (https://arxiv.org/abs/2304.07619): ChatGPT scores of news headlines predict next-day stock returns, more for small stocks and bad news; strategy returns fall as LLM adoption rises.
- S1-R39 (§LLMs table L169): Glasserman and Lin (2023) (https://datascience.columbia.edu/wp-content/uploads/2024/01/P021_FB_PosterSession_Fall2023.pdf): backtests of LLM sentiment are biased when training and test periods overlap; they test by stripping company identifiers from the text.
- S1-D28 (§LLMs table L170): Xiao et al. (2024), TradingAgents (https://arxiv.org/abs/2412.20138): multi-agent framework with analyst, bull and bear researcher, trader and risk roles; reports gains over baselines in its own backtests.
- S1-D29 (§LLMs table L171): "Agentic Trading: When LLM Agents Meet Financial Markets" (2026) (https://arxiv.org/html/2605.19337v1): survey of the agent literature; treats look-ahead and timestamp leakage as the field's central methodological risk.
- S1-D30 (§LLMs table L172): Look-Ahead-Bench (2026) (https://arxiv.org/pdf/2601.13770): proposes a standard benchmark for measuring look-ahead bias in point-in-time financial LLMs.
- S1-D31 (§LLMs table L173): "Can Blindfolded LLMs Still Trade?" (2026) (https://arxiv.org/html/2603.17692v1): anonymizes tickers and dates to test whether agent signals survive without memorized associations.
- S1-C20 (§LLMs table L174): Wang (November 2026), "LLM Trading Agents Earn Beta, Not Alpha" (https://arxiv.org/abs/2611.19530): 91 runs of six models over three US market regimes; market and style exposure explained a median 78% of returns, no alpha was significant, and picks did no better than random same-sector stocks.
- S2-C17 (§3 table row Wang (2026), l.63): In 91 runs of six models, market and style exposure explained a median 78% of returns and no alpha was significant. Source: arXiv:2611.19530.
- S2-C18 (§3 table row Wang (2026), l.63): Same-model runs differing only in random seed ended 5.2 points apart on average.
- S1-D32 (§LLMs table L175): Li et al. (2025), R&D-Agent-Quant (https://arxiv.org/abs/2505.15155): LLM agents that propose and test factors and models inside a fixed research pipeline.
- S1-D33 (§LLMs table L176): Rahimikia et al. (2025), "Re(Visiting) Time Series Foundation Models in Finance" (https://arxiv.org/abs/2511.18578): off-the-shelf pretrained models do poorly on return forecasting, zero-shot or fine-tuned; models pretrained from scratch on financial data do much better.
- S1-C21 (§LLMs table L177): Noguer i Alonso and Pereira Franklin (2026) (https://arxiv.org/abs/2606.27100): benchmarks TimesFM, Moirai, Chronos and others on five US stocks; beating a zero-return forecast happens in a minority of cases.

## Practical rules

- S1-R40 (§LLMs L179): Use an LLM as a feature extractor over timestamped text, or as a research assistant that writes and tests code, with a deterministic engine doing all evaluation.
- S1-X07 (§LLMs L179): Test any LLM signal only on dates after the model's training cutoff.
- S1-C22 (§LLMs L179): Report every result as factor exposure plus alpha, across several random seeds, because the benchmark above found same-model runs differing only by seed ended 5.2 points apart on average.
- S1-X16 (§Roadmap L347): Only after phase 5's research discipline is in place, add ML signal combination or LLM text features, tested on post-cutoff dates.

## Sources

- S2-I28 (§8 Methodology table, l.179): Wang (2026), LLM Trading Agents Earn Beta, Not Alpha: https://arxiv.org/abs/2611.19530 (OPENED).
