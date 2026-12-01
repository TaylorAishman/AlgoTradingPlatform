# Backtest methodology and overfitting control

Trust conditions, multiple-testing corrections and decay haircuts. Each line: item ID, locator, verbatim item text from `sources/`.

## Principle

- S1-R27 (§Backtesting L124): Most backtested edges are artifacts of search, and this literature gives the tools to tell which; read it before writing any strategy code, because the fixes are design decisions: a trial log, point-in-time data and a holdout you never touch.
- S1-R38 (§Machine learning L160): Treat a surprisingly good ML backtest as a bug report first.
- S1-C19 (§Machine learning L160): Signal-to-noise in returns is low enough that a model explaining well under 1% of monthly return variance can still be valuable, and a model that explains much more is usually leaking future data.

## Trust conditions

- S1-R30 (§Backtesting L139): Backtest trust condition: data is point-in-time, each record carries the time you could have known it, and delisted names are included.
- S1-X05 (§Backtesting L140): Backtest trust condition: signals at time t use data stamped before t, and orders fill at the next available price, not the signal bar's close.
- S1-R31 (§Backtesting L141): Backtest trust condition: costs are modeled per trade, including spread, fees and borrow.
- S1-R32 (§Backtesting L142): Backtest trust condition: every variant you run is logged, so trial counts feed the deflated Sharpe calculation.
- S1-R33 (§Backtesting L143): Backtest trust condition: parameters are chosen by walk-forward or purged cross-validation, and a final holdout period is used once.

## Multiple testing and overfitting

- S1-D22 (§Backtesting table L128): White (2000), "A Reality Check for Data Snooping", Econometrica 68(5): tests the best of many rules against chance; use: the original multiple-testing correction for trading rules.
- S1-C13 (§Backtesting table L129): Harvey, Liu and Zhu (2016), Review of Financial Studies (https://www.nber.org/papers/w20592): with hundreds of factors tried, most claimed findings are likely false; a new factor needs a t-statistic near 3, not 2; use: raise your own significance bar with every variant tested.
- S2-C15 (§3 table row Harvey, Liu and Zhu (2016), l.58): With hundreds of factors tried, most claimed findings are likely false; a new factor needs a t-statistic near 3, not 2. Source: Review of Financial Studies 29(1).
- S1-R28 (§Backtesting table L131): Bailey and Lopez de Prado (2014), Journal of Portfolio Management (https://papers.ssrn.com/abstract=2460551): the Deflated Sharpe Ratio corrects for number of trials and non-normal returns; use: report this instead of raw Sharpe.
- S2-D03 (§3 table row Bailey and Lopez de Prado (2014), l.59): Deflated Sharpe Ratio: corrects a Sharpe ratio for the number of trials and for non-normal returns.
- S1-R29 (§Backtesting table L132): Bailey, Borwein, Lopez de Prado and Zhu (2017), Journal of Computational Finance (https://escholarship.org/uc/item/4w1110bb): Probability of Backtest Overfitting via combinatorially symmetric cross-validation; use: run it over your parameter grid.
- S2-D04 (§3 table row Bailey, Borwein, Lopez de Prado and Zhu (2017), l.60): Probability of Backtest Overfitting: estimated by combinatorially symmetric cross-validation. Source: Journal of Computational Finance.
- S1-C15 (§Backtesting table L133): Jensen, Kelly and Pedersen (2023), Journal of Finance (https://research.cbs.dk/en/publications/is-there-a-replication-crisis-in-finance/): counterpoint: most of 153 factors replicate, cluster into 13 themes and hold in 93 countries; use: factors are real but few; think in themes, not hundreds of signals.
- S1-C16 (§Backtesting table L134): Chen and Zimmermann (2022), "Open Source Cross-Sectional Asset Pricing", Critical Finance Review (summary https://alphaarchitect.com/2021/03/more-on-the-factor-investing-replication-debate/): open code and data reproducing 319 stock characteristics; use: free, audited signal definitions.

## Post-publication decay and significance

- S1-C14 (§Backtesting table L130): McLean and Pontiff (2016), Journal of Finance (https://papers.ssrn.com/abstract=2156623): across 97 predictors, returns were 26% lower out of sample and 58% lower after publication; use: haircut any published Sharpe ratio by about half before planning around it.
- S2-C14 (§3 table row McLean and Pontiff (2016), l.57): Across 97 predictors, returns were 26% lower out of sample and 58% lower after publication. Source: Journal of Finance 71(1).
- S2-F06 (§3 l.65): A t-statistic is roughly the Sharpe ratio times the square root of years.
- S2-C19 (§3 l.65): A strategy with a true Sharpe ratio of 1 needs about four years of returns to reach a t-statistic of 2.
- S1-F05 (§Paper trading L317): t ≈ SR * sqrt(years); t = t-statistic, SR = Sharpe ratio, years = years of returns; a true Sharpe ratio of 1 needs about four years of returns to reach a t-statistic of 2.

## Sources

- S2-I27 (§8 Methodology table, l.178): Yin, Miki, Lesnichenko, Gural (2026), Implementation Risk in Portfolio Backtesting: https://arxiv.org/abs/2603.20319 (OPENED).
- S2-I29 (§8 Methodology table, l.180): Harvey, Liu, Zhu (2016), ...and the Cross-Section of Expected Returns: https://www.nber.org/papers/w20592 (LISTING).
- S2-I30 (§8 Methodology table, l.181): McLean, Pontiff (2016), Does Academic Research Destroy Stock Return Predictability?: https://papers.ssrn.com/abstract=2156623 (LISTING).
- S2-I31 (§8 Methodology table, l.182): Bailey, Lopez de Prado (2014), The Deflated Sharpe Ratio: https://papers.ssrn.com/abstract=2460551 (LISTING).
- S2-I32 (§8 Methodology table, l.183): Bailey, Borwein, Lopez de Prado, Zhu (2017), The Probability of Backtest Overfitting: https://escholarship.org/uc/item/4w1110bb (LISTING).
