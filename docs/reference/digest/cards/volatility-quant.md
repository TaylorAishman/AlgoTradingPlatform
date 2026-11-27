# Volatility forecasting, option pricing and tail risk

Each line: item ID [locator] text, verbatim from sources/<ID>.md.
Open conflicts: K07 (EWMA formula), K08 (HAR windows and horizon).

## Role of quantitative finance

S1-D22 [§Quantitative finance L99] Quantitative finance matters in three places: volatility forecasts drive position sizing, tail-risk measures set limits, and option prices open the variance risk premium family; pricing theory is only needed once the system trades options.
S1-D32 [§Quantitative finance L118] Privault's free Notes on Stochastic Finance (https://personal.ntu.edu.sg/nprivault/indext.html) cover the mathematics from Brownian motion through Black-Scholes, exotic and American options.

## Volatility forecasting

S1-D28 [§Quantitative finance table L108] Volatility: Engle (1982), Econometrica 50(4); Bollerslev (1986), Journal of Econometrics 31(3): ARCH and GARCH, volatility clusters and is forecastable; use: baseline daily volatility forecast.
S1-D29 [§Quantitative finance table L109] Volatility: Andersen, Bollerslev, Diebold and Labys (2003), Econometrica 71(2): realized volatility from intraday returns; use: better volatility input than daily closes.
S1-F3 [§Quantitative finance table L110] HAR, Corsi (2009), Journal of Financial Econometrics: "regress volatility on its daily, weekly and monthly averages"; regressors = daily average, weekly average and monthly average of volatility; use: "The forecast to beat; three regressors, easy to run live".
S1-R16 [§Quantitative finance L120] For a first system, implement HAR on realized volatility and use it in the volatility target.
S1-C8 [§Quantitative finance table L111] Volatility: Gatheral, Jaisson and Rosenbaum (2014), Quantitative Finance: log-volatility behaves like fractional Brownian motion with Hurst exponent near 0.1; improves realized-volatility forecasts; use: current research frontier in volatility modeling.
S1-C9 [§Quantitative finance table L112] Volatility: Guyon and Lekeufack (2023), Quantitative Finance: past index returns explain up to 90% of implied volatility variance and up to 65% of future realized volatility; use: a simple, strong volatility feature built from prices alone.
S2-D05 [§2 table row 2, l.38] Ex ante volatility (Moskowitz, Ooi and Pedersen 2012): an exponentially weighted average of squared daily returns with a 60-day center of mass, annualized with 261.
S2-C03 [§2 table row 2, l.38] Ex ante volatility center of mass = 60 days (of squared daily returns).
S2-C04 [§2 table row 2, l.38] Ex ante volatility annualization factor = 261.

## Option pricing

S1-D23 [§Quantitative finance table L103] Pricing: Black and Scholes (1973), Journal of Political Economy 81(3); Merton (1973), Bell Journal of Economics 4(1): option value by continuous hedging with the underlying, no expected return needed; use: implied volatility and greeks for any option position.
S1-D24 [§Quantitative finance table L104] Pricing: Cox, Ross and Rubinstein (1979), Journal of Financial Economics 7(3): binomial tree, the discrete version of the same argument; use: simplest pricer to implement and test against.
S1-D25 [§Quantitative finance table L105] Pricing: Heston (1993), Review of Financial Studies 6(2): stochastic volatility with a closed-form price; use: standard model for the volatility smile.
S1-D26 [§Quantitative finance table L106] Pricing: Dupire (1994), "Pricing with a Smile", Risk 7(1): local volatility that fits every listed option price; use: consistent pricing across strikes and expiries.
S1-D27 [§Quantitative finance table L107] Numerics: Longstaff and Schwartz (2001), Review of Financial Studies: American options by Monte Carlo with least-squares regression for the continuation value; use: pricing early-exercise and path-dependent payoffs.
S1-F4 [§Quantitative finance table L113] Carr and Wu (2009), Review of Financial Studies: variance risk premium = realized variance - option-implied variance swap rate; "it is negative on stock indexes"; use: basis of volatility-selling strategies, with crash risk attached.
S1-X5 [§Quantitative finance L120] Leave option strategies until the paper venue's option fills have been checked against live quotes, since simulated option fills are less reliable than simulated stock fills.

## Tail risk and hedging

S1-R15 [§Quantitative finance table L114] Artzner, Delbaen, Eber and Heath (1999), "Coherent Measures of Risk", Mathematical Finance 9(3): axioms a risk measure should satisfy; Value-at-Risk fails subadditivity; use: reason to prefer expected shortfall for limits.
S1-D30 [§Quantitative finance table L115] Risk: Rockafellar and Uryasev (2000), Journal of Risk: Conditional Value-at-Risk can be minimized by linear programming; use: tail-risk objective or constraint in the portfolio optimizer.
S1-D31 [§Quantitative finance table L116] ML: Buehler, Gonon, Teichmann and Wood (2018), "Deep Hedging": neural-network hedging strategies under transaction costs and risk limits; use: reference for hedging when costs make textbook delta hedging wrong.
