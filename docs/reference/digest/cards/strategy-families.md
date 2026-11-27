# Foundations and seminal strategy families

Each line: item ID [locator] text, verbatim from sources/<ID>.md.
Open conflict: K04 (six families vs seven table rows).

## Foundations

S1-D1 [§Foundations table L35] Fama (1970), "Efficient Capital Markets", Journal of Finance 25(2): defines weak, semi-strong and strong efficiency; use: the null hypothesis every signal has to beat.
S1-D2 [§Foundations table L36] Grossman and Stiglitz (1980), American Economic Review 70(3): perfect efficiency is impossible when information costs money; use: explains why edges exist and why they are small.
S1-D3 [§Foundations table L37] Fama and French (1993), Journal of Financial Economics 33(1): three-factor model: market, size, value; use: baseline regression for return attribution.
S1-C3 [§Foundations table L38] Jegadeesh and Titman (1993), Journal of Finance 48(1): past 3 to 12 month winners keep beating losers; use: the first anomaly worth replicating end to end.
S1-D4 [§Foundations table L39] Carhart (1997), Journal of Finance 52(1): adds momentum as a fourth factor; use: standard four-factor attribution.
S1-R7 [§Foundations table L40] Lo (2004), "The Adaptive Markets Hypothesis", Journal of Portfolio Management 30(5): edges appear, get crowded and decay as traders adapt; use: monitor live decay, not just backtests.
S1-R8 [§Foundations table L41] Cont (2001), "Empirical properties of asset returns: stylized facts", Quantitative Finance 1(2): fat tails, volatility clustering, near-zero linear autocorrelation; use: sanity checks for any simulator or risk model.
S1-R9 [§Foundations L43] Free factor returns are in the Kenneth French data library (https://mba.tuck.dartmouth.edu/pages/faculty/ken.french/data_library.html); matching its momentum series from raw prices is a good first test of a data pipeline.

## Strategy families

S1-D71 [§Seminal strategy families L47] Six families account for most published systematic returns, and each has one paper that defines it.
S1-R10 [§Seminal strategy families L47] Trend following and cross-sectional factors are the best first targets for a self-hosted system because they run on daily bars, trade liquid instruments, and their paper-trading fills are believable.
S1-C4 [§Seminal strategy families table L51] Trend (time-series momentum), Moskowitz, Ooi and Pedersen (2012), Journal of Financial Economics: across 58 liquid futures and forwards, an instrument's own past 12-month return predicts its next return; the effect partly reverses at longer horizons.
S1-D5 [§Seminal strategy families table L52] Value and cross-sectional momentum, Asness, Moskowitz and Pedersen (2013), "Value and Momentum Everywhere", Journal of Finance 68(3): both premia show up across asset classes and are negatively correlated with each other, so they combine well.
S1-D6 [§Seminal strategy families table L53] Carry, Koijen, Moskowitz, Pedersen and Vrugt (2018), "Carry", Journal of Financial Economics 127(2): carry predicts returns in equities, bonds, currencies and commodities.
S1-D7 [§Seminal strategy families table L54] Pairs trading, Gatev, Goetzmann and Rouwenhorst (2006), Review of Financial Studies 19(3): distance-matched pairs earned excess returns, shrinking over the sample.
S1-C5 [§Seminal strategy families table L55] Statistical arbitrage, Avellaneda and Lee (2010), Quantitative Finance: mean reversion of residuals after removing PCA or sector-ETF factors; PCA strategies averaged a Sharpe ratio of 1.44 after costs over 1997 to 2007.
S1-D8 [§Seminal strategy families table L56] Low risk, Frazzini and Pedersen (2014), "Betting Against Beta", Journal of Financial Economics 111(1): leveraged low-beta assets beat high-beta assets on a risk-adjusted basis.
S1-D9 [§Seminal strategy families table L57] Volatility management, Moreira and Muir (2017), "Volatility-Managed Portfolios", Journal of Finance 72(4): scaling exposure down when recent variance is high raises Sharpe ratios.
S1-C6 [§Seminal strategy families L59] AQR publishes the original time-series momentum factor data (https://www.aqr.com/Insights/Datasets/Time-Series-Momentum-Original-Paper-Data), monthly from January 1985 to December 2009, as a replication target.
S1-X2 [§Seminal strategy families L61] Published Sharpe ratios are ceilings, not forecasts.
S1-C7 [§Seminal strategy families L61] A Stanford student replication of Avellaneda and Lee got a Sharpe ratio of 0.54 on its 2013 to 2016 out-of-sample period.
