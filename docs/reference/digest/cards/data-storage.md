# Data storage and market data

Storage layers, point-in-time rule and Alpaca market data plans. Each line: item ID, locator, verbatim item text from `sources/`.

## Storage

- S1-X13 (§Data and engines L304): Data rule: store what you received, when you received it, and never overwrite it.
- S1-R65 (§Data and engines L304): Corrections, restated fundamentals and adjusted prices are new records with their own timestamps, which is what makes point-in-time queries possible later.
- S1-I20 (§Data and engines storage table L308): Research store: Parquet files partitioned by date and symbol, queried with DuckDB or Polars; why: columnar, cheap, fast for whole-history scans.
- S1-I21 (§Data and engines storage table L309): Operational ledger: PostgreSQL, for transactions and constraints on orders, fills and positions.
- S1-I06 (§Rust stack crates table L242): Ledger: sqlx with PostgreSQL or SQLite; compile-time checked queries for orders, fills and positions.
- S2-R05 (§1 table row Database, l.24): Database: SQLite.
- S1-D51 (§Data and engines storage table L310): Free research data: Kenneth French library (https://mba.tuck.dartmouth.edu/pages/faculty/ken.french/data_library.html), AQR data sets (https://www.aqr.com/Insights/Datasets/Time-Series-Momentum-Original-Paper-Data), Open Source Asset Pricing, FRED, SEC EDGAR; replication targets and macro or fundamental inputs.
- S1-R66 (§Data and engines storage table L311): Price history and live feed: your paper broker's API first, a paid vendor only once a strategy needs depth or history the broker lacks; the feed you paper trade on should be the feed you backtest on.
- S1-R67 (§Data and engines L313): Survivorship is the usual gap in free price data: histories that drop delisted stocks overstate equity strategy returns; ETFs and futures largely avoid the problem, which is another reason to start there.
- S1-R30 (§Backtesting L139): Backtest trust condition: data is point-in-time, each record carries the time you could have known it, and delisted names are included.

## Alpaca market data plans

- S2-C22 (§4.2 table row Price, l.98 (About Market Data API, OPENED 2026-11-22)): Price: Basic = Free; Algo Trader Plus = $99 per month.
- S2-C23 (§4.2 table row Real-time equities coverage, l.99): Real-time equities coverage: Basic = IEX only; Algo Trader Plus = All US stock exchanges.
- S2-C24 (§4.2 table row Websocket symbols, l.100): Websocket symbols: Basic = 30; Algo Trader Plus = Unlimited.
- S2-C25 (§4.2 table row Historical data, l.101): Historical data: Basic = Since 2016; Algo Trader Plus = Since 2016.
- S2-C26 (§4.2 table row Historical limitation, l.102): Historical limitation: Basic = Excludes the latest 15 minutes; Algo Trader Plus = None.
- S2-C27 (§4.2 table row Historical API calls, l.103): Historical API calls: Basic = 200 per minute; Algo Trader Plus = 10,000 per minute.
- S2-I03 (§4.2 l.105): The market data page does not describe feed parameters or split and dividend adjustment for bars.
- S2-R30 (§7 item 2, l.151): To verify: the bars endpoint parameters for feed selection and for split and dividend adjustment.
- S2-C28 (§4.2 l.107): History since 2016 is about ten years, which is short for judging a strategy with a 12-month lookback.
- S2-R29 (§7 item 1, l.150): To verify: which ETFs are tradable on Alpaca and have history back to 2016.
- S2-I04 (§4.3 table row Market data base URL, l.113): Market data base URL: `https://data.alpaca.markets/v2/...` (OPENED, example on the docs page).
- S2-R16 (§4.1 table row Paper-only accounts, l.84): Paper-only accounts receive and use only IEX market data.
- S2-R17 (§4.1 forum bullet 1, l.88 (LISTING)): Paper and live fills depend on the latest quote from full-market SIP data, regardless of the account's market data plan.
- S2-R34 (§7 item 6, l.155): To verify: current Alpaca data plan terms, which change.
- S2-R23 (§6 bullet 3, l.141): Owner-only step: Choosing or changing the Alpaca market data plan.

## Sources

- S2-I37 (§8 Alpaca table, l.193): About Market Data API: https://docs.alpaca.markets/us/docs/about-market-data-api (OPENED).
