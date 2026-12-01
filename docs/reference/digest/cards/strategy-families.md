# Foundations and strategy families

Market efficiency, factor models and the published strategy families. Each line: item ID, locator, verbatim item text from `sources/`.

## Summary claims

- S1-R01 (§Summary L7): The literature supports a specific build: a small number of well-documented strategies, an event-driven engine whose strategy code is identical in backtest and paper trading, and more effort on cost modeling and overfitting control than on signal discovery.
- S1-C02 (§Summary L9): Real edges are few, small and decay after publication; returns to published predictors fell 58% after publication in the largest study, so plan around half of any reported Sharpe ratio.
- S1-R02 (§Summary L10): Trend following and a handful of cross-sectional factors are the best-evidenced starting strategies and the easiest to paper trade honestly.
- S1-C03 (§Summary L11): Backtest error comes mostly from cost handling and data leakage; a 2026 study found open-source engines agree exactly without costs and diverge by up to 3.71% with them.
- S1-R03 (§Summary L12): Machine learning helps combine signals; tree models on tabular features remain the benchmark; claims for very large models are contested.
- S1-X01 (§Summary L13): LLM trading agents have not shown alpha under look-ahead-free testing as of November 2026; their defensible uses are text features and research automation.
- S1-R04 (§Summary L14): Paper trading tests the system, not the strategy; its pass condition is daily agreement with a shadow backtest.

## Foundations

- S1-D54 (§Foundations L31): Every strategy is a bet against some form of market efficiency, so the first reading is about what efficiency does and does not rule out.
- S1-D01 (§Foundations L31): Prices absorb most public information, but information is costly to gather, which leaves small, competed-for edges; factor models then tell you how much of a backtest's return is a known premium and how much is new.
- S1-D02 (§Foundations table L35): Fama (1970), "Efficient Capital Markets", Journal of Finance 25(2): defines weak, semi-strong and strong efficiency; use: the null hypothesis every signal has to beat.
- S1-D03 (§Foundations table L36): Grossman and Stiglitz (1980), American Economic Review 70(3): perfect efficiency is impossible when information costs money; use: explains why edges exist and why they are small.
- S1-R06 (§Foundations table L37): Fama and French (1993), Journal of Financial Economics 33(1): three-factor model (market, size, value); use: baseline regression for return attribution.
- S1-R07 (§Foundations table L39): Carhart (1997), Journal of Finance 52(1): adds momentum as a fourth factor; use: standard four-factor attribution.
- S1-R08 (§Foundations table L40): Lo (2004), "The Adaptive Markets Hypothesis", Journal of Portfolio Management 30(5): edges appear, get crowded and decay as traders adapt; use: reason to monitor live decay, not just backtests.
- S1-R09 (§Foundations table L41): Cont (2001), "Empirical properties of asset returns: stylized facts", Quantitative Finance 1(2): fat tails, volatility clustering, near-zero linear autocorrelation; use: sanity checks for any simulator or risk model.

## Strategy families

- S1-C05 (§Strategy families L47): Six families account for most published systematic returns, and each has one paper that defines it.
- S1-R11 (§Strategy families L47): Trend following and cross-sectional factors are the best first targets for a self-hosted system: they run on daily bars, trade liquid instruments, and their paper-trading fills are believable.
- S1-D04 (§Strategy families table L52): Value and cross-sectional momentum, Asness, Moskowitz and Pedersen (2013), "Value and Momentum Everywhere", Journal of Finance 68(3): both premia show up across asset classes and are negatively correlated with each other, so they combine well.
- S1-D05 (§Strategy families table L53): Carry, Koijen, Moskowitz, Pedersen and Vrugt (2018), "Carry", Journal of Financial Economics 127(2): carry predicts returns in equities, bonds, currencies and commodities.
- S1-D06 (§Strategy families table L54): Pairs trading, Gatev, Goetzmann and Rouwenhorst (2006), Review of Financial Studies 19(3): distance-matched pairs earned excess returns, shrinking over the sample.
- S1-C07 (§Strategy families table L55): Statistical arbitrage, Avellaneda and Lee (2010), Quantitative Finance (https://math.nyu.edu/~avellane/AvellanedaLeeStatArb071008.pdf): mean reversion of residuals after removing PCA or sector-ETF factors; PCA strategies averaged a Sharpe ratio of 1.44 after costs over 1997 to 2007.
- S1-D07 (§Strategy families table L56): Low risk, Frazzini and Pedersen (2014), "Betting Against Beta", Journal of Financial Economics 111(1): leveraged low-beta assets beat high-beta assets on a risk-adjusted basis.
- S1-C09 (§Strategy families L61): Published Sharpe ratios are ceilings, not forecasts; a Stanford student replication (https://web.stanford.edu/class/msande448/2017/Final/Reports/gr5.pdf) of Avellaneda and Lee got a Sharpe ratio of 0.54 on its 2013 to 2016 out-of-sample period.
