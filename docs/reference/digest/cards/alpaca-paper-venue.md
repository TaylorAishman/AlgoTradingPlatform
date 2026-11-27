# Alpaca paper venue behaviour and other paper venues

Each line: item ID [locator] text, verbatim from sources/<ID>.md.
Open conflict: K20 (fractional shares).

## Alpaca paper trading

S2-X04 [§1 table row Paper venue, l.23] Paper venue: Alpaca paper trading. The account already exists.
S2-D13 [§4.1 table row Nature, l.75] Alpaca paper trading: real-time simulation, same as live end to end except orders are not routed to an exchange (source: Alpaca "Paper Trading" docs page, opened 2026-11-22, l.71).
S2-R08 [§4.1 table row Fills, l.76] Paper fills are simulated from real-time quotes; orders fill only when marketable, against the NBBO.
S2-R09 [§4.1 table row Size, l.77] Paper order size is not checked against quoted size, so an order can fill far beyond real liquidity.
S2-C15 [§4.1 table row Partial fills, l.78] An eligible paper order receives a partial fill of random size 10% of the time; the remainder is re-evaluated.
S2-R12 [§4.1 forum bullets, l.89] Paper deliberately injects more partial fills than live trading produces, so algorithms see them (LISTING).
S2-R13 [§4.1 forum bullets, l.90] A market-on-close order on paper can be partly filled and then expire because of the random partial fills (LISTING).
S2-R11 [§4.1 forum bullets, l.88] Paper and live fills depend on the latest quote from full-market SIP data, regardless of the account's market data plan (LISTING, Alpaca staff forum reply).
S2-X09 [§4.1 table row Not simulated, l.79] Not simulated on paper: market impact, information leakage, latency slippage, queue position for non-marketable limit orders, price improvement, regulatory fees, dividends.
S2-X10 [§4.1 table row Borrow fees, l.80] Borrow fees are not charged on paper (listed as coming soon); live accounts have them.
S2-R10 [§4.1 table row Available on paper, l.81] Available on paper: margin trading, short selling, premarket and after-hours trading.
S2-C16 [§4.1 table row Starting balance, l.82] Paper starting balance: $100k by default; accounts can be created and deleted from the dashboard.
S2-X11 [§4.1 table row Paper-only accounts, l.84] Paper-only accounts receive and use only IEX market data.
S1-I38 [§Paper trading and validation table L321] Alpaca paper venue: free for all users; real-time simulation with free market data that can be reset at will; Python client switches with `paper=True`; limits: stocks, options and crypto only, fills are simulated.

## Sources for venue facts

S2-C46 [§8 Alpaca row 1, l.192] Paper Trading docs: https://docs.alpaca.markets/us/docs/paper-trading; OPENED.
S2-C50 [§8 Alpaca row 5, l.196] Staff reply: fills use SIP quotes regardless of plan: https://forum.alpaca.markets/t/paper-trading-fill-delays-of-50-260-seconds-limit-orders-filled-minutes-after-price-crossed/18223; LISTING.
S2-C51 [§8 Alpaca row 6, l.197] Staff reply: closing-auction orders and partial fills on paper: https://forum.alpaca.markets/t/paper-moc-orders-partially-fill-remainder-expires-same-setup-on-live-works/19155; LISTING.

## Interactive Brokers paper

S1-I39 [§Paper trading and validation table L322] Interactive Brokers paper venue: paper account alongside a funded IBKR Pro account; connect through TWS or IB Gateway logged in with paper credentials; IBKR states the paper environment relies on more simulated technology, so execution can differ from live.
S1-I40 [§Paper trading and validation L324] For IBKR in Python, ib\_async is the maintained successor to ib\_insync.
S1-R52 [§Paper trading and validation L324] The IBKR API does not distinguish paper from live, so make the account type an explicit startup check in your own code.
S1-C18 [§Rust-first stack crates table L246] IBKR paper ports are 4002 on IB Gateway and 7497 on TWS.

## Paper fill realism

S1-X3 [§Market microstructure L77] Paper brokers do not simulate queue position or impact, so limit-order and intraday strategies look better on paper than they will live.
S1-X12 [§Paper trading and validation L326] Neither paper venue models queue position or market impact.
S1-R53 [§Paper trading and validation L326] Favor marketable orders in liquid instruments during validation, and treat passive-order fill rates on paper as optimistic.
