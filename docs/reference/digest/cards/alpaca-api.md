# Alpaca API, market data plans and items to verify

Each line: item ID [locator] text, verbatim from sources/<ID>.md.
Open conflicts: K18 (bars parameters), K19 (trade_updates schema), K20 (fractional shares).

## Market data plans

S2-C17 [§4.2 table row Price, l.98] Market data plan price: Basic = Free; Algo Trader Plus = $99 per month (source: "About Market Data API" docs page, opened 2026-11-22, l.94).
S2-C18 [§4.2 table row Real-time equities coverage, l.99] Real-time equities coverage: Basic = IEX only; Algo Trader Plus = All US stock exchanges.
S2-C19 [§4.2 table row Websocket symbols, l.100] Websocket symbols: Basic = 30; Algo Trader Plus = Unlimited.
S2-C20 [§4.2 table row Historical data, l.101] Historical data: Basic = Since 2016; Algo Trader Plus = Since 2016.
S2-C21 [§4.2 table row Historical limitation, l.102] Historical limitation: Basic = Excludes the latest 15 minutes; Algo Trader Plus = None.
S2-C22 [§4.2 table row Historical API calls, l.103] Historical API calls: Basic = 200 per minute; Algo Trader Plus = 10,000 per minute.
S2-I02 [§4.2 l.105] The "About Market Data API" page does not describe feed parameters or split and dividend adjustment for bars.
S2-R17 [§6 bullet 3, l.141] Owner-only step: choosing or changing the Alpaca market data plan.
S2-R27 [§7 item 6, l.155] To verify: current Alpaca data plan terms, which change.
S2-C47 [§8 Alpaca row 2, l.193] About Market Data API: https://docs.alpaca.markets/us/docs/about-market-data-api; OPENED.

## Endpoints and identifiers

S2-I01 [§4.1 table row Keys and endpoint, l.83] Paper has its own API keys; base URL `https://paper-api.alpaca.markets`; the API spec is the same as live.
S2-I03 [§4.3 table row Market data base URL, l.113] Market data base URL: `https://data.alpaca.markets/v2/...` (OPENED, example on the docs page).
S2-I04 [§4.3 table row Submit order, l.114] Submit order: `POST /v2/orders` (LISTING).
S2-I05 [§4.3 table row Client order ID, l.115] `client_order_id`: string, max length 128; orders can be fetched by it (LISTING).
S2-I06 [§4.3 table row Order and fill stream, l.116] Order and fill stream: `wss://paper-api.alpaca.markets/stream`, stream name `trade_updates`; covers fills, partial fills, cancels and rejects (LISTING).
S2-I07 [§4.3 table row Stream framing, l.117] Stream framing: the paper trading stream uses binary frames; the data stream uses text frames (LISTING).
S2-I08 [§4.3 table row Auth headers, l.118] Auth headers: `APCA-API-KEY-ID`, `APCA-API-SECRET-KEY` (LISTING, seen in the `apca` crate source).
S2-X12 [§4.3 table row Fractional shares, l.119] Fractional shares: older docs say fractional quantities work only with market orders and day time-in-force (LISTING, may be outdated).
S2-I09 [§4.3 table row Docs index for agents, l.120] Docs index for agents: `https://docs.alpaca.markets/llms.txt` (LISTING).
S2-C48 [§8 Alpaca row 3, l.194] Working with /orders: https://docs.alpaca.markets/us/docs/working-with-orders; LISTING.
S2-C49 [§8 Alpaca row 4, l.195] Websocket Streaming: https://docs.alpaca.markets/us/docs/websocket-streaming; LISTING.

## Rust clients

S2-D14 [§5 table row 1, l.126] Alpaca publishes no official Rust SDK; community crates on docs.rs include `apca`, `alpaca-trade`, `alpacars`, `rpaca` and `alpaca_api_client` (LISTING).
S1-I14 [§Rust-first stack crates table L247] Alpaca: apca (0.30.0), alpaca-trade; community crates, no official Rust SDK; apca is async and GPL-3.0-or-later; alpaca-trade defaults to the paper endpoint.
S2-C24 [§5 table row 2, l.127] `apca` is async and licensed GPL-3.0-or-later (LISTING).

## To verify

S2-R22 [§7 item 1, l.150] To verify: which ETFs are tradable on Alpaca and have history back to 2016.
S2-R23 [§7 item 2, l.151] To verify: the bars endpoint parameters for feed selection and for split and dividend adjustment.
S2-R24 [§7 item 3, l.152] To verify: whether fractional shares are still limited to market day orders.
S2-R25 [§7 item 4, l.153] To verify: the websocket framing and message schema for `trade_updates`.
S2-R26 [§7 item 5, l.154] To verify: current versions and licenses of every crate considered.
S2-R27 [§7 item 6, l.155] To verify: current Alpaca data plan terms, which change.
