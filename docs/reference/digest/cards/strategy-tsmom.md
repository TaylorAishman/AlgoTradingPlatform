# First strategy: time-series momentum

The signal, volatility scaling, critiques and replication targets for the first strategy. Each line: item ID, locator, verbatim item text from `sources/`.

## Signal and sizing

- S2-F01 (§2 table row Moskowitz, Ooi and Pedersen (2012), l.37): Time-series momentum signal: an instrument's own past 12-month excess return predicts its next-month return; positions go long on a positive trend and short on a negative one, and are scaled by ex ante volatility. Sample: 58 liquid futures and forwards. Source: Moskowitz, Ooi and Pedersen (2012), "Time Series Momentum", Journal of Financial Economics 104(2).
- S2-F02 (§2 table row "Same paper, method detail", l.38): Ex ante volatility is an exponentially weighted average of squared daily returns with a 60-day center of mass, annualized with 261.
- S2-C01 (§2 table row "Same paper, method detail", l.38): Ex ante volatility EWMA center of mass = 60 days (Moskowitz, Ooi and Pedersen 2012).
- S2-C02 (§2 table row "Same paper, method detail", l.38): Ex ante volatility annualization factor = 261 (Moskowitz, Ooi and Pedersen 2012).
- S2-C03 (§2 table row "Same paper, method detail", l.38): Position size targets 40% annualized volatility per instrument; the authors say the choice of 40% does not matter for most reported statistics.
- S2-F03 (§2 table row Hurst, Ooi and Pedersen (2017), l.39): An equal-weighted blend of 1-month, 3-month and 12-month time-series momentum across 67 markets in four asset classes, 1880 to 2016. Source: Hurst, Ooi and Pedersen (2017), "A Century of Evidence on Trend-Following Investing", Journal of Portfolio Management 44(1).
- S2-C04 (§2 table row Hurst, Ooi and Pedersen (2017), l.39): The blend performed well in eight of the ten largest drawdowns of a 60/40 stock and bond portfolio.
- S1-C06 (§Strategy families table L51): Trend (time-series momentum), Moskowitz, Ooi and Pedersen (2012), Journal of Financial Economics (https://papers.ssrn.com/abstract=2089463): across 58 liquid futures and forwards, an instrument's own past 12-month return predicts its next return; the effect partly reverses at longer horizons.
- S1-C04 (§Foundations table L38): Jegadeesh and Titman (1993), Journal of Finance 48(1): past 3 to 12 month winners keep beating losers; use: the first anomaly worth replicating end to end.

## Evidence and critiques

- S2-C05 (§2 table row Lemperiere et al. (2014), l.40): Trend excess returns have a t-statistic near 5 since 1960 and near 10 since 1800 across commodities, currencies, stock indices and bonds. Source: arXiv:1404.3274.
- S2-C06 (§2 table row Lemperiere et al. (2014), l.40): Long trends show no statistical degradation in the recent period; shorter trends have weakened.
- S2-C07 (§2 table row Kim, Tse and Wald (2016), l.41): The Moskowitz results are largely driven by volatility scaling; without it, time-series momentum and buy-and-hold have similar cumulative returns and alphas that do not differ significantly. Source: Journal of Financial Markets 30.
- S2-C08 (§2 table row Huang, Li, Wang and Zhou (2020), l.42): Asset-by-asset regressions show little evidence of predictability in or out of sample; the strategy is profitable but performs about the same as one based on the historical mean return that needs no predictability. Source: Journal of Financial Economics 135(3).
- S2-R10 (§2 bullet 2, l.49): Two critiques attribute most of the measured advantage to volatility scaling, not to the trend signal; a volatility-scaled buy-and-hold comparison is the test that separates the two.
- S2-C09 (§2 table row Moreira and Muir (2017), l.43): Scaling exposure down when recent variance is high raises Sharpe ratios. Source: "Volatility-Managed Portfolios", Journal of Finance 72(4).
- S1-R12 (§Strategy families table L57): Volatility management, Moreira and Muir (2017), "Volatility-Managed Portfolios", Journal of Finance 72(4): scaling exposure down when recent variance is high raises Sharpe ratios.
- S1-R36 (§Machine learning table L154): Nagel (2025) (https://bfi.uchicago.edu/wp-content/uploads/2025/08/BFI_WP_2025-104.pdf): rebuttal: that result (Kelly, Malamud and Zhou 2024) is an illusion; the model behaves like a volatility-timed momentum rule; use: check what simple rule your complex model has rediscovered.
- S1-D25 (§Machine learning table L156): Lim, Zohren and Roberts (2019), "Enhancing Time-Series Momentum Strategies Using Deep Neural Networks", Journal of Financial Data Science 1(4): networks trained directly on Sharpe ratio learn trend and sizing together; use: a natural ML upgrade to a trend system.

## Long-or-cash variant and ETF adaptation

- S2-F04 (§2 table row Faber (2007, updated 2013), l.44): Long-or-cash trend rule: hold each of five asset classes only above its 10-month moving average.
- S2-C10 (§2 table row Faber (2007, updated 2013), l.44): The Faber rule makes about three to four round trips a year.
- S2-C29 (§2 table row Faber (2007, updated 2013), l.44): The Faber rule "Shows the idea working with ETFs-style asset-class exposures instead of futures."
- S2-X04 (§2 bullet 1, l.48): The original studies use futures and forwards, long and short; an ETF implementation is an adaptation, not a replication.

## Replication targets

- S2-I01 (§2 bullet 3, l.50): AQR publishes the original paper's factor returns, monthly from January 1985 to December 2009, as a replication target.
- S1-C08 (§Strategy families L59): AQR publishes the original time-series momentum factor data (https://www.aqr.com/Insights/Datasets/Time-Series-Momentum-Original-Paper-Data), monthly from January 1985 to December 2009, which gives you a target to replicate.
- S1-I01 (§Foundations L43): Free factor returns for these models are in the Kenneth French data library: https://mba.tuck.dartmouth.edu/pages/faculty/ken.french/data_library.html
- S1-R10 (§Foundations L43): Matching the Kenneth French momentum series from raw prices is a good first test of a data pipeline.

## Sources

- S2-I19 (§8 Strategy table, l.165): Moskowitz, Ooi, Pedersen (2012), Time Series Momentum: https://papers.ssrn.com/abstract=2089463 (LISTING).
- S2-I20 (§8 Strategy table, l.166): Hurst, Ooi, Pedersen (2017), A Century of Evidence on Trend-Following Investing: https://papers.ssrn.com/sol3/papers.cfm?abstract_id=2993026 (LISTING).
- S2-I21 (§8 Strategy table, l.167): Lemperiere et al. (2014), Two Centuries of Trend Following: https://arxiv.org/abs/1404.3274 (LISTING).
- S2-I22 (§8 Strategy table, l.168): Kim, Tse, Wald (2016), Time Series Momentum and Volatility Scaling: https://doi.org/10.1016/j.finmar.2016.05.003 (LISTING).
- S2-I23 (§8 Strategy table, l.169): Huang, Li, Wang, Zhou (2020), Time Series Momentum: Is It There?: https://ink.library.smu.edu.sg/lkcsb_research/6521 (LISTING).
- S2-I24 (§8 Strategy table, l.170): Faber (2007, updated 2013), A Quantitative Approach to Tactical Asset Allocation: https://papers.ssrn.com/abstract=962461 (LISTING).
- S2-I25 (§8 Strategy table, l.171): Moreira, Muir (2017), Volatility-Managed Portfolios: Journal of Finance 72(4) (MEMORY).
- S2-I26 (§8 Strategy table, l.172): AQR time-series momentum factor data, 1985 to 2009: https://www.aqr.com/Insights/Datasets/Time-Series-Momentum-Original-Paper-Data (LISTING).
