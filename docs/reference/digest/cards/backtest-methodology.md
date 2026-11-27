# Backtesting methodology and overfitting control

Each line: item ID [locator] text, verbatim from sources/<ID>.md.
Open conflict: K05 (engine divergence metric).

## Principles

S1-D78 [§Backtesting methodology L124] Most backtested edges are artifacts of search, and this literature gives you the tools to tell which.
S1-R17 [§Backtesting methodology L124] Read the overfitting literature before writing any strategy code; the fixes are design decisions: a trial log, point-in-time data and a holdout you never touch.
S1-R70 [§Backtesting methodology L137] A backtest is trustworthy only if all of these hold: (the conditions follow at L139-L143).
S1-R21 [§Backtesting methodology L139] Data is point-in-time: each record carries the time you could have known it, and delisted names are included.
S1-X6 [§Backtesting methodology L140] Signals at time t use data stamped before t, and orders fill at the next available price, not the signal bar's close.
S1-R22 [§Backtesting methodology L141] Costs are modeled per trade, including spread, fees and borrow.
S1-R23 [§Backtesting methodology L142] Every variant you run is logged, so trial counts feed the deflated Sharpe calculation.
S1-R24 [§Backtesting methodology L143] Parameters are chosen by walk-forward or purged cross-validation, and a final holdout period is used once.

## Multiple testing and decay

S1-D33 [§Backtesting methodology table L128] White (2000), "A Reality Check for Data Snooping", Econometrica 68(5): tests the best of many rules against chance; the original multiple-testing correction for trading rules.
S1-C10 [§Backtesting methodology table L129] Harvey, Liu and Zhu (2016), Review of Financial Studies: with hundreds of factors tried, most claimed findings are likely false; a new factor needs a t-statistic near 3, not 2; use: raise your own significance bar with every variant tested.
S2-C12 [§3 table row 3, l.58] Harvey, Liu and Zhu (2016), Review of Financial Studies 29(1): with hundreds of factors tried, most claimed findings are likely false; a new factor needs a t-statistic near 3, not 2.
S2-C39 [§8 Methodology row 3, l.180] Harvey, Liu, Zhu (2016), ...and the Cross-Section of Expected Returns: https://www.nber.org/papers/w20592; LISTING.
S1-C11 [§Backtesting methodology table L130] McLean and Pontiff (2016), Journal of Finance: across 97 predictors, returns were 26% lower out of sample and 58% lower after publication; use: haircut any published Sharpe ratio by about half before planning around it.
S2-C11 [§3 table row 2, l.57] McLean and Pontiff (2016), Journal of Finance 71(1): across 97 predictors, returns were 26% lower out of sample and 58% lower after publication.
S2-C40 [§8 Methodology row 4, l.181] McLean, Pontiff (2016), Does Academic Research Destroy Stock Return Predictability?: https://papers.ssrn.com/abstract=2156623; LISTING.
S1-C1 [§Summary L9] Returns to published predictors fell 58% after publication in the largest study.
S1-R2 [§Summary L9] Plan around half of any reported Sharpe ratio.

## Deflated Sharpe and PBO

S1-D34 [§Backtesting methodology table L131] Deflated Sharpe Ratio, Bailey and Lopez de Prado (2014), Journal of Portfolio Management (https://papers.ssrn.com/abstract=2460551): corrects the Sharpe ratio for number of trials and non-normal returns.
S2-D09 [§3 table row 4, l.59] Deflated Sharpe Ratio (Bailey and Lopez de Prado (2014), Journal of Portfolio Management): corrects a Sharpe ratio for the number of trials and for non-normal returns.
S2-C41 [§8 Methodology row 5, l.182] Bailey, Lopez de Prado (2014), The Deflated Sharpe Ratio: https://papers.ssrn.com/abstract=2460551; LISTING.
S1-R18 [§Backtesting methodology table L131] Report the Deflated Sharpe Ratio instead of raw Sharpe.
S1-D35 [§Backtesting methodology table L132] Probability of Backtest Overfitting, Bailey, Borwein, Lopez de Prado and Zhu (2017), Journal of Computational Finance: computed via combinatorially symmetric cross-validation.
S2-D10 [§3 table row 5, l.60] Probability of Backtest Overfitting (Bailey, Borwein, Lopez de Prado and Zhu (2017), Journal of Computational Finance): estimated by combinatorially symmetric cross-validation.
S2-C42 [§8 Methodology row 6, l.183] Bailey, Borwein, Lopez de Prado, Zhu (2017), The Probability of Backtest Overfitting: https://escholarship.org/uc/item/4w1110bb; LISTING.
S1-R19 [§Backtesting methodology table L132] Run Probability of Backtest Overfitting over your parameter grid.

## Replication and second engine

S1-C12 [§Backtesting methodology table L133] Jensen, Kelly and Pedersen (2023), Journal of Finance: most of 153 factors replicate, cluster into 13 themes and hold in 93 countries; use: think in themes, not hundreds of signals.
S1-C13 [§Backtesting methodology table L134] Chen and Zimmermann (2022), "Open Source Cross-Sectional Asset Pricing", Critical Finance Review: open code and data reproducing 319 stock characteristics; use: free, audited signal definitions.
S1-C14 [§Backtesting methodology table L135] Yin, Miki, Lesnichenko and Gural (2026): five open-source engines agree exactly at zero cost and diverge by up to 3.71% for high-turnover strategies once costs are on; seven engine defects found.
S2-C10 [§3 table row 1, l.56] Yin, Miki, Lesnichenko and Gural (2026), "Implementation Risk in Portfolio Backtesting", arXiv:2603.20319: Fifteen strategies run through five open-source backtest engines; with zero transaction costs all engines matched exactly; with costs they diverged, staying under 0.75 percentage points for most strategies and reaching 3.71% for high-turnover rotation strategies; seven previously undocumented defects across three engines; all engines agreed on the sign of every metric.
S1-R20 [§Backtesting methodology table L135] Your cost code is where backtests go wrong; test it against a second engine.
S1-R47 [§Rust-first stack Python table L286] Cross-checking the backtest against a second engine: use Nautilus or Barter as the second engine against your own, or the reverse.

## Research discipline phase

S1-R68 [§Build roadmap L347] Phase 5 Research discipline: add the trial log, Deflated Sharpe Ratio and overfitting probability before testing new ideas; read Bailey and Lopez de Prado (2014), Harvey, Liu and Zhu (2016), then Kelly and Xiu (2023); only after that add ML signal combination or LLM text features, tested on post-cutoff dates.
