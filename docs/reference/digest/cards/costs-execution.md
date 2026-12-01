# Transaction costs, impact and execution

Cost model terms and execution literature for backtest and paper fills. Each line: item ID, locator, verbatim item text from `sources/`.

## Cost model

- S1-R13 (§Microstructure L65): Transaction costs decide whether a signal survives, and microstructure is the literature that prices them; at personal account size, spread and fees dominate and market impact is small; the impact papers still matter, because they tell you how capacity shrinks as size or turnover grows.
- S1-F02 (§Microstructure L77): A workable cost model for backtests: cost = half the quoted spread + fees + a square-root impact term that is near zero at small size.
- S1-F01 (§Microstructure table L75): Sato and Kanazawa (2025), Physical Review Letters (https://arxiv.org/abs/2411.13965): impact scales with the square root of order size (impact proportional to Q^(1/2), Q = order size); the exponent is 1/2 within error for every liquid Tokyo stock over eight years of account-level data; use: a defensible functional form for the impact term in a cost model.
- S2-F05 (§3 table row Almgren and Chriss (2000); Sato and Kanazawa (2025), l.62): Execution cost models; price impact scales with the square root of order size. Sources: Almgren and Chriss (2000), Journal of Risk; Sato and Kanazawa (2025), Physical Review Letters.
- S1-R31 (§Backtesting L141): Backtest trust condition: costs are modeled per trade, including spread, fees and borrow.
- S1-X02 (§Microstructure L77): Paper brokers do not simulate queue position or impact, so limit-order and intraday strategies look better on paper than they will live.

## Microstructure and execution literature

- S1-D08 (§Microstructure table L69): Kyle (1985), "Continuous Auctions and Insider Trading", Econometrica 53(6): price impact arises because order flow carries information; use: why impact grows with order size.
- S1-D09 (§Microstructure table L70): Glosten and Milgrom (1985), Journal of Financial Economics 14(1): the bid-ask spread compensates dealers for trading against informed flow; use: why you pay the spread and when it widens.
- S1-R14 (§Microstructure table L71): Almgren and Chriss (2000), Journal of Risk (https://quantitativebrokers.com/s/Optimal-Execution-of-Portfolio-Transaction-_-AlmgrenChriss-1999.pdf): optimal liquidation schedule trading off impact cost against volatility risk; use: template for any order-slicing logic.
- S1-D10 (§Microstructure table L72): Avellaneda and Stoikov (2008), Quantitative Finance (https://math.nyu.edu/~avellane/HighFrequencyTrading.pdf): optimal bid and ask quotes for a dealer with inventory risk; use: starting point for market-making research.
- S1-D11 (§Microstructure table L73): Cont, Kukanov and Stoikov (2014), "The Price Impact of Order Book Events", Journal of Financial Econometrics 12(1): order flow imbalance explains short-horizon price moves almost linearly; use: the basic intraday feature.
- S1-R15 (§Microstructure table L74): Garleanu and Pedersen (2013), "Dynamic Trading with Predictable Returns and Transaction Costs", Journal of Finance 68(6): with costs, trade only part of the way toward the ideal portfolio; use: rule for turnover control in rebalancing.
- S1-D12 (§Microstructure L79): For institutional detail on order types, auctions and US market structure, Hasbrouck's free Securities Trading: Principles and Procedures (https://pages.stern.nyu.edu/~jhasbrou/STPP/STPPindex.html) is the best open text.

## Engine cost divergence

- S2-C11 (§3 table row Yin et al. (2026), l.56): Fifteen strategies run through five open-source backtest engines; with zero transaction costs all engines matched exactly. Source: arXiv:2603.20319.
- S2-C12 (§3 table row Yin et al. (2026), l.56): With costs the engines diverged, staying under 0.75 percentage points for most strategies and reaching 3.71% for high-turnover rotation strategies.
- S2-C13 (§3 table row Yin et al. (2026), l.56): Seven previously undocumented defects were found across three engines; all engines agreed on the sign of every metric.
- S1-C17 (§Backtesting table L135): Yin, Miki, Lesnichenko and Gural (2026) (https://arxiv.org/abs/2603.20319): five open-source engines agree exactly at zero cost and diverge by up to 3.71% for high-turnover strategies once costs are on; seven engine defects found; use: your cost code is where backtests go wrong; test it against a second engine.

## Sources

- S2-I34 (§8 Methodology table, l.185): Almgren, Chriss (2000), Optimal Execution of Portfolio Transactions: in `trading-papers/` (LISTING).
- S2-I35 (§8 Methodology table, l.186): Sato, Kanazawa (2025), Strict Universality of the Square-Root Law in Price Impact: https://arxiv.org/abs/2411.13965 (LISTING).
