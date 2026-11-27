# Transaction costs, market impact and execution

Each line: item ID [locator] text, verbatim from sources/<ID>.md.
Open conflicts: K05 (engine divergence), K09 (cost model parameters), K10 (borrow), K11 (S2-D12 attribution), K17 (S2-C44 label).

## Cost model

S1-D76 [§Market microstructure L65] Transaction costs decide whether a signal survives, and microstructure is the literature that prices them.
S1-D10 [§Market microstructure L65] At personal account size, spread and fees dominate and market impact is small; impact papers tell how capacity shrinks as size or turnover grows.
S1-F2 [§Market microstructure L77] A workable cost model for backtests: cost = half the quoted spread + fees + square-root impact term; the square-root impact term is near zero at small size.
S1-F1 [§Market microstructure table L75] Sato and Kanazawa (2025), Physical Review Letters: "Impact scales with the square root of order size": impact proportional to Q^(1/2); Q = order size; "the exponent is 1/2 within error for every liquid Tokyo stock over eight years of account-level data"; use: a defensible functional form for the impact term in a cost model.
S2-D12 [§3 table row 7, l.62] Almgren and Chriss (2000), Journal of Risk; Sato and Kanazawa (2025), Physical Review Letters: "Execution cost models; price impact scales with the square root of order size."
S1-R22 [§Backtesting methodology L141] Costs are modeled per trade, including spread, fees and borrow.
S1-R57 [§Paper trading and validation L333] Protocol 4: compare realized slippage per trade with the cost model, and recalibrate the model, not the strategy.

## Microstructure literature

S1-D11 [§Market microstructure table L69] Kyle (1985), "Continuous Auctions and Insider Trading", Econometrica 53(6): price impact arises because order flow carries information; use: why impact grows with order size.
S1-D12 [§Market microstructure table L70] Glosten and Milgrom (1985), Journal of Financial Economics 14(1): the bid-ask spread compensates dealers for trading against informed flow; use: why you pay the spread and when it widens.
S1-D13 [§Market microstructure table L71] Almgren and Chriss (2000), Journal of Risk: optimal liquidation schedule trading off impact cost against volatility risk; use: template for any order-slicing logic.
S1-D14 [§Market microstructure table L72] Avellaneda and Stoikov (2008), Quantitative Finance: optimal bid and ask quotes for a dealer with inventory risk; use: starting point for market-making research.
S1-D15 [§Market microstructure table L73] Cont, Kukanov and Stoikov (2014), "The Price Impact of Order Book Events", Journal of Financial Econometrics 12(1): order flow imbalance explains short-horizon price moves almost linearly; use: the basic intraday feature.
S1-R11 [§Market microstructure table L74] Garleanu and Pedersen (2013), "Dynamic Trading with Predictable Returns and Transaction Costs", Journal of Finance 68(6): with costs, trade only part of the way toward the ideal portfolio; use: rule for turnover control in rebalancing.
S1-D16 [§Market microstructure L79] Hasbrouck's free Securities Trading: Principles and Procedures (https://pages.stern.nyu.edu/~jhasbrou/STPP/STPPindex.html) is the best open text for order types, auctions and US market structure.

## Engine divergence with costs

S1-C2 [§Summary L11] A 2026 study found open-source engines agree exactly without costs and diverge by up to 3.71% with them.
S1-C14 [§Backtesting methodology table L135] Yin, Miki, Lesnichenko and Gural (2026): five open-source engines agree exactly at zero cost and diverge by up to 3.71% for high-turnover strategies once costs are on; seven engine defects found.
S2-C10 [§3 table row 1, l.56] Yin, Miki, Lesnichenko and Gural (2026), "Implementation Risk in Portfolio Backtesting", arXiv:2603.20319: Fifteen strategies run through five open-source backtest engines; with zero transaction costs all engines matched exactly; with costs they diverged, staying under 0.75 percentage points for most strategies and reaching 3.71% for high-turnover rotation strategies; seven previously undocumented defects across three engines; all engines agreed on the sign of every metric.
S2-C37 [§8 Methodology row 1, l.178] Yin, Miki, Lesnichenko, Gural (2026), Implementation Risk in Portfolio Backtesting: https://arxiv.org/abs/2603.20319; OPENED.
S1-R20 [§Backtesting methodology table L135] Your cost code is where backtests go wrong; test it against a second engine.

## What paper does not simulate

S1-X3 [§Market microstructure L77] Paper brokers do not simulate queue position or impact, so limit-order and intraday strategies look better on paper than they will live.
S2-X09 [§4.1 table row Not simulated, l.79] Not simulated on paper: market impact, information leakage, latency slippage, queue position for non-marketable limit orders, price improvement, regulatory fees, dividends.
S2-X10 [§4.1 table row Borrow fees, l.80] Borrow fees are not charged on paper (listed as coming soon); live accounts have them.

## References

S2-C44 [§8 Methodology row 8, l.185] Almgren, Chriss (2000), Optimal Execution of Portfolio Transactions: in `trading-papers/`; LISTING.
S2-C45 [§8 Methodology row 9, l.186] Sato, Kanazawa (2025), Strict Universality of the Square-Root Law in Price Impact: https://arxiv.org/abs/2411.13965; LISTING.
