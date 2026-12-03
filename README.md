# AlgoTradingPlatform

A paper-trading system for systematic strategies on Alpaca, written in Rust.
It downloads daily market data, backtests and validates a strategy, then runs
it against an Alpaca **paper** account once a day, behind a gate that only the
owner can open one stage at a time.

- Rust 2021, toolchain 1.100.0, `unsafe` forbidden.
- Money and prices are `rust_decimal::Decimal`, never floats.
- One binary, `trader`, built from `crates/cli`.
- SQLite store, one file (`var/paper-trader.sqlite` by default).

## Status

Paper trading started on 2026-12-03 with the `tsmom-v1` strategy on a
50-stock universe (a local config, not the repository default). Results are
in the store: `equity_snapshots`, `fills`, `ledger_entries` and `alerts`.
`trader report` writes the status report.

## Contents

- [Architecture](#architecture)
- [The daily run](#the-daily-run)
- [The owner gate](#the-owner-gate)
- [Trading strategies](#trading-strategies)
- [Risk controls](#risk-controls)
- [Validation](#validation)
- [Getting started](#getting-started)
- [Commands](#commands)
- [Development](#development)
- [API keys](#api-keys)

## Architecture

The workspace has 20 crates in layers. A crate depends only on crates in a
lower layer.

```mermaid
flowchart TB
    subgraph L5["Entry point"]
        cli["cli<br/>(trader binary)"]
    end
    subgraph L4["Workflows"]
        live["live<br/>daily run cycle"]
        shadow["shadow<br/>replay and sign-off"]
        validate["validate<br/>overfitting, cross-check"]
    end
    subgraph L3["Simulation"]
        engine["engine<br/>event backtest"]
        vector["vector<br/>vectorised check"]
        data["data<br/>ingest, capture"]
        ops["ops<br/>alerts, status"]
    end
    subgraph L2["Domain"]
        strategy["strategy<br/>signals, risk estimates"]
        portfolio["portfolio<br/>sizing, order plan"]
        risk["risk<br/>pre-trade checks, halts"]
        stats["stats<br/>Sharpe, DSR, PBO"]
        alpaca["alpaca<br/>HTTP client"]
        store["store<br/>SQLite"]
    end
    subgraph L1["Foundation"]
        core["core<br/>types, money"]
        calendar["calendar<br/>sessions, schedule"]
        config["config<br/>TOML config"]
        gate["gate<br/>owner stages"]
    end

    cli --> live & shadow & validate & data
    live --> engine & data & ops & alpaca & gate & risk & store
    shadow --> engine & data & store
    validate --> engine & vector & stats & data
    engine --> strategy & portfolio & risk & calendar
    data --> alpaca & store
    ops --> store
    strategy --> core & calendar
    portfolio --> core
    risk --> core
    vector --> core
    store --> core & calendar
    alpaca --> gate
    config --> core
```

Test-only crates:

- `mock-alpaca` is a local HTTP server that imitates the Alpaca paper and data
  APIs. It has fault hooks: reject the nth request, keep an order but return an
  error, deny a feed, and answer with malformed bodies.
- `archtest` holds architecture tests: allowed dependencies, banned patterns,
  licences, and that every HTTP client sets a timeout.

The same `engine` and `strategy` code makes every decision, in the backtest,
the dry run, paper trading and the shadow replay. So a backtest and a live
decision on the same data give the same orders.

## The daily run

`trader run` runs every phase that is due and is safe to repeat. A second run
on the same day sends nothing new. Each order has a client order ID built from
the strategy, the signal date and the symbol, and the run adopts an order the
broker already holds instead of sending it again.

```mermaid
sequenceDiagram
    autonumber
    participant T as trader run
    participant G as gate
    participant A as Alpaca
    participant S as store
    T->>G: stage allows trading read?
    T->>A: clock, calendar
    T->>S: sync calendar
    T->>A: daily bars up to the last complete session
    T->>S: ingest bars
    T->>A: asset flags (tradable, shortable)
    Note over T,S: paper and first-order stages only
    T->>A: order status, fill activities
    T->>S: settle fills into the paper ledger
    T->>A: positions, account, orders
    T->>S: reconcile; halt on a break
    T->>S: equity snapshot
    T->>S: check daily-loss and drawdown halts
    alt a rebalance is due
        T->>S: decision: signals, weights, order plan
        T->>A: submit orders (risk-checked, gate-authorised)
    end
```

Rebalances are monthly. The signal date is the last session of a month and the
trade date is the next session. The first rebalance on a fresh book trades at
once, however late it is. After that a rebalance more than
`max_rebalance_delay_sessions` late is skipped and an alert is raised. Inside
`min_minutes_before_close` of the close the run defers and writes nothing.

## The owner gate

The owner file, `~/.config/paper-trader/owner.toml`, sets the stage. Each
stage allows more. The program refuses an owner file inside the repository.

```mermaid
stateDiagram-v2
    [*] --> backtest
    backtest --> ingest: owner sets stage
    ingest --> dry_run: calendar and bars loaded
    dry_run --> first_order: account flat confirmed,\n[first_order] approved
    first_order --> paper: first order sent,\nstrategy allowlisted
    paper --> paper: daily runs

    backtest: backtest\nno broker access
    ingest: ingest\nread data, no orders
    dry_run: dry_run\nrecord decisions, send nothing
    first_order: first_order\none approved order only
    paper: paper\nfull strategy on the paper account
```

`trader gates` prints the 13-item checklist and what is still pending. Kill
switches work in every stage: `trader halt set`, `trader cancel-open --yes`
and `trader flatten --yes`.

## Trading strategies

### `tsmom-v1`: time-series momentum

This follows Moskowitz, Ooi and Pedersen (2012), "Time Series Momentum". Each
instrument is judged against its own past, not against the other instruments.
An instrument that beat cash over the look-back is held long. One that lagged
cash is held short.

**1. Signal.** On each month-end signal date `t`, for each symbol and each
look-back of `k` months:

```
excess_k = (P_t / P_{t-k} - 1) - (RF_t / RF_{t-k} - 1)
signal   = mean over k of sign(excess_k)        in [-1, +1]
```

`P` is the dividend- and split-adjusted close, read at month-end sessions. `RF`
is the risk-free proxy, `BIL` (a 1–3 month T-bill ETF). With the default single
look-back of 12 months the signal is +1, 0 or −1. A symbol without enough
history is marked ineligible and gets no position.

**2. Risk.** Each symbol's volatility and the covariance matrix come from daily
simple returns of adjusted closes. They are exponentially weighted with a centre of mass of 60 days,
use 126 to 504 observations, and are annualised with 261 days.

**3. Sizing.** Positions are inverse-volatility weighted, then the whole book is
scaled to a volatility target:

```
u_i = signal_i / vol_i
w_i = u_i * target_vol / sqrt(u' C u)
w_i = clamp(w_i, -max_weight, +max_weight)
if sum |w| > max_gross: scale every w down by the same factor
round each w to 6 places
```

- A short in a symbol that Alpaca marks as not shortable is set to zero before
  scaling.
- If any volatility or covariance cannot be measured, every weight is zero: the
  strategy takes no position on risk it cannot measure.

**4. Orders.** The target is weight × equity ÷ price, cut to whole shares. The
order plan moves each position from its current size to its target:

- Leg 1 holds sells, then buys.
- An order never takes a position through zero. A flip from long to short is
  split into a close in leg 1 and an open in leg 2.
- Leg 2 is sent only after leg 1 settles.

| Parameter | Default | Config key |
| --- | --- | --- |
| Look-back | 12 months | `strategy.lookback_months` |
| Risk-free symbol | `BIL` | `strategy.risk_free_symbol` |
| Volatility centre of mass | 60 days | `strategy.vol_com_days` |
| Volatility observations | 126–504 | `strategy.vol_min_obs`, `strategy.vol_max_obs` |
| Volatility target | 10% a year | `sizing.target_vol` |
| Largest weight | 10% | `sizing.max_weight` |
| Largest gross exposure | 100% | `sizing.max_gross` |

**Universe.** The repository default (`config/paper-trader.example.toml`) holds
37 ETFs across six asset classes: equity, treasury, credit, commodity, currency
and real estate. Time-series momentum works best across asset classes, because
the trends are less correlated. The universe is a config list: each entry has a
`symbol`, an `asset_class` and `shortable`.

### `bh-volscaled-v1`: benchmark

A buy-and-hold benchmark: long every instrument that has a price, sized with the
same volatility scaling. `trader validate benchmark` compares a strategy run
with it, so a result can be judged against simply holding the universe.

### Adding a strategy

A strategy implements the `Strategy` trait in `crates/strategy`. It provides an
`id`, a canonical parameter string, and `signals(universe, asof, history)`
returning a signal in [−1, +1] per symbol. Sizing, risk checks, orders and the
live cycle are shared. A strategy trades on paper only when its ID is in the
owner file's `strategy_allowlist`.

## Risk controls

**Before each order** (`risk::check_orders`), an order is rejected:

- with `NoEquity` when equity is zero or below;
- with `OrderNotional` when it is above `max_order_notional` ($25,000);
- with `WeightCap` when the resulting position is above `max_weight` of equity
  (orders that reduce a position are exempt);
- with `Gross` when the batch takes gross exposure above `max_gross`. In an
  over-gross batch, only orders that reduce the position left by the approved
  orders before them are approved.

Rejections are listed in input order, and arithmetic overflow rejects the order
instead of wrapping.

**During a run**, trading halts and an alert is raised on any of:

- a daily loss of 3% or more (`risk.daily_loss_limit`);
- a drawdown of 15% or more from the peak (`risk.max_drawdown`);
- a reconciliation break, where positions or cash at Alpaca differ from the
  paper ledger by more than `risk.cash_tolerance`;
- an order at Alpaca that the program did not send.

A halt stays until the owner clears it with `trader halt clear`.

**Alerts** are logged, stored in the `alerts` table, and posted to
`alert_webhook_url` when one is set.

## Validation

Before a strategy goes to paper, and while it runs there:

| Check | Command | What it guards against |
| --- | --- | --- |
| Cross-check | `trader backtest crosscheck` | The event engine and an independent vectorised calculator must give the same equity. |
| Deflated Sharpe Ratio | `trader validate dsr` | A Sharpe ratio that only looks good because many variants were tried. |
| Probability of backtest overfitting | `trader validate pbo` | Combinatorially symmetric cross-validation over the trial runs. |
| Benchmark | `trader validate benchmark` | No edge over buy-and-hold. |
| Shadow sign-off | `trader signoff report` | Paper results replayed through the engine: decisions must match and slippage stay in bounds over at least 63 sessions, 3 rebalances and 30 fills. |

Backtest costs are bid-ask spread, fees, market impact and borrow cost for
shorts.

## Getting started

```sh
# 1. Config: copy outside the repo and edit.
mkdir -p ~/.config/paper-trader
cp config/paper-trader.example.toml ~/.config/paper-trader/paper-trader.toml
#    On Alpaca's free data plan set  data.feed = "iex"  and add
#    [cost.research] impact_coeff = 0   (IEX has no consolidated volume).
export PT_CONFIG=~/.config/paper-trader/paper-trader.toml

# 2. Owner file: start at ingest.
printf 'stage = "ingest"\n' > ~/.config/paper-trader/owner.toml

# 3. Keys: see "API keys" below, then load data.
export PT_SECRETS_FILE="$PWD/config/.secrets.toml"
cargo run -p pt-cli -- calendar sync
cargo run -p pt-cli -- data ingest

# 4. Backtest and validate.
cargo run -p pt-cli -- backtest run
cargo run -p pt-cli -- backtest crosscheck

# 5. Walk the stages; trader gates shows what is pending.
cargo run -p pt-cli -- gates
```

Then work through the stages in the owner file: `dry_run`, then `first_order`
with a `[first_order]` approval, then `paper`. `config/owner.example.toml`
lists every field.

**Scheduling.** `deploy/cron.example` and the launchd plist in `deploy/launchd/`
run `trader run --if-due` every 15 minutes on weekdays. A run with nothing due
does nothing.

## Commands

| Command | Does |
| --- | --- |
| `trader config check` | Validate the config and print its hash |
| `trader gates` | Show the stage and the owner checklist |
| `trader doctor` | Smoke-test the account and the data plan |
| `trader calendar sync` | Fetch the trading calendar |
| `trader data ingest` / `data check` | Fetch daily bars / report gaps |
| `trader universe verify` | Check every universe symbol at the broker |
| `trader backtest run` / `crosscheck` | Backtest / compare the two engines |
| `trader validate dsr` / `pbo` / `benchmark` | Overfitting and benchmark statistics |
| `trader run [--if-due]` | Run the daily cycle |
| `trader status` / `report` | Heartbeat check / status report |
| `trader halt status` / `set` / `clear` | Inspect or change halts |
| `trader cancel-open --yes` | Cancel every open order |
| `trader flatten --yes` | Close every position |
| `trader signoff report` | Write the shadow sign-off report |
| `trader capture --out DIR` | Store redacted broker responses as test fixtures |

## Development

```sh
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

CI (`.github/workflows/ci.yml`) runs these jobs:

- formatting, clippy and the full test suite;
- a per-commit step check;
- coverage;
- a dependency audit (`cargo deny`);
- a secret scan (`gitleaks`);
- mutation testing of the order path (`cargo mutants`).

Design documents are in `docs/design/`. The most recent design is
`docs/design/codebase-audit/`. It covers the architecture, the requirements and
a plan of small, reviewed steps.

The tests in `crates/alpaca/tests/` and `crates/mock-alpaca/tests/` check the
parsers and the mock against real Alpaca responses. Those responses are stored,
with keys and account numbers redacted, in
`crates/alpaca/tests/fixtures/captured/`.

## API keys

Bring your own Alpaca paper trading keys. Copy the template to a hidden file
that git ignores, fill it in, and point the binary at it:

```sh
cp config/secrets.example.toml config/.secrets.toml
chmod 600 config/.secrets.toml        # the binary refuses a readable file
$EDITOR config/.secrets.toml          # set key_id and secret_key
export PT_SECRETS_FILE="$PWD/config/.secrets.toml"
```

Never commit `config/.secrets.toml`. Exporting `APCA_API_KEY_ID` and
`APCA_API_SECRET_KEY` works too and takes precedence over the file.
