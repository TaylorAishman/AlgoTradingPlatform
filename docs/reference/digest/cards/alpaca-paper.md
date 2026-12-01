# Alpaca paper venue and API

Paper fill behaviour, endpoints, streams and the other paper venue. Each line: item ID, locator, verbatim item text from `sources/`.

## Paper fill behaviour

- S2-D05 (§4.1 table row Nature, l.75 (Paper Trading docs, OPENED 2026-11-22)): Alpaca paper trading is a real-time simulation, the same as live end to end except orders are not routed to an exchange.
- S2-R11 (§4.1 table row Fills, l.76): Paper fills are simulated from real-time quotes; orders fill only when marketable, against the NBBO.
- S2-R12 (§4.1 table row Size, l.77): Paper order size is not checked against quoted size, so an order can fill far beyond real liquidity.
- S2-C20 (§4.1 table row Partial fills, l.78): An eligible paper order receives a partial fill of random size 10% of the time; the remainder is re-evaluated.
- S2-R13 (§4.1 table row Not simulated, l.79): Not simulated on paper: market impact, information leakage, latency slippage, queue position for non-marketable limit orders, price improvement, regulatory fees, dividends.
- S2-R14 (§4.1 table row Borrow fees, l.80): Borrow fees are not charged on paper (listed as coming soon); live accounts have them.
- S2-R15 (§4.1 table row Available on paper, l.81): Available on paper: margin trading, short selling, premarket and after-hours trading.
- S2-C21 (§4.1 table row Starting balance, l.82): Paper starting balance is $100k by default; accounts can be created and deleted from the dashboard.
- S2-R16 (§4.1 table row Paper-only accounts, l.84): Paper-only accounts receive and use only IEX market data.
- S2-R17 (§4.1 forum bullet 1, l.88 (LISTING)): Paper and live fills depend on the latest quote from full-market SIP data, regardless of the account's market data plan.
- S2-R18 (§4.1 forum bullet 2, l.89 (LISTING)): Paper deliberately injects more partial fills than live trading produces, so algorithms see them.
- S2-R19 (§4.1 forum bullet 3, l.90 (LISTING)): A market-on-close order on paper can be partly filled and then expire because of the random partial fills.
- S1-X02 (§Microstructure L77): Paper brokers do not simulate queue position or impact, so limit-order and intraday strategies look better on paper than they will live.
- S1-R70 (§Paper trading L326): Neither paper venue models queue position or market impact: favor marketable orders in liquid instruments during validation, and treat passive-order fill rates on paper as optimistic.

## API

- S2-I02 (§4.1 table row Keys and endpoint, l.83): Paper has its own API keys; base URL `https://paper-api.alpaca.markets`; the API spec is the same as live.
- S2-I04 (§4.3 table row Market data base URL, l.113): Market data base URL: `https://data.alpaca.markets/v2/...` (OPENED, example on the docs page).
- S2-I05 (§4.3 table row Submit order, l.114): Submit order: `POST /v2/orders` (LISTING).
- S2-I06 (§4.3 table row Client order ID, l.115): Client order ID: `client_order_id`, string, max length 128; orders can be fetched by it (LISTING).
- S2-I07 (§4.3 table row Order and fill stream, l.116): Order and fill stream: `wss://paper-api.alpaca.markets/stream`, stream name `trade_updates`; covers fills, partial fills, cancels and rejects (LISTING).
- S2-I08 (§4.3 table row Stream framing, l.117): The paper trading stream uses binary frames; the data stream uses text frames (LISTING).
- S2-R32 (§7 item 4, l.153): To verify: the websocket framing and message schema for `trade_updates`.
- S2-I09 (§4.3 table row Auth headers, l.118): Auth headers: `APCA-API-KEY-ID`, `APCA-API-SECRET-KEY` (LISTING, seen in the `apca` crate source).
- S2-X06 (§4.3 table row Fractional shares, l.119): Older docs say fractional quantities work only with market orders and day time-in-force (LISTING, may be outdated).
- S2-R31 (§7 item 3, l.152): To verify: whether fractional shares are still limited to market day orders.
- S2-I10 (§4.3 table row Docs index for agents, l.120): Docs index for agents: `https://docs.alpaca.markets/llms.txt` (LISTING).
- S1-R46 (§Architecture L215): Order manager: tracks each order's state, makes submissions idempotent with client order IDs, and recovers open orders after a restart.

## Paper venues compared

- S1-C31 (§Paper trading venue table L321): Alpaca (https://docs.alpaca.markets/docs/trading-api): free for all users, real-time simulation with free market data that can be reset at will, the Python client switches with `paper=True`; limits: stocks, options and crypto only, fills are simulated.
- S1-C32 (§Paper trading venue table L322): Interactive Brokers (https://www.interactivebrokers.com/docs/tws-api/doc/notes-limitations/limitations/paper-trading): paper account alongside a funded IBKR Pro account, connect through TWS or IB Gateway logged in with paper credentials; IBKR states the paper environment relies on more simulated technology, so execution can differ from live.
- S1-D52 (§Paper trading L324): For IBKR in Python, ib_async (https://github.com/ib-api-reloaded/ib_async) is the maintained successor to ib_insync.
- S1-R69 (§Paper trading L324): The IBKR API does not distinguish paper from live, so make the account type an explicit startup check in your own code.
- S2-R04 (§1 table row Paper venue, l.23): Paper venue: Alpaca paper trading. The account already exists.

## Sources

- S2-I36 (§8 Alpaca table, l.192): Paper Trading docs: https://docs.alpaca.markets/us/docs/paper-trading (OPENED).
- S2-I38 (§8 Alpaca table, l.194): Working with /orders: https://docs.alpaca.markets/us/docs/working-with-orders (LISTING).
- S2-I39 (§8 Alpaca table, l.195): Websocket Streaming: https://docs.alpaca.markets/us/docs/websocket-streaming (LISTING).
- S2-I40 (§8 Alpaca table, l.196): Staff reply: fills use SIP quotes regardless of plan: https://forum.alpaca.markets/t/paper-trading-fill-delays-of-50-260-seconds-limit-orders-filled-minutes-after-price-crossed/18223 (LISTING).
- S2-I41 (§8 Alpaca table, l.197): Staff reply: closing-auction orders and partial fills on paper: https://forum.alpaca.markets/t/paper-moc-orders-partially-fill-remainder-expires-same-setup-on-live-works/19155 (LISTING).
