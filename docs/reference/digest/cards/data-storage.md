# Data storage, point-in-time records and data sources

Each line: item ID [locator] text, verbatim from sources/<ID>.md.
Open conflicts: K01 (PostgreSQL vs SQLite), K18 (bars feed and adjustment parameters).

## Storage

S1-X11 [§Data, engines and frameworks L304] Store what you received, when you received it, and never overwrite it.
S1-R50 [§Data, engines and frameworks L304] Corrections, restated fundamentals and adjusted prices are new records with their own timestamps, which is what makes point-in-time queries possible later.
S1-I34 [§Data, engines and frameworks data table L308] Research store: Parquet files partitioned by date and symbol, queried with DuckDB or Polars; why: Columnar, cheap, fast for whole-history scans.
S1-I35 [§Data, engines and frameworks data table L309] Operational ledger: PostgreSQL; transactions and constraints for orders, fills and positions.
S1-I9 [§Rust-first stack crates table L242] Ledger: sqlx with PostgreSQL or SQLite; compile-time checked queries for orders, fills and positions.
S2-X05 [§1 table row Database, l.24] Database: SQLite.

## Point-in-time and survivorship

S1-R21 [§Backtesting methodology L139] Data is point-in-time: each record carries the time you could have known it, and delisted names are included.
S1-D69 [§Data, engines and frameworks L313] Survivorship: free price histories that drop delisted stocks overstate equity strategy returns; ETFs and futures largely avoid the problem.
S1-R69 [§Data, engines and frameworks L313] ETFs and futures largely avoid the survivorship problem, which is another reason to start there.

## Data sources and replication targets

S1-I36 [§Data, engines and frameworks data table L310] Free research data: Kenneth French library, AQR data sets, Open Source Asset Pricing, FRED, SEC EDGAR; replication targets and macro or fundamental inputs.
S1-I37 [§Data, engines and frameworks data table L311] Price history and live feed: your paper broker's API first, a paid vendor only once a strategy needs depth or history the broker lacks; the feed you paper trade on should be the feed you backtest on.
S1-R9 [§Foundations L43] Free factor returns are in the Kenneth French data library (https://mba.tuck.dartmouth.edu/pages/faculty/ken.french/data_library.html); matching its momentum series from raw prices is a good first test of a data pipeline.
S1-C6 [§Seminal strategy families L59] AQR publishes the original time-series momentum factor data (https://www.aqr.com/Insights/Datasets/Time-Series-Momentum-Original-Paper-Data), monthly from January 1985 to December 2009, as a replication target.
S2-C09 [§2 bullets, l.50] AQR publishes the original paper's factor returns, monthly from January 1985 to December 2009, as a replication target.
S2-C36 [§8 Strategy row 8, l.172] AQR time-series momentum factor data, 1985 to 2009: https://www.aqr.com/Insights/Datasets/Time-Series-Momentum-Original-Paper-Data; LISTING.

## Alpaca history limits

S2-C20 [§4.2 table row Historical data, l.101] Historical data: Basic = Since 2016; Algo Trader Plus = Since 2016.
S2-C21 [§4.2 table row Historical limitation, l.102] Historical limitation: Basic = Excludes the latest 15 minutes; Algo Trader Plus = None.
S2-C23 [§4.2 l.107] History since 2016 is about ten years, which is short for judging a strategy with a 12-month lookback.
S2-R22 [§7 item 1, l.150] To verify: which ETFs are tradable on Alpaca and have history back to 2016.
