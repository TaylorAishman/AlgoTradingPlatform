# Volatility forecasting, risk measures and options

Volatility estimators for sizing and the option-pricing literature. Each line: item ID, locator, verbatim item text from `sources/`.

## Volatility forecasts

- S1-R22 (§Quant finance L99): Classical quantitative finance matters to this build in three places: volatility forecasts drive position sizing, tail-risk measures set limits, and option prices open a further strategy family in the variance risk premium; pricing theory itself is only needed once the system trades options.
- S1-R23 (§Quant finance table L108): Engle (1982), Econometrica 50(4); Bollerslev (1986), Journal of Econometrics 31(3): ARCH and GARCH, volatility clusters and is forecastable; use: baseline daily volatility forecast.
- S1-R24 (§Quant finance table L109): Andersen, Bollerslev, Diebold and Labys (2003), Econometrica 71(2): realized volatility from intraday returns; use: better volatility input than daily closes.
- S1-F03 (§Quant finance table L110): Corsi (2009), Journal of Financial Econometrics (https://statmath.wu.ac.at/~hauser/LVs/FinEtricsQF/References/Corsi2009JFinEtrics_LMmodelRealizedVola.pdf): HAR: regress volatility on its daily, weekly and monthly averages; use: the forecast to beat; three regressors, easy to run live.
- S1-R26 (§Quant finance L120): For a first system, implement HAR on realized volatility and use it in the volatility target.
- S1-C11 (§Quant finance table L111): Gatheral, Jaisson and Rosenbaum (2014), Quantitative Finance (https://arxiv.org/abs/1410.3394): log-volatility behaves like fractional Brownian motion with Hurst exponent near 0.1; improves realized-volatility forecasts; use: current research frontier in volatility modeling.
- S1-C12 (§Quant finance table L112): Guyon and Lekeufack (2023), Quantitative Finance (https://papers.ssrn.com/abstract=4174589): past index returns explain up to 90% of implied volatility variance and up to 65% of future realized volatility; use: a simple, strong volatility feature built from prices alone.

## Options and variance risk premium

- S1-D14 (§Quant finance table L103): Black and Scholes (1973), Journal of Political Economy 81(3); Merton (1973), Bell Journal of Economics 4(1): option value by continuous hedging with the underlying, no expected return needed; use: implied volatility and greeks for any option position.
- S1-D15 (§Quant finance table L104): Cox, Ross and Rubinstein (1979), Journal of Financial Economics 7(3): binomial tree, the discrete version of the same argument; use: simplest pricer to implement and test against.
- S1-D16 (§Quant finance table L105): Heston (1993), Review of Financial Studies 6(2): stochastic volatility with a closed-form price; use: standard model for the volatility smile.
- S1-D17 (§Quant finance table L106): Dupire (1994), "Pricing with a Smile", Risk 7(1): local volatility that fits every listed option price; use: consistent pricing across strikes and expiries.
- S1-D18 (§Quant finance table L107): Longstaff and Schwartz (2001), Review of Financial Studies (https://www.escholarship.org/uc/item/43n1k4jb): American options by Monte Carlo with least-squares regression for the continuation value; use: pricing early-exercise and path-dependent payoffs.
- S1-F04 (§Quant finance table L113): Carr and Wu (2009), Review of Financial Studies (https://econwpa.ub.uni-muenchen.de/econ-wp/fin/papers/0409/0409015.pdf): variance risk premium = realized variance - option-implied variance swap rate; it is negative on stock indexes; use: basis of volatility-selling strategies, with crash risk attached.
- S1-D20 (§Quant finance table L116): Buehler, Gonon, Teichmann and Wood (2018), "Deep Hedging" (https://arxiv.org/abs/1802.03042): neural-network hedging strategies under transaction costs and risk limits; use: reference for hedging when costs make textbook delta hedging wrong.
- S1-D21 (§Quant finance L118): Privault's free Notes on Stochastic Finance (https://personal.ntu.edu.sg/nprivault/indext.html) cover the mathematics behind the quantitative finance table, from Brownian motion through Black-Scholes, exotic and American options.
- S1-X04 (§Quant finance L120): Leave option strategies until the paper venue's option fills have been checked against live quotes, since simulated option fills are less reliable than simulated stock fills.
