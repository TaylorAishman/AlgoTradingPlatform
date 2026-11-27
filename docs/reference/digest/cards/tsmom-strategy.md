# Time-series momentum: the first strategy

Each line: item ID [locator] text, verbatim from sources/<ID>.md.
Open conflicts: K03 (universe), K06 (return definition), K07 (EWMA formula not given).

## Owner decision

S2-R03 [§1 table row First strategy, l.25] First strategy: time-series momentum on a wide set of instruments.
S2-X07 [§2 bullets, l.48] The original studies use futures and forwards, long and short; an ETF implementation is an adaptation, not a replication.

## Definition and method

S2-D04 [§2 table row 1, l.37] Time-series momentum (Moskowitz, Ooi and Pedersen (2012), "Time Series Momentum", Journal of Financial Economics 104(2)): an instrument's own past 12-month excess return predicts its next-month return; positions go long on a positive trend and short on a negative one, and are scaled by ex ante volatility.
S2-C02 [§2 table row 1, l.37] Moskowitz, Ooi and Pedersen (2012): An instrument's own past 12-month excess return predicts its next-month return across 58 liquid futures and forwards.
S1-C4 [§Seminal strategy families table L51] Trend (time-series momentum), Moskowitz, Ooi and Pedersen (2012), Journal of Financial Economics: across 58 liquid futures and forwards, an instrument's own past 12-month return predicts its next return; the effect partly reverses at longer horizons.
S2-D05 [§2 table row 2, l.38] Ex ante volatility (Moskowitz, Ooi and Pedersen 2012): an exponentially weighted average of squared daily returns with a 60-day center of mass, annualized with 261.
S2-C03 [§2 table row 2, l.38] Ex ante volatility center of mass = 60 days (of squared daily returns).
S2-C04 [§2 table row 2, l.38] Ex ante volatility annualization factor = 261.
S2-C05 [§2 table row 2, l.38] Position size targets 40% annualized volatility per instrument; the authors say the choice of 40% does not matter for most reported statistics.

## Supporting evidence

S2-C06 [§2 table row 3, l.39] Hurst, Ooi and Pedersen (2017), "A Century of Evidence on Trend-Following Investing", Journal of Portfolio Management 44(1): an equal-weighted blend of 1-month, 3-month and 12-month time-series momentum across 67 markets in four asset classes, 1880 to 2016, performed well in eight of the ten largest drawdowns of a 60/40 stock and bond portfolio.
S2-C07 [§2 table row 4, l.40] Lemperiere, Deremble, Seager, Potters and Bouchaud (2014), "Two Centuries of Trend Following", arXiv:1404.3274: trend excess returns have a t-statistic near 5 since 1960 and near 10 since 1800 across commodities, currencies, stock indices and bonds; long trends show no statistical degradation in the recent period; shorter trends have weakened.
S2-C08 [§2 table row 8, l.44] Faber (2007, updated 2013), "A Quantitative Approach to Tactical Asset Allocation": long-or-cash trend rule, hold each of five asset classes only above its 10-month moving average; about three to four round trips a year; shows the idea working with ETFs-style asset-class exposures instead of futures.
S1-R3 [§Summary L10] Trend following and a handful of cross-sectional factors are the best-evidenced starting strategies and the easiest to paper trade honestly.
S1-R10 [§Seminal strategy families L47] Trend following and cross-sectional factors are the best first targets for a self-hosted system because they run on daily bars, trade liquid instruments, and their paper-trading fills are believable.

## Critiques: volatility scaling vs trend

S2-D06 [§2 table row 5, l.41] Kim, Tse and Wald (2016), "Time Series Momentum and Volatility Scaling", Journal of Financial Markets 30: the Moskowitz results are largely driven by volatility scaling; without it, time-series momentum and buy-and-hold have similar cumulative returns and alphas that do not differ significantly.
S2-D07 [§2 table row 6, l.42] Huang, Li, Wang and Zhou (2020), "Time Series Momentum: Is It There?", Journal of Financial Economics 135(3): asset-by-asset regressions show little evidence of predictability in or out of sample; the strategy is profitable but performs about the same as one based on the historical mean return that needs no predictability.
S2-R07 [§2 bullets, l.49] Two critiques attribute most of the measured advantage to volatility scaling, not to the trend signal; a volatility-scaled buy-and-hold comparison is the test that separates the two.
S2-D08 [§2 table row 7, l.43] Volatility-managed portfolios (Moreira and Muir (2017), Journal of Finance 72(4)): scaling exposure down when recent variance is high raises Sharpe ratios.
S1-D9 [§Seminal strategy families table L57] Volatility management, Moreira and Muir (2017), "Volatility-Managed Portfolios", Journal of Finance 72(4): scaling exposure down when recent variance is high raises Sharpe ratios.

## Replication data and references

S2-C09 [§2 bullets, l.50] AQR publishes the original paper's factor returns, monthly from January 1985 to December 2009, as a replication target.
S1-C6 [§Seminal strategy families L59] AQR publishes the original time-series momentum factor data (https://www.aqr.com/Insights/Datasets/Time-Series-Momentum-Original-Paper-Data), monthly from January 1985 to December 2009, as a replication target.
S2-C29 [§8 Strategy row 1, l.165] Moskowitz, Ooi, Pedersen (2012), Time Series Momentum: https://papers.ssrn.com/abstract=2089463; LISTING.
S2-C30 [§8 Strategy row 2, l.166] Hurst, Ooi, Pedersen (2017), A Century of Evidence on Trend-Following Investing: https://papers.ssrn.com/sol3/papers.cfm?abstract_id=2993026; LISTING.
S2-C31 [§8 Strategy row 3, l.167] Lemperiere et al. (2014), Two Centuries of Trend Following: https://arxiv.org/abs/1404.3274; LISTING.
S2-C32 [§8 Strategy row 4, l.168] Kim, Tse, Wald (2016), Time Series Momentum and Volatility Scaling: https://doi.org/10.1016/j.finmar.2016.05.003; LISTING.
S2-C33 [§8 Strategy row 5, l.169] Huang, Li, Wang, Zhou (2020), Time Series Momentum: Is It There?: https://ink.library.smu.edu.sg/lkcsb_research/6521; LISTING.
S2-C34 [§8 Strategy row 6, l.170] Faber (2007, updated 2013), A Quantitative Approach to Tactical Asset Allocation: https://papers.ssrn.com/abstract=962461; LISTING.
S2-C35 [§8 Strategy row 7, l.171] Moreira, Muir (2017), Volatility-Managed Portfolios: Journal of Finance 72(4); MEMORY.
S2-C36 [§8 Strategy row 8, l.172] AQR time-series momentum factor data, 1985 to 2009: https://www.aqr.com/Insights/Datasets/Time-Series-Momentum-Original-Paper-Data; LISTING.

## Roadmap phase

S1-R65 [§Build roadmap L344] Phase 2 First strategy: time-series momentum on a small set of liquid ETFs with a spread-plus-fees cost model in an event-driven backtest; read Moskowitz, Ooi and Pedersen (2012) and Boyd et al. (2017); exit check: results agree with a second engine once costs are switched on.
