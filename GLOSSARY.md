# Glossary

Terms from the reference digest (`docs/reference/digest/`). Each entry cites its definition item.

**Efficient markets (weak, semi-strong, strong)**: Fama (1970) defines weak, semi-strong and strong efficiency; the null hypothesis every signal has to beat (S1-D1).
**Three-factor model**: Fama and French (1993): market, size, value; baseline regression for return attribution (S1-D3).
**Four-factor model**: Carhart (1997) adds momentum as a fourth factor to the three-factor model; standard four-factor attribution (S1-D4).
**Value and cross-sectional momentum**: Both premia show up across asset classes and are negatively correlated with each other, so they combine well (S1-D5).
**Carry**: Carry predicts returns in equities, bonds, currencies and commodities (Koijen, Moskowitz, Pedersen and Vrugt 2018) (S1-D6).
**Pairs trading**: Distance-matched pairs earned excess returns, shrinking over the sample (Gatev, Goetzmann and Rouwenhorst 2006) (S1-D7).
**Betting against beta (low risk)**: Leveraged low-beta assets beat high-beta assets on a risk-adjusted basis (Frazzini and Pedersen 2014) (S1-D8).
**Volatility-managed portfolio**: Scaling exposure down when recent variance is high raises Sharpe ratios (Moreira and Muir 2017) (S1-D9, S2-D08).
**Time-series momentum**: An instrument's own past 12-month excess return predicts its next-month return; positions go long on a positive trend and short on a negative one, and are scaled by ex ante volatility (S2-D04).
**Ex ante volatility**: An exponentially weighted average of squared daily returns with a 60-day center of mass, annualized with 261 (S2-D05).
**Price impact (Kyle)**: Price impact arises because order flow carries information, so impact grows with order size (S1-D11).
**Bid-ask spread (Glosten-Milgrom)**: The spread compensates dealers for trading against informed flow (S1-D12).
**Optimal liquidation (Almgren-Chriss)**: A liquidation schedule trading off impact cost against volatility risk; template for order-slicing logic (S1-D13).
**Order flow imbalance**: Explains short-horizon price moves almost linearly (Cont, Kukanov and Stoikov 2014); the basic intraday feature (S1-D15).
**Mean-variance portfolio choice**: Markowitz (1952): portfolio choice as a trade-off between expected return and variance (S1-D17).
**Kelly criterion**: Bet size that maximizes long-run growth; upper bound on leverage; most practitioners run a fraction of it (S1-D18).
**Hierarchical Risk Parity**: Allocate down a correlation tree, no matrix inversion (Lopez de Prado 2016) (S1-D19).
**ARCH / GARCH**: Models in which volatility clusters and is forecastable; baseline daily volatility forecast (S1-D28).
**Realized volatility**: Volatility computed from intraday returns; a better volatility input than daily closes (S1-D29).
**Conditional Value-at-Risk**: A tail-risk measure that can be minimized by linear programming (Rockafellar and Uryasev 2000) (S1-D30).
**Deep hedging**: Neural-network hedging strategies under transaction costs and risk limits (S1-D31).
**Deflated Sharpe Ratio**: Corrects a Sharpe ratio for the number of trials and for non-normal returns (S1-D34, S2-D09).
**Probability of Backtest Overfitting**: Estimated by combinatorially symmetric cross-validation (S1-D35, S2-D10).
**Reality Check**: White (2000): tests the best of many rules against chance; the original multiple-testing correction for trading rules (S1-D33).
**Look-ahead (LLM evaluation)**: A model trained on text from the test period already knows what happened (S1-D42).
**Survivorship bias**: Free price histories that drop delisted stocks overstate equity strategy returns (S1-D69).
**Black-Scholes-Merton**: Option value by continuous hedging with the underlying, no expected return needed (S1-D23).
**Binomial tree (Cox-Ross-Rubinstein)**: The discrete version of the Black-Scholes argument; simplest pricer to implement and test against (S1-D24).
**Heston model**: Stochastic volatility with a closed-form price; standard model for the volatility smile (S1-D25).
**Local volatility (Dupire)**: Local volatility that fits every listed option price (S1-D26).
**Longstaff-Schwartz**: American options by Monte Carlo with least-squares regression for the continuation value (S1-D27).
**Alpaca paper trading**: Real-time simulation, same as live end to end except orders are not routed to an exchange (S2-D13).
**OPENED**: Confidence label: the page was fetched and read (S2-D17).
**LISTING**: Confidence label: confirmed through a search listing or abstract only (S2-D18).
**MEMORY**: Confidence label: cited from memory and should be checked (S2-D19).
