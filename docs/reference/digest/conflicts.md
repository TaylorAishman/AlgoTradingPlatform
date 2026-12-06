# Conflicts

Recorded, not resolved. Kinds: contradiction, ambiguity, undefined.

| ID | Items | Kind | Statement |
| --- | --- | --- | --- |
| K01 | S1-C05 | contradiction | S1 L47 says "Six families account for most published systematic returns", but the strategy-family table at L51-57 has seven rows (trend, value and cross-sectional momentum, carry, pairs trading, statistical arbitrage, low risk, volatility management). |
| K02 | S1-C01 | contradiction | S1 L7 says the review is "followed by three implementation sections and a roadmap", but S1 has four "Technical implementation" sections (L201 architecture, L220 Rust-first stack, L290 data, engines and frameworks, L315 paper trading and validation). |
| K03 | S1-C23 | ambiguity | S1 L183 says "the first five are finance-specific" of the eleven open texts; the sixth row, Hasbrouck's Securities Trading (S1-D38), is also finance-specific, and S1-R05 lists it in the top-ten reading, so which texts are "worth reading in full" is unclear. |
| K04 | S1-R50, S1-R51, S1-C27, S1-R52, S1-R63, S2-R03 | contradiction | S1 L292 (S1-R63) says adopting an existing engine saves the hardest work and home-built systems fail; S1 L224/L231/L233 (S1-R51, S1-C27, S1-R52) present a thin own engine as a fitting option; S2-R03 fixes "The team writes its own engine." S1-R50 says the Rust-first section wins over the "Python-leaning choices" of L290 onward, but it is unclear whether the adopt-an-engine advice is one of those choices. |
| K05 | S1-I06, S1-I21, S1-R50, S2-R05 | contradiction | Ledger database: S1 L242 (S1-I06) says sqlx with PostgreSQL or SQLite; S1 L309 (S1-I21) says PostgreSQL; S2-R05 fixes SQLite. S1-R50 does not say whether a database choice counts as "Python-leaning". |
| K06 | S1-R52, S1-R87, S1-C32, S2-R04 | contradiction | S1 offers Nautilus with an Interactive Brokers paper account or a thin engine with Alpaca (S1-R52), and Phase 4 connects to "Alpaca or IBKR paper" (S1-R87); S2-R04 fixes Alpaca paper trading as the venue. |
| K07 | S1-R83, S2-R06 | contradiction | S1 Phase 2 (S1-R83) runs time-series momentum on "a small set of liquid ETFs"; S2-R06 fixes the first strategy as time-series momentum on "a wide set of instruments". |
| K08 | S1-R82 | undefined | Phase 1 exit check "your momentum series tracks the Kenneth French series closely" gives no metric or tolerance for "closely". |
| K09 | S1-R84, S1-R61 | undefined | Phase 2 exit check "results agree with a second engine once costs are switched on" gives no metric or tolerance, and S1-R61 leaves the second engine open (Nautilus or Barter). |
| K10 | S1-R75, S1-R04 | undefined | Validation step 5 pass condition "a small, unbiased difference" between paper and shadow-backtest daily returns has no threshold or bias test. |
| K11 | S1-R21, S1-R26, S1-R85 | undefined | The four risk controls (portfolio volatility target, per-position and gross exposure caps, fractional Kelly sizing, drawdown limit) have no values: no target volatility, cap sizes, Kelly fraction or drawdown level. S2-D02 assigns risk limits to the team. |
| K12 | S1-R80, S1-R88, S1-X16 | contradiction | S1-R80 says each of the five phases ends "in a check that can fail", but Phase 5 (L347) states no exit check. |
| K13 | S1-C22, S1-C20, S1-D30, S2-C18 | ambiguity | S1 L179 says "the benchmark above found same-model runs differing only by seed ended 5.2 points apart"; the referent of "the benchmark above" is unclear (Look-Ahead-Bench, S1-D30, is the only benchmark named; S2-C18 attributes the 5.2-point finding to Wang (2026), S1-C20), and "points" has no unit. |
| K14 | S2-I03, S2-R30 | undefined | The bars endpoint parameters for feed selection and for split and dividend adjustment are not documented in the source; S2 lists them as to verify. |
| K15 | S2-C25, S2-C28, S2-F01, S2-C19, S1-R66 | ambiguity | Alpaca history starts in 2016 (about ten years), which S2-C28 calls short for a 12-month lookback; S1-R66 says to use the paper broker's data first and a paid vendor only when history is lacking, and the sources do not say whether ten years is enough. |
| K16 | S2-X06, S2-R31 | undefined | Fractional shares limited to market orders with day time-in-force is LISTING from older docs and "may be outdated"; current behaviour is unknown. |
| K17 | S2-I08, S2-R32, S2-I07 | undefined | The `trade_updates` stream framing (binary frames on paper, text frames on data) is LISTING only, and the message schema is not given. |
| K18 | S2-R16, S2-R17, S1-R66, S2-C23 | ambiguity | Paper-only accounts receive and use only IEX market data (S2-R16, OPENED), while paper fills use the latest full-market SIP quote regardless of plan (S2-R17, LISTING); with S1-R66 "the feed you paper trade on should be the feed you backtest on", which feed that is (IEX or SIP) is unclear. |
| K19 | S1-R31, S1-R75, S2-R13, S2-R14 | ambiguity | S1-R31 requires backtest costs to include borrow, and the shadow backtest is compared with paper returns (S1-R75), but paper charges no borrow fees (S2-R14) and does not simulate dividends or regulatory fees (S2-R13); the sources do not say whether the shadow backtest models these. |
| K20 | S1-R26, S1-R24, S2-F02, S2-F01 | ambiguity | S1-R26 says use HAR on realized volatility (realized volatility from intraday returns, S1-R24) in the volatility target; S2-F02 gives the paper's ex ante volatility as an EWMA of squared daily returns (60-day center of mass, annualized with 261). The sources do not say which estimator sizes the first strategy. |
| K21 | S1-C06, S2-F01 | ambiguity | S1-C06 says an instrument's own past 12-month return predicts its "next return"; S2-F01 says past 12-month "excess return" predicts its "next-month return". Raw vs excess return and the holding horizon differ between the two statements of the same paper. |
| K22 | S1-C31, S2-R16, S2-C22 | ambiguity | S1-C31 says Alpaca paper comes "with free market data"; S2 says paper-only accounts get IEX data only (S2-R16) and full-exchange data costs $99 per month (S2-C22). S1 does not say the free data is IEX only. |
| K23 | S127-F02, S127-F03, S127-C005, S122-F04, S122-F05, S122-C20, S111-C004, S130-C002, S48-C02, S115-F09, S115-F10, S115-C06, S131-F03, S131-C014, S126-F04, S126-C017, S2-F02 | ambiguity | Exponential volatility kernels are parameterised four ways: S127 sets the centre of mass δ/(1−δ) = 60 days, S131 prints δ = 0.98 for the same 60-day centre, S122 uses half-lives of 10 to 90 days (270-day warm-up), S48 says "60-day span", S111 and S130 say "60-day exponentially weighted" without naming span, half-life or centre of mass, and S115 uses an EMA with α = 1 − 2/(τ+1), τ_σ = 10, scaled by γ = 1.05. The same "60" gives different decay rates under each convention. |
| K24 | S127-F02, S126-F04, S131-F03, S122-F05, S76-F05, S139-F04, S82-F05 | ambiguity | Volatility estimators disagree on demeaning: S127, S126 and S131 subtract an exponentially weighted mean return r̄_t, S122 uses "a stated zero mean (i.e., based on squared returns)", S76 and S82 sum raw squared daily returns, and S139 eq.(2) subtracts the in-window mean. |
| K25 | S76-F05, S139-F04, S139-C004, S82-F05, S142-C10, S142-C12, S132-D07, S137-F12, S137-F16, S137-C10, S138-X06, S138-X07, S127-F02 | ambiguity | Volatility look-back windows range from 22 days (S139, S82) and 126 sessions (S76) through exponential kernels with a 60-day centre (S127) to rolling 3-year standard deviations (S142), an EMA of absolute monthly price changes over n = 5 months (S132), a 1,000-day power-law kernel (S137), and S138's rule that the look-back must grow with the forecast horizon ("to predict one month ahead look at the last month"). |
| K26 | S137-F16, S137-X09, S138-F30, S138-X06, S122-F04, S127-F03, S115-F09 | contradiction | S137 and S138 forecast volatility with power-law kernels (S137 also requires a trend feature R_1 that "must not be ignored"), while S122, S127 and S115 use single exponential kernels on squared or absolute returns with no trend term; the sources disagree on the estimator form the volatility target should use. |
| K27 | S122-F02, S122-R13, S127-X03, S127-C008, S127-F07, S127-F08, S131-F02, S131-F03, S131-F06, S130-F10, S126-F03, S115-F11, S137-R084 | ambiguity | Look-ahead: Lag between the volatility estimate and the return it scales: S122 uses σ_{t−2} for r_t ("known a full 24 hours ahead"), S127 text uses σ_{t−1} for time-t returns but eq.(5) prints σ_t, S131 scales r_{t,t+1} by σ_t whose i = 0 term includes day t while its regression uses σ_{t−1}, S130 uses σ_t with r_{t+1}, S115 uses σ_{t−1}, and S137 features include day t's return. Look-ahead: the one-day gap differs by source. |
| K28 | S122-C19, S111-C003, S130-C001, S76-C28, S127-C008, S127-C009, S131-F01, S142-C08, S142-C11, S139-R027, S132-R22, S115-C08 | ambiguity | Volatility targets differ in level and in what is targeted: 10% annualised portfolio (S122, S142 with correlations), 15% per asset (S111, S130), 12% for the momentum factor (S76), 40% per instrument giving about 12% realised for the equal-weighted portfolio (S127, S131), c matched to buy-and-hold volatility (S139), λ calibrated to a 1% daily P&L SD (S115) and no target (S132). |
| K29 | S127-C004, S131-C013, S126-C016, S2-F02, S130-F12, S137-X02, S48-F36, S111-C005, S130-C125, S136-F60, S76-F05, S122-R21 | ambiguity | Annualisation factors differ: 261 (S127, S131, S126), 252 (S130 √252 loss, S137 Δt = 1/252, S48 √252), a 256-day annual return offset in S111 against 252 in S130, 365/30 calendar days in S136's realised variance, 21 × daily variance for monthly scale in S76, and an unprinted factor in S122. |
| K30 | S139-F02, S139-F04, S127-F07, S122-F02, S76-F06 | contradiction | S139 scales returns by c/σ̂² (inverse variance), while S127, S122 and S76 scale by σ_target/σ (inverse volatility); S139 treats inverse volatility only as an alternative. |
| K31 | S139-R027, S139-R028, S82-C81, S82-X03, S82-R02, S82-R49, S122-C18, S122-F03 | ambiguity | Look-ahead: S139 fixes c on the full sample ("does not impact our results" for Sharpe) and S122 chooses k ex post over the full sample, while S82 estimates the scaling in real time on an expanding 120-month window and reports that volatility-managed portfolios "do not systematically outperform" unmanaged ones. |
| K32 | S126-R46, S126-C004, S127-R040, S131-F06, S132-C04, S142-R026 | contradiction | Evidence on time-series momentum conflicts: S127 and S131 report significant TSMOM from pooled regressions with time-clustered errors and S132 reports t ≈ 10 since 1800, while S126 argues the pooled t-statistics carry a "looking-forward bias" from fixed effects and finds predictability weak under bootstrap. |
| K33 | S126-C004, S122-R13, S76-F06, S139-F02, S82-R02 | ambiguity | Whether volatility scaling is a source of momentum profit is disputed: S126 says scaling is "at least partially responsible" for TSMOM profits, S122 finds scaling raises Sharpe only for risk assets with a leverage effect, S76 and S139 report gains for momentum and factors, and S82 finds no systematic real-time gain. |
| K34 | S127-C007, S127-R074, S77-X04, S96-X05, S134-D009, S134-R037, S134-R043, S75-C08, S76-D03, S104-D195, S104-D196, S118-D13, S118-R83, S140-F04 | ambiguity | Skip month: S127 time-series momentum uses the last 12 months with no skip (it skips only for cross-sectional momentum), S77 and S96 do not skip, while S134, S75, S76, S104 and S140 rank on t−12 to t−2 and S118 waits one month for volatility sorts; S134 also reports momentum outside equities is stronger without the skip. |
| K35 | S127-F07, S77-D014, S142-C07, S115-F15, S132-F01, S48-F04, S20-F08 | ambiguity | The time-series momentum signal is defined differently: sign of the 12-month return (S127), sign of the 12-month average monthly return blended with a 1-month signal (S77), equal-weighted 1-, 3- and 12-month signs (S142), a linear EMA of normalised returns with τ = 180 (S115), price minus 5-month EMA price over σ (S132) and normalised MACD (S48). |
| K36 | S127-F07, S126-F05, S20-F08, S20-R24 | ambiguity | sign(0) is handled differently: S127 does not define it, S126 sets the sign to +1 when the return is ≥ 0, and S20 eq.(5) takes x ≥ 0 as long while its text says "otherwise short". |
| K37 | S75-R05, S115-R39, S115-F22 | contradiction | S75 documents crashes and negative skew for cross-sectional momentum after bear-market rebounds, while S115 reports positive skew and convexity for time-series trend following "independently of the precise implementation". |
| K38 | S114-F04, S114-F11, S114-C07, S114-C08, S114-D062, S129-F08, S129-C206, S129-C040, S129-R021, S129-R087, S129-D034 | contradiction | Impact model form: S114 fits I/σ_D = c (Q/V_D)^δ with δ ≈ 0.489 and ⟨c⟩ = 0.842, σ_D the daily high-low range and V_D same-day volume; S129 fits MI = a + b x + c sign(x) √/x/ in bps with x = 100 × trade/DTV (percent of past dollar volume), no volatility multiplier, b = −0.13, c = 8.89 globally, and reports an empirical log-log exponent of 0.35 while calling it "close to ½". The platform's impact = notional × impact_coeff × daily_vol × √(qty/adv) matches neither normalisation. |
| K39 | S114-F11, S114-C07, S114-C17, S129-F08, S129-C206, S123-F10, S123-C172 | ambiguity | The prefactor "c" means three different quantities: S114's dimensionless c (0.842 stock level, 1.501 trader level) on vol- and volume-normalised impact, S129's c in bps per √(percent of DTV) (8.89 global, 11.21 U.S.), and S123's c in β_i = c/AD_i^λ (grand mean 0.45); the platform impact_coeff is a fourth. |
| K40 | S129-R055, S129-R009, S129-C026, S129-D025, S114-F12, S122-C22 | ambiguity | S129's MI already includes bid-ask spread and commissions, so adding a separate spread charge on top of an S129-calibrated impact double-counts; S114's impact is a mid-price change excluding fees, and S122's costs (1.0 bp equities) are per notional with no impact term. |
| K41 | S129-D020, S129-D034, S129-F15, S114-F04, S114-F10 | contradiction | Volume normaliser: S129 uses DTV as a one-year rolling average (p.9), the past six months (p.24), and a one-year median (p.35), while S114 uses same-day volume V_D; cost estimates differ with the window. |
| K42 | S123-R005, S123-R024, S123-X02, S123-C235, S123-C287, S114-F05, S114-C08, S129-R094 | contradiction | S123 calls the square-root relation "a statistical artifact" of aggregation, does not recommend the √VOL model and finds the exponent "generally below 1/2" (Ĥ mean 0.18), while S114 finds δ = 0.489 ± 0.0015 universal and S129's F-test rejects linear impact in favour of the square root. S114 and S129 measure metaorder impact; S123 measures 10-second interval volume. |
| K43 | S83-D15, S83-D16, S84-C01, S84-C02, S78-F10, S123-F08, S11-F01, S129-F08, S114-F05 | ambiguity | Impact exponent and decay across models: S83 uses linear permanent and temporary impact, S84 linear impact on a book of density q with resilience ρ, S78 a cost term σ/z/^{3/2}/V^{1/2} (square-root impact), S123 linear in order-flow imbalance, S11 and S114 square root, and S129 square root with 85% permanent impact and no resilience rate. |
| K44 | S123-R092, S123-R102, S123-C287, S129-F08, S65-F02, S65-X05 | ambiguity | S123 finds traded volume a poor impact metric once order-flow imbalance is controlled, while S129 and S65 express impact as a function of trade size over volume (S65 caps participation at ≤ 1% of ADV). |
| K45 | S139-C014, S139-C075, S129-F08, S129-C026, S122-C22, S113-C004, S86-R50 | ambiguity | Cost conventions do not convert: S139 uses 1, 10 and 14 bps with the unit of /Δw/ (one-way or round trip) unstated, S129 reports MI of 9.97 bps mean including spread and commissions, S122 charges 0.5 to 3.5 bp per notional, and S113 charges 10 bp round trip; no source gives a common conversion. |
| K46 | S118-D05, S118-C003, S136-C001, S75-D37, S129-D036, S36-I01 | contradiction | "VIX" names different series: the pre-2003 VIX is the implied volatility of a synthetic at-the-money one-month S&P 100 option (S118), the post-22-Sep-2003 VIX approximates the 30-day S&P 500 variance swap rate (S136, S75), S129's "VIX" is the monthly realised variance of a country value-weighted index, and S36 treats VIX as a traded ETF. |
| K47 | S86-R78, S86-C08, S113-R61, S113-F40, S140-F09, S140-R059, S140-R130 | contradiction | Look-ahead: Stat-arb execution timing: S86 waits one day after divergence and after crossing to avoid bid-ask bounce, S113 trades "at the closing price of that day" whose close also enters the signal, and S140's intraday contrarian uses the most recent transaction prices with no wait; S140 does not state the execution price for its daily contrarian strategy (same-close dating is stated only for monthly factor portfolios). Look-ahead risk where signal and fill share one price. |
| K48 | S86-R50, S86-C05, S86-C08, S113-C004, S113-C070 | ambiguity | Pairs and mean-reversion rules differ: S86 opens at more than 2 historical SD from a 12-month formation and closes at crossing or after 6 months, with costs absent from the rule, while S113 opens at /s/ > 1.25 on a 60-day OU fit, closes at s-score thresholds without a maximum holding period and charges 10 bp round trip. |
| K49 | S65-R49, S65-R55, S65-I12, S66-C11, S66-C07, S66-R29, S128-X05, S128-C02, S100-C080, S100-C035, S24-X003 | ambiguity | Look-ahead: training-cutoff rules differ. S24 requires the sample to start after the cutoff, S65 splits a period at the last close on or before a vendor-stated cutoff, S66 calls July-December 2024 "post-cutoff" for a model with a July 2024 cutoff, S100 accepts o4-mini whose 2024-06-01 cutoff lies inside its test period, and S128 claims look-ahead is eliminated without stating any cutoff. |
| K50 | S14-F05, S76-F02, S76-D49, S139-F04, S136-F60, S1-R24 | contradiction | "RV" means different quantities: S14 defines realised volatility as the square root of summed squared intraday returns, S76 and S139 use RV (S139 writes RV²) for the sum of squared daily returns, and S136's RV_{t,t+30} is annualised realised variance (365/30) over the next 30 calendar days. |
| K51 | S125-R041, S109-D12, S109-C40, S119-D16 | contradiction | Sharpe ratio definitions differ: S125 (KMZ) divides by the uncentered second moment "without loss of generality", S109 divides by the variance and attributes SR_max 0.38 vs 0.35 to that choice, and S119 does not print a Sharpe formula. |
| K52 | S50-R31, S50-X07, S109-X07, S109-X08, S109-C42, S125-R041 | contradiction | S50 summarises KMZ as "use the largest approximating model" with gains even when data are scarce, while S109 finds the T = 12 Sharpe of about 0.30 "cannot plausibly be attributed to the virtue of complexity" and that small T limits what large P can learn. |
| K53 | S104-C007, S104-C011, S119-X06, S124-C07, S10-C138 | ambiguity | Evidence thresholds differ and no source relates them: S104 imposes t ≥ 3 (after Harvey, Liu and Zhu), S119 deflates the Sharpe threshold as the number of trials grows and rejects fixed cut-offs, and S124 calls PBO > 0.05 "customary" for rejection. |
| K54 | S119-X05, S124-R14 | ambiguity | S119 says PBO "requires a large amount of information", while S124 says it "only requires time series of backtested performance". |
| K55 | S9-R27, S9-R45, S124-R01, S124-X03 | ambiguity | S9 requires strict walk-forward or hold-out evaluation, while S124 calls hold-out "clearly inadequate for small samples" and blind to the number of trials. |
| K56 | S118-C128, S104-C302, S104-C050, S104-D350 | contradiction | Idiosyncratic volatility anomaly size: S118 reports a high-minus-low FF-3 alpha of −1.31% and raw −1.06% per month (t −3.10), while S104's replication gets −0.51% (t −1.62) with NYSE breakpoints and value weights; S104 also uses no waiting month and a 15-day minimum against S118's > 17 daily observations. |
| K57 | S113-D53, S113-D54, S113-C133, S140-R191, S140-X15, S140-X19, S140-C046 | contradiction | August 2007: S113's sector view singles out Technology and Consumer stocks against Financials and Real Estate, while S140 places the epicentre of the losses in the financial sector; S113 says the Khandani-Lo simulation used 4+4 leverage (S113 itself 2+2), while S140 reports all its returns at Reg-T 2:1. |
| K58 | S1-F04, S136-F60, S136-C001 | ambiguity | S1 cites Carr and Wu (2009, RFS) for the variance risk premium, but the reference document S136 is the 27 May 2004 working paper; numbers may differ between versions. |
| K59 | S121-R160, S101-R120 | contradiction | The Spooner et al. market-making reward is described as "asymmetrically" dampened PnL in S121 and as "symmetrically dampened" PnL in S101. |
| K60 | S121-F12, S121-C21, S121-C22, S101-D027 | contradiction | S121 gives the discount rate as γ ∈ [0, 1) and then says γ = 1 "can be appropriate", while S101 uses γ ∈ (0, 1). |
| K61 | S97-F78, S97-R111, S97-R69, S135-X07, S135-R024 | contradiction | S97 describes Longstaff-Schwartz as regressing the continuation value C_t(S_t) on basis functions across paths, while S135 regresses realised discounted cash flows on in-the-money paths only and warns that discounting the maximum of exercise and estimated continuation value "could be severely upward biased". |
| K62 | S83-R78, S83-F31, S84-C01, S84-C02, S101-F72 | ambiguity | Symbol clash: in S83 (Almgren-Chriss) λ is risk aversion and κ the urgency in the sinh solution (θ = 1/κ), in S84 (Obizhaeva-Wang) λ is permanent impact and κ = 1/q − λ the temporary part, and in S101 γ is permanent impact and λ risk aversion. The symbols must not be equated across sources. |
| K63 | S112-D09, S112-D11, S93-D15, S93-R27, S98-F08, S98-F02, S103-D12, S103-C01, S116-F05, S116-D09 | ambiguity | Symbol clash for temperature and discount: temperature is α in S112 (SAC), γ in S93 and S98, λ in S103, and the entropy weight is β in S116 (TD-MPC2, where α weights Q); discount is γ in S112 and S116, β in S93 and S98, and ρ in S103. |
| K64 | S114-F05, S114-F03, S114-F09, S123-C002, S123-F10, S123-F08, S123-F07, S129-F08, S129-F11, S84-F16, S83-D30 | ambiguity | Symbol clash in impact papers: δ is the impact exponent in S114 but the tick size in S123; λ is Kyle's slope in S114, the depth exponent in S123, S129's square-root TAQ coefficient ("Kyle's lambda"), S83's risk aversion and S84's permanent impact; β is S114's volume tail exponent but S123's impact coefficient; D is depth per level in S123 but price displacement in S84; c differs in S114, S123 and S129. |
| K65 | S85-D03, S85-D08, S85-F04, S32-F21, S32-F43, S1-D19 | ambiguity | CVaR level convention: S85 defines β-CVaR as the expected loss above β-VaR with β ∈ (0, 1) a high probability (e.g. 0.99), while S32 sets α ∈ (0, 1) and calls the measure "average value at risk at level 1 − α" and also "99%-CVaR"; the same number can name the tail or its complement. |
| K66 | S76-C29, S122-R13, S139-X01, S82-X09, S82-C60, S75-F09 | ambiguity | Leverage caps on volatility-scaled weights differ or are absent: S76 reports weights from 0.13 to 2.00 with no cap, S122 states no cap or floor, S139 caps at 1 or 1.5 in its utility test, S82 caps /y_t/ ≤ 5, and S75's dynamic weight has no stated cap. |
| K67 | S138-R073, S138-R074, S138-R075, S14-F06, S74-D04 | contradiction | S138 concludes that long memory in volatility is spurious under the RFSV model, while S14 (HAR-RV) and S74 build forecasts on long-memory-like persistence in realised volatility. |
| K68 | S137-R005, S138-C001, S138-R073 | ambiguity | Two volatility models: S138 says log-volatility is rough with H ≈ 0.1, while S137 reproduces the Hurst estimates with a 4-factor Markovian path-dependent model; the sources do not agree on which mechanism produces the measured roughness. |
| K69 | S130-C126, S130-C040, S130-C041, S130-C042, S111-C006, S48-C05 | contradiction | MACD timescale pairs differ: S130 lists {(8,24),(16,28),(32,96)} in its feature list but (8,24),(16,48),(32,98) in Exhibit 6, S111 prints (16,28), and S48 uses S ∈ {8,16,32}, L ∈ {24,48,96}. |
| K70 | S41-F16, S48-F09 | contradiction | S41 and S48 say multiple MACD signals are "averaged" but both print a plain sum Σ_k over three timescales. |
| K71 | S130-C001, S127-C008 | ambiguity | S130 targets 15% "for consistency with previous works [1, 8, 9]", where [1] is Moskowitz-Ooi-Pedersen (S127), which sizes each instrument at 40% annualised volatility. |
| K72 | S114-D066, S114-F06, S133-D03, S133-R04 | ambiguity | "Universal" means a scaling-law exponent independent of stock or trader in S114, but a single pooled forecasting model trained across stocks in S133. |
| K73 | S65-F02, S65-F11, S65-C49 | ambiguity | S65 uses three cost conventions: the benchmark cost 5 bp + gap/10 + vol × √participation, 5 bp per side for intraday trades, and a 2.7 bp break-even; they are not interchangeable. |
| K74 | S3-D04 | undefined | S3 defines the S(3)-U(3) notation only by example. |
| K75 | S4-R59, S4-F06 | contradiction | S4 text keeps "the last N data points", but the code keeps the first `lookback` prices. |
| K76 | S4-D16, S4-C15, S4-C16, S4-C17, S4-C20 | contradiction | S4 defines greed as a "proportion" of available liquidity, but the experiments and Figure 6 use g = 1.3 and g = 1.9; "near the spread" is undefined. |
| K77 | S4-C06 | undefined | The "b" in S4 Figure 4 panel titles ("Background Traders (b=0.01)") is never defined. |
| K78 | S4-D13, S4-R67 | undefined | S4 does not give the prior/oracle mixing rule or the observation noise model. |
| K79 | S4-R64, S4-R69 | undefined | S4 does not give the jitter distribution behind "approximately F". |
| K80 | S4-I21, S4-I42, S4-F04 | undefined | S4 does not give the functional form of the latency jitter model. |
| K81 | S4-F05, S4-C12 | ambiguity | S4's "average price per share" is not defined; the worked example fits a volume-weighted average but the text does not say so. |
| K82 | S4-R32, S4-R48, S4-I15, S4-I16 | ambiguity | S4 says agents subclass agent.Agent in one place and FinancialAgent in another. |
| K83 | S4-C23 | undefined | The greed values used for S4's profit-per-share figures are not stated. |
| K84 | S8-F09, S8-D19 | contradiction | S8 eq.9 sums rewards over t' = t+1 to ∞, while its Bellman definition is one-step. |
| K85 | S8-F02, S8-D02 | undefined | S8 gives the limiting portfolio variance in terms of σ_i² with no weighting scheme. |
| K86 | S8-F04, S8-F03 | contradiction | S8 uses n for the maximum number of held assets in one formula and for the total number of assets in another. |
| K87 | S8-F03 | contradiction | S8's "Unconstrained" portfolio definition contains constraints. |
| K88 | S8-C03, S8-C04, S8-C05, S8-C06, S8-F14, S8-F15, S8-F16, S8-I05, S8-I06 | contradiction | S8 Table 2 values do not follow the Table 1 formulas if annualised (AONS Sharpe 1.1459 vs about 14.3 implied; Calmar 0.8291 vs 0.96; Sortino about 14.7 implied vs 1.7244), and std(R) and DD labelled annualised (about 0.015) look daily. |
| K89 | S8-I09, S8-D33 | contradiction | S8 reports Avg+ and Avg− as negative and MDD as negative while Calmar is positive. |
| K90 | S8-I08 | undefined | S8 defines %+ve but Table 2 has no such column. |
| K91 | S8-F17 | undefined | S8's differential Sharpe ratio gives no EMA decay or initial A_t, B_t. |
| K92 | S8-R31, S8-X12, S8-C02, S8-D31, S8-X09 | undefined | S8 does not disclose costs, cash handling, tickers or the AONS architecture (proprietary). |
| K93 | S8-D22 | undefined | S8's head and tail maps are undefined. |
| K94 | S8-F06 | ambiguity | S8 calls w_{i,t+j} a column vector though it is one entry. |
| K95 | S8-D17, S8-F07, S8-I12 | contradiction | S8's action space spans n assets, but Figure 6 shows cash as a 12th component. |
| K96 | S8-D13 | ambiguity | S8 uses the symbol O for both the observable-factor set and the observation function. |
| K97 | S7-C09, S7-C25, S7-C26, S7-C27, S7-C28, S7-C01 | contradiction | S7 states Wiki Pageviews is about 300B time points, but the Table 1 rows sum to about 374.5B, and the corpus is called O(100B). |
| K98 | S7-C12, S7-C15, S7-C18 | contradiction | S7 says hourly and 15-minute Electricity are used, but Table 1 has only hourly; Favorita appears in Table 1 but not in the §5 text. |
| K99 | S7-C116 | contradiction | S7 says TimesFM is best on ETT, but Table 5 averages give PatchTST(ZS) 0.35 < TimesFM 0.36. |
| K100 | S7-C33, S7-C104, S7-C105, S7-C106 | contradiction | S7 Figures 2a/4a show a PatchTST bar of about 0.72/0.81, while Table 4 PatchTST(ZS) has GM 1.0557/2.1419 and no other PatchTST row, though p.15 says Table 4 is behind Figure 2a. |
| K101 | S7-C123 | undefined | S7 does not explain the asterisk on llmtime(ZS)*. |
| K102 | S7-C106 | contradiction | S7 lists tourism monthly twice with different values (32 and 64). |
| K103 | S7-R17, S7-F10 | ambiguity | S7's padding position conflicts with where masking starts. |
| K104 | S7-R19 | ambiguity | S7 does not say whether normalisation statistics come from the first patch or the whole context. |
| K105 | S7-D05, S7-I01 | ambiguity | S7 writes the context length as C in one place and L in another. |
| K106 | S7-C126 | ambiguity | S7 uses p for both the ARMA order and input_patch_len. |
| K107 | S7-C47 | contradiction | S7 says "both models" while Figure 3c compares five patch lengths. |
| K108 | S7-C44 | ambiguity | S7 Figure 3b caption says "original test set" while §6.2 says "original rolling validation task of the ETT test sets". |
| K109 | S7-R18, S7-C123, S7-C124, S7-C125, S7-R71 | contradiction | S7 §5 lists step functions and exponential trends with change-points among synthetic generators, but A.8 lists only piece-wise linear, ARMA, sine and cosine. |
| K110 | S7-C127, S7-C77 | contradiction | S7 A.9 says TimesFM "attains the best MAE" on Air Passengers, but Table 3 gives TimesFM(ZS) 62.51 vs ARIMA 24.03 and llmtime(ZS) 34.37. |
| K111 | S5-F03 | undefined | S5 gives no rule for a zero excess return and does not say whether returns are compounded or summed. |
| K112 | S5-F04, S5-F05, S5-C06 | undefined | S5 does not state the per-position volatility estimator (the three-year covariance covers the portfolio only). |
| K113 | S5-F11 | undefined | S5 omits the bond duration scaling formula. |
| K114 | S5-F12 | undefined | S5 does not say how the 2% management fee is spread monthly. |
| K115 | S5-F07 | undefined | S5 does not report the smile polynomial coefficients. |
| K116 | S5-F13, S5-C102, S5-C104, S5-C108, S5-C110 | contradiction | S5 Exhibit B1 cost multipliers do not match the stated rounding (equities 0.34 vs 0.36, commodities 0.58 vs 0.60). |
| K117 | S5-I02, S5-I11, S5-I06, S5-C04 | ambiguity | S5 names markets inconsistently between Exhibit 3, Exhibit A1 and Appendix A (the U.S. long bond is 20-Yr, 30-Yr and "U.S. long bond"; "EUR NOD"; TSX/TSE), and Appendix A says "10 currencies" for 12 pairs without a construction rule. |
| K118 | S5-C85, S5-C89 | undefined | S5 does not state the Group 1/Group 2 and quintile order in Exhibits 9 and 10 or the sign of "Difference" (Group 2 minus Group 1); the Exhibit 9 note mixes regimes. |
| K119 | S5-C85, S5-C89 | contradiction | S5 p.9 says Panel B considers bull vs bear markets, but bull/bear is a row in both panels. |
| K120 | S5-C122, S5-C123, S5-C124, S5-C125, S5-C126, S5-C06 | ambiguity | S5 Exhibit A1 bars end about 2014 while the sample runs to the end of 2016. |
| K121 | S6-F14, S6-F13 | contradiction | S6 writes cay with β_a a_t in one place and β_w w_t in eq.4. |
| K122 | S6-F20 | undefined | S6 eq.8 leaves the upper limit N undefined and writes se(d̄) without a square root. |
| K123 | S6-C005, S6-C022 | contradiction | S6 reports 46 of 51 regressions in one place and 49 of 54 in another. |
| K124 | S6-C027, S6-C429 | contradiction | S6 Figure 1 plots cumulative values while the text reads 0.2 as "20bp per year". |
| K125 | S6-C026, S6-C428 | ambiguity | S6 draws the band at ±2 SD (McCracken) but reads it as 95% DM levels. |
| K126 | S6-C023, S6-I27 | undefined | S6 uses "dfs" and "tb" without definition (dfr/tbl elsewhere). |
| K127 | S6-I22, S6-C217, S6-C061, S6-C218, S6-C062 | contradiction | S6 Table 4A is said to equal Table 1A, but its b/m and ntis rows differ. |
| K128 | S6-I21, S6-I24, S6-I26 | ambiguity | S6 table captions put gray stars "on dRMSE", but the stars print next to DM statistics, and Table 3 has none. |
| K129 | S6-C434, S6-C329, S6-C328, S6-C363 | contradiction | S6 calls quarterly tms significant, against Table 7A. |
| K130 | S6-C435, S6-C342, S6-C362 | contradiction | S6 text gives ntis as 4 × 0.11 against 0.092/0.075 in the table, and Panel C ltr dRMSE 0.018. |
| K131 | S6-C437, S6-C392 | contradiction | S6 says the 3-year e/p underperforms, but its dRMSE is 0.223. |
| K132 | S6-C024, S6-C132 | contradiction | S6 counts four annual outperformers, but b/m is never positive and dfy is omitted. |
| K133 | S6-C035 | ambiguity | S6 counts 41 of 51 by dRMSE and 44 of 57 by dMAE. |
| K134 | S6-C018, S6-C070, S6-C085 | contradiction | S6 calls a result not significant while Table 1 "all" R² is 1.36**. |
| K135 | S6-I21 | ambiguity | S6 forecasts begin in 1968 while the ms rows begin in 1970. |
| K136 | S10-C026, S10-C049, S10-D055 | contradiction | S10 §4.4 says "For our main results, we set both α_w and α_d at 5%", but §4.6 sets α_d = 1% for the main results. |
| K137 | S10-C013, S10-C527, S10-C007, S10-X07 | contradiction | S10 Table 1 counts 202 individual factors, but Table 6 numbers individual factors up to 203, and 113 common plus 202 individual does not give 316. |
| K138 | S10-C027, S10-C039 | contradiction | S10 Table 4 caption gives the Bonferroni threshold as "0.05%", while the worked example uses 0.5% (= 5%/10). |
| K139 | S10-C038, S10-R15, S10-D037 | contradiction | S10 Table 4 Panel C prints 0.15 and 0.21 for k = 1, 2, while the formula k·α_d/(M·c(M)) with M = 10, c(10) = 2.93 gives 0.17 and 0.34. |
| K140 | S10-C040, S10-C042, S10-R15 | ambiguity | S10 worked examples misstate the Holm stopping index ("p(5) is above α_w/(10+1−7)") and call BHY's index "the smallest k" though the rule uses the maximum index. |
| K141 | S10-C058, S10-C540 | contradiction | S10 calls the FDP benchmark t = 2.70 "much lower than the conventional cutoff of 1.96" in §4.7.4 and "much higher" in Appendix C. |
| K142 | S10-C050, S10-C051, S10-C535, S10-C554 | contradiction | S10 benchmark t-ratios differ by place: Bonferroni 3.78 and BHY 3.39 on p.21, Holm 3.64 on p.88, and Table D.2 BHY(1%) 3.34; p-values 0.02% vs 0.016% for t = 3.78. |
| K143 | S10-D086, S10-C061, S10-C537 | ambiguity | S10 uses r for the "proportion of missing observations", for the fraction of t-ratios covered by the sample, and for a sampling ratio. |
| K144 | S10-F18, S10-F19 | ambiguity | S10 calls λ̂ = 1/(t̄ − c) an estimate of the population mean, while eq.(A.1) treats λ as the exponential mean in Φ(2.57; λ̂). |
| K145 | S10-C024 | ambiguity | S10 fn.17 gives N(0, 1) for a "true factor" and N(2, 1) for a "false factor"; the labels look reversed. |
| K146 | S10-C534, S10-C057, S10-C537, S10-C074 | contradiction | S10 small numbers disagree: 820 vs 817 trials, BHY 3.18 vs 3.17, and "more than 1,300" trials vs M = 1,297. |
| K147 | S10-C003, S10-C053, S10-C057, S10-C072, S10-C553 | ambiguity | S10 offers several minimum t-ratio thresholds that differ by error rate and M: about 2.8 (p = 0.5%), 3.0, 3.18, 3.9 for FWER, and ranges 3.6-4.0 / 3.3-3.4 / 2.80-2.85. |
| K148 | S12-C07, S12-I05 | contradiction | S12 computes a put (C07) but the Figure 2 caption says "Call price". |
| K149 | S12-F17 | contradiction | S12's error formula is signed, but the caption says "Absolute error (ŷ − y)". |
| K150 | S12-D02, S12-F06, S12-R17, S12-R21 | contradiction | S12 describes a "sampled anchor" drawn from a prior, but §4.2 and Algorithm 1 use the same anchor θ^(1) for all members. |
| K151 | S12-C19 | contradiction | S12 reports RNN Set 2 MAE 9.2e-01 above RMSE 8.4e-01, which cannot hold. |
| K152 | S12-C18, S12-C19, S12-C20, S12-C21, S12-C22, S12-C23, S12-C24, S12-C25 | ambiguity | S12 Table 2 KAN columns equal Table 1 for all sets (possible copy error), and the header "EV_S" is undefined. |
| K153 | S12-F06, S12-F07, S12-R21, S12-C04, S12-C06 | undefined | S12 does not define N_θ in λ_anc/N_θ, does not give values for λ_r, λ_i, λ_b, λ_anc or the decay rate, and gives E1/E2 only as "e.g.". |
| K154 | S12-F05, S12-I01 | undefined | S12 does not specify boundary targets h(S_b, t_b), S_min or S_max. |
| K155 | S12-R02, S12-R19 | undefined | S12 handles American options by an "obstacle-style relaxation" in one place and a "projection step" in another, with no formula. |
| K156 | S12-R15, S12-C05, S12-I03 | ambiguity | S12 uses (log S, t) inputs in one place and (S, t) in §4.3 and Figure 1. |
| K157 | S12-F19, S12-F20 | undefined | S12 clips labels to [L, U], which can give f = 0 or 1, but the logit needs f in (0, 1) and no epsilon is given. |
| K158 | S12-R01, S12-R12, S12-C14, S12-F18, S12-C17 | contradiction | S12 says it "requires no labeled prices", yet trains on supervised Yahoo datasets with undefined ground truth. |
| K159 | S12-R23, S12-D15 | contradiction | S12 claims "calibrated uncertainty bands" but leaves calibration to future work. |
| K160 | S12-C10, S12-C13, S12-C19, S12-C23 | contradiction | S12 Set 2 uses the §5.1/§5.2 settings but reports different results. |
| K161 | S12-C10, S12-C27, S12-C12, S12-R28 | contradiction | S12 says errors do "not exceed 1.2%" and also "< 5% relative error", and reports t = 0 underpricing while calling accuracy "strong at t = 0". |
| K162 | S11-F01, S11-I01, S11-D47 | ambiguity | S11 measures Δ three ways: first-to-last trade (eq.1), execution shortfall (Figure 1), and change from p_t start in simulation. |
| K163 | S11-F17, S11-C14, S11-D41, S11-C29 | ambiguity | S11 writes u* = √(𝒟/2ν) with 𝒟 the diffusivity and also √(D/2ν) with D the "measured volatility", while plain D is defined on p.5 as the volatility of intentions. |
| K164 | S11-F16 | ambiguity | S11 writes "ρ_st(u) = 0", which likely means ρ_st(0) = 0. |
| K165 | S11-C39, S11-C41, S11-I05 | contradiction | S11 says ζ-execution gives δ ≈ 2/3, while the Figure 5 fit gives δ = 0.7, Y = 1.59, and Figure 4 uses Y = 1 as reference. |
| K166 | S11-C39, S11-C40, S11-D52, S11-F25 | contradiction | S11 gives the impact plateau as about 0.75, "not far from 2/3", and 1/(1+δ), and measures about 0.6 Δ_T. |
| K167 | S11-F27, S11-D51, S11-F21, S11-F03 | contradiction | S11 writes δ = α − 1 = γ, but also says δ is unaffected by γ; α is reused three ways. |
| K168 | S11-D60, S11-D39, S11-C25, S11-X11 | ambiguity | S11 says the diffusivity can be tuned for any μ, λ, ν, for any γ, and only in the deep-slow limit. |
| K169 | S11-C37, S11-C41, S11-C29, S11-C30 | ambiguity | S11 uses participation Φ = 0.5, 0.3 and 0.05 in different figures without saying which is the reference. |
| K170 | S11-C36, S11-D48 | ambiguity | S11 says impact is linear for T > τ_life in one place and for T ≫ τ_life in another. |
| K171 | S11-I02, S11-F28, S11-D17 | ambiguity | S11 defines λ as a uniform rate in a large interval, per unit time per unit price, and as λ(u) at distance u. |
| K172 | S9-D39, S9-D41, S9-I49, S9-D47, S9-I51, S9-D93 | ambiguity | S9 gives inconsistent timescales: reactive is sub-second or µs-ms; strategic is multi-minute/daily, minutes-hours, or daily/weekly/monthly. |
| K173 | S9-D42, S9-I49, S9-D123, S9-I112 | contradiction | S9 defines reactive agents as non-LLM, yet labels FinAgent "reactive" and codes it Reflective. |
| K174 | S9-D64, S9-I113 | contradiction | S9 describes Alpha2 as deep RL in the text but MCTS in Table C.26. |
| K175 | S9-I111, S9-D60 | contradiction | S9 lists AlphaAgent as multi-agent debate, but §7.1 attributes debate to FactorMAD. |
| K176 | S9-D123, S9-I120 | contradiction | S9 calls FinCon memory-mediated, but Table C.26 marks memory "−". |
| K177 | S9-R93, S9-I91, S9-R38, S9-R94, S9-R48, S9-R63, S9-R96, S9-I94, S9-R97, S9-R29, S9-I95 | ambiguity | S9 names its MR checklist items differently in different places (MR-2, MR-3, MR-5, MR-6). |
| K178 | S9-F01, S9-R33, S9-F02, S9-F07, S9-R17, S9-D69, S9-R53 | undefined | S9 leaves q, k, λ, t_k, δ, T_compute, T_decay, risk_budget and risk_per_unit undefined and gives no embargo length or Kelly fraction. |
| K179 | S9-C02, S9-R04 | contradiction | S9 states two inclusion criteria in one place and three in another. |
| K180 | S9-D125, S9-C33, S9-D85 | ambiguity | S9 defines exclusion categories E4-E6 that are never used, and keeps non-LLM MacroHFT and EarnHFT. |
| K181 | S9-I26, S9-I33 | ambiguity | S9 classes VISTA, a vision-language model on chart images, as time-series perception. |
| K182 | S9-I121, S9-D07, S9-D101 | ambiguity | S9 tags FinMem memory consolidation as self-evolving, while the text says it works "within fixed architecture". |
| K183 | S9-C22, S9-C24, S9-R54, S9-C23, S9-R21 | ambiguity | S9's illustrative risk limits (VaR $1M, 10% single stock, 5% drawdown stop, leverage < 1.5, sector < 20%, stress −30%/+200bp/σ×3) are examples, not calibrated values, and S9 says LLMs are unsuitable for the sub-ms path. |
| K184 | S14-C39, S14-C31 | contradiction | S14 Table 5 T-Bond AR(3) 2-week row is identical to the USD/CHF row (transcription error). |
| K185 | S14-I12, S14-C06, S14-C14 | contradiction | S14 Figure 8 ends USD/CHF in July 2003, while the text says December 2003. |
| K186 | S14-D69, S14-C32, S14-C33, S14-C40, S14-C41 | contradiction | S14 claims a "slight advantage for HAR daily and weekly", but Table 5 shows ARFIMA better at one week. |
| K187 | S14-D46 | ambiguity | S14 eq.8 "AR(l/h)" has an ill-defined order. |
| K188 | S14-F06, S14-C16, S14-R04 | undefined | S14 never writes out the monthly RV aggregate, only "22 working days". |
| K189 | S14-R01, S14-I02, S14-I07, S14-I12, S14-C10 | undefined | S14 says "annualized" without a factor; RV scales of 0-0.5, 0-70 and c ≈ 1 appear in different places. |
| K190 | S14-F15, S14-C02 | undefined | S14 eq.10 simulation has no intercept, error distribution or update rule. |
| K191 | S14-F17, S14-R16, S14-I14 | ambiguity | S14 eq.12 mixes h and h+1 terms and uses a sum where Figure 9 uses an average. |
| K192 | S13-C35, S13-C29 | contradiction | S13 text gives drawdowns 83.66% → 42.24%, while Figure 7 gives −83.46% / −50.29%. |
| K193 | S13-D42, S13-R31, S13-C245, S13-C246, S13-C247, S13-C248, S13-C249, S13-C194, S13-D41 | ambiguity | S13 says the Moderate cash vehicle is "same as prior Extension" (10-year bonds), but Figure 20 MOD equals GTAA 13 with T-bills; the Aggressive and 2X cash vehicles are unstated. |
| K194 | S13-R29, S13-F06 | undefined | S13 does not give the Aggressive MA length, the Top 6/Top 3 weights or a tie rule. |
| K195 | S13-F03, S13-F04, S13-I03 | ambiguity | S13's 10-month SMA rule does not say what happens when price equals the SMA, whether the current month is included, or whether price or total-return series are used; "monthly price" as last-day close is a reading, not a quote. |
| K196 | S13-D13, S13-C113 | undefined | S13 gives no Sharpe formula, and the "Sharpe (5.41%)" header appears even for 2006-2012. |
| K197 | S13-D32, S13-C122, S13-C139, S13-C140 | ambiguity | S13 Figure 18 "Difference" is undefined, and the text says "60% lower / 30% higher" against −63.84% / 36.35%. |
| K198 | S13-I06, S13-I52 | ambiguity | S13 gives S&P data as 1901-1971 and 1900-1971. |
| K199 | S13-C60, S13-C96 | ambiguity | S13 says there was "one down year of less than −1%", but the only down year is 2008 at −0.59%. |
| K200 | S13-C22 | ambiguity | S13 Figure 5 caption says 1900-2012 ("past 108 years"), but the x-axis starts in 1922. |
| K201 | S15-C12, S15-C15, S15-C16 | contradiction | S15 computes "81.64 − 77.27 = 4.37" from standard deviations, while the means are 10.74 and 13.84. |
| K202 | S15-C63, S15-C58, S15-C65 | contradiction | S15 Table 11 gives the TR absolute difference as 0.973, against 0.097 in Table 10. |
| K203 | S15-C66 | ambiguity | S15 Table 11 p-values look one-sided though sidedness is not stated. |
| K204 | S15-C51, S15-C48 | ambiguity | S15 leaves rep_score t = 3.086 unstarred while orig t = 3.116 has ***. |
| K205 | S15-F03, S15-R09, S15-R11, S15-C68, S15-C78 | ambiguity | S15 does not say whether returns are close-to-close or intraday plus overnight weighted, nor the long-short combination rule or short sign. |
| K206 | S15-R08, S15-R26 | undefined | Look-ahead: S15 does not fix the 4 PM / 6 AM boundary, timezone, weekend handling or which close is used. |
| K207 | S15-R15 | ambiguity | S15 does not say whether substring length is in characters or tokens. |
| K208 | S15-C10, S15-R18, S15-I04, S15-I05, S15-I06 | ambiguity | S15 states a 20-product limit and 10 results per query. |
| K209 | S15-C32, S15-C29 | ambiguity | S15 opposite-score cells are not exact negatives (−658 vs 670; −208 vs 209). |
| K210 | S15-C02, S15-I35 | undefined | S15 cites a September 2021 cutoff to the GPT-4 report. |
| K211 | S16-D76, S16-D77, S16-D78, S16-D79, S16-D80, S16-D81 | contradiction | S16 announces "four functional stages" but lists five. |
| K212 | S16-F03, S16-F04 | contradiction | S16 eq.3 discounts with γ^t from t = 1, while eq.4 uses γ^(k−1). |
| K213 | S16-F08 | ambiguity | S16 uses φ for both a policy parameter and a gait variable. |
| K214 | S16-F07 | ambiguity | S16 names φ in the NBC term but it is absent, and the set notation is malformed. |
| K215 | S16-F06, S16-F08 | undefined | S16 leaves the jam-avoiding s_0, T, a_m, b and the gait β undefined. |
| K216 | S16-D110, S16-R01, S16-D82 | contradiction | S16 mentions "two taxonomies" but presents one three-part taxonomy. |
| K217 | S17-F01, S17-D138, S17-R10 | contradiction | S17 prints the heat equation with α while the text calls β the diffusivity. |
| K218 | S17-F02, S17-F03, S17-F04, S17-F05, S17-F06, S17-F07 | contradiction | S17 eq.1 is in t (+∂V/∂t), eqs.2-3 and Figure 4 are in τ with opposite signs, Figure 4 swaps the BC/IC labels, and eq.3 has K e^{rτ} where Figure 4 has K e^{−rt}. |
| K219 | S17-F03, S17-F04 | ambiguity | S17 writes V(S, 0) without saying whether 0 is t or τ, and calls V(S, τ) the value "at time τ" though τ is time to maturity. |
| K220 | S17-F03, S17-D143 | ambiguity | S17 calls the payoff max(K − S, 0), a put, a "vanilla European option". |
| K221 | S17-D120, S17-D127 | contradiction | S17 calls PINNs "supervised" and also "unsupervised, no labelled data". |
| K222 | S17-D119 | undefined | S17 §4.3 XAI heading has no body. |
| K223 | S17-D42, S17-C17, S17-D66, S17-C18 | ambiguity | S17 gives the robust portfolio goal as handling transaction costs in one place and estimation errors in another. |
| K224 | S17-D35, S17-C14 | contradiction | S17 describes hybrid portfolios as "lowest possible risk" and as "best possible level of risk". |
| K225 | S17-D82 | ambiguity | S17's PBV/PBR acronyms do not match their names. |
| K226 | S17-I57, S17-I77, S17-D90, S17-D113 | ambiguity | S17 references [57] and [77] are the same work cited with different findings. |
| K227 | S17-D27, S17-D28, S17-C06 | ambiguity | S17 expands "APT" as Ancient Portfolio Theory, not Arbitrage Pricing Theory. |
| K228 | S17-D54 | ambiguity | S17 says "asset returns are quadratic". |
| K229 | S17-C54, S17-X01 | ambiguity | S17 puts "should be utilized" in the Drawbacks column. |
| K230 | S17-D153, S17-D155, S17-D158 | undefined | S17 names metrics and ratios without formulas. |
| K231 | S21-F06 | ambiguity | S21 says "Δx is the time step" while eq.6 uses Δt, and gives no value. |
| K232 | S21-F05, S21-F11, S21-I01, S21-C07 | ambiguity | S21 uses T for timesteps per episode and, in Algorithm 1, per iteration (Horizon 2048). |
| K233 | S21-F05, S21-F06, S21-F11, S21-I01 | undefined | S21 sums over t = 0..T−1 in one place and t = 1..T in another and does not define terminal handling. |
| K234 | S21-F08, S21-F11, S21-D69, S21-F12 | ambiguity | S21 uses a deterministic argmax policy in eqs.8 and 11 but a stochastic ratio in Algorithm 1, and mixes x_t and s_t. |
| K235 | S21-F02 | ambiguity | S21 integrates γ^t over τ. |
| K236 | S21-F03, S21-F05, S21-F06, S21-F11, S21-F16, S21-C11 | ambiguity | S21 treats ln γ as per unit time but sets a per-step γ = 0.99, and R as a rate in one place and per step in another. |
| K237 | S21-F03 | undefined | S21 does not define the control set U. |
| K238 | S21-F13, S21-R14 | undefined | S21 leaves the clip ε unset, uses one step size for α1/α2, omits epochs and minibatch from Algorithm 1 and gives no value-network architecture. |
| K239 | S21-F11, S21-F10, S21-D58, S21-F16 | ambiguity | S21 eq.8 uses a one-step target while Algorithm 1 uses GAE. |
| K240 | S21-D58, S21-D60 | contradiction | S21 reports a "slight improvement" on HumanoidStandup and also "similar to PPO". |
| K241 | S21-D60, S21-D64 | ambiguity | S21 reports HJB-loss non-convergence for Humanoid and HumanoidStandup in one place and only HumanoidStandup in another. |
| K242 | S21-D59, S21-D66, S21-I03, S21-I04 | ambiguity | S21 says losses converge or decrease, while Figures 2-3 show rising losses. |
| K243 | S21-R09 | ambiguity | S21 gives λ_HJB a "similar weight", while HumanoidStandup losses scale as 1e9 vs 1e6. |
| K244 | S21-X03, S21-F07, S21-F08 | ambiguity | S21 writes u(x) as a sup (a value) in one place and an argmax in another. |
| K245 | S21-I03, S21-I04, S21-I05, S21-I06, S21-I07, S21-I08, S21-C04 | undefined | S21 loss bands go below 0, and band meaning is defined only for rewards. |
| K246 | S21-F07 | ambiguity | S21 uses λ for both the GAE parameter and the HJB weight. |
| K247 | S20-I01, S20-F05, S20-C22, S20-F11 | contradiction | S20 builds three asset classes weighted 1/3 each, but elsewhere says "four asset classes". |
| K248 | S20-C08 | contradiction | S20 writes "kSLOW = 12 and kSLOW = 1" where the second should be kFAST. |
| K249 | S20-R24, S20-D12, S20-F08, S20-F09, S20-F07, S20-D13, S20-F03, S20-D10 | contradiction | S20 says the strategy is long when the signal is positive and "otherwise short", but eqs.5-6 go long when x ≥ 0, eq.4 puts x_FAST ≥ 0 in Rebound while the text says "is positive", and eq.3 uses sign(0) = 0. |
| K250 | S20-C08, S20-F03, S20-D20, S20-C05, S20-C76, S20-D13 | ambiguity | S20 uses horizons 12/1 for turning points but 12/2 for the dynamic states. |
| K251 | S20-D08, S20-D09 | ambiguity | S20 states the whisker rule as ≤ 1.5 IQR and > 1.5 IQR. |
| K252 | S20-F12, S20-F13, S20-F14 | ambiguity | S20 does not name r in AVG[r/s] or the timing of "months in which state was s". |
| K253 | S20-C108 | undefined | S20 divides by C in eqs.8-9 with no rule for C ≤ 0. |
| K254 | S20-C111 | ambiguity | S20 does not say whether 12 months per phase applies to all four phases or only Correction/Rebound. |
| K255 | S20-C109 | ambiguity | S20 does not give the anchor for the 30-month update or whether weights are held between updates. |
| K256 | S20-C75 | undefined | S20 shrinks to 0.5 "if noisy" without a procedure. |
| K257 | S20-C111, S20-F11 | undefined | S20 gives no class weight when no asset is eligible. |
| K258 | S20-C23, S20-C77, S20-R43, S20-R44, S20-X09 | contradiction | Look-ahead: S20 scales reported results to 10% volatility ex post while claiming no look-ahead. |
| K259 | S20-I02, S20-I44 | ambiguity | S20 rolls "as expiration approaches" in one place and at the "beginning of expiration month" in another. |
| K260 | S20-F13, S20-R42, S20-R91 | contradiction | S20 eq.9 a_Re = ½(1 − (1/C) AVG[r/Re]/AVG[r²/Re]) gives a_Re < 0.5 for positive post-rebound returns, while the text says a_Re > 0.5. |
| K261 | S23-D31, S23-C17, S23-C24, S23-C49, S23-F09, S23-F04 | undefined | S23 uses η = rebalance_eta and reward A_t = r_t − η·SR_{t−1} with undefined terms and gives no differential Sharpe equation. |
| K262 | S23-I03 | contradiction | S23 gives feature dimension 394 = 384 + 7 + 3, but its tables list 9 numeric + 3 categorical features (396). |
| K263 | S23-I19, S23-I35, S23-I23, S23-I38 | contradiction | S23 enum values differ between schemas (market_psychology; regime_class vs regime_classification; "neutral"). |
| K264 | S23-I39, S23-I27 | contradiction | S23 requests cross_sectional_score, which no schema defines, and defines a generic analysis schema that is not used. |
| K265 | S23-X10, S23-I34 | contradiction | S23 says all numeric outputs are bounded, but confidence, win_probability and extreme_level are unbounded and the Mean-Reversion prompt lacks guards. |
| K266 | S23-F03, S23-C41, S23-C46 | contradiction | S23 calls the Dirichlet concentration learnable but reports an Optuna-tuned 466.8. |
| K267 | S23-C26, S23-C58, S23-C42 | contradiction | S23 gives SPY 2025 YTD Sharpe 0.64 / 8.52 in one place and 0.54 / 6.1 in another. |
| K268 | S23-C22, S23-D74 | contradiction | S23 attributes 55% defensive days to the 2025 out-of-sample period in one place and to the 2024 Bull period in another. |
| K269 | S23-D76, S23-C34, S23-D47, S23-D11, S23-X06, S23-X07 | contradiction | Look-ahead: S23 says a negative baseline IC "confirms no leakage", but also says the test "does not exclude all leakage paths". |
| K270 | S23-I05, S23-I44, S23-F08, S23-D46 | ambiguity | S23 gives the Intent Head inputs three different ways. |
| K271 | S23-I41, S23-I42, S23-I43, S23-R19, S23-D31, S23-C15, S23-C13 | undefined | S23 does not define the Figure 2 components, temperatures, smoothing formula, cost scale c, HL-Gauss bins, rebalance frequency or how edge rules combine. |
| K272 | S23-D33 | ambiguity | S23 calls the momentum benchmark 12-month in §4.1 and "12-1" elsewhere. |
| K273 | S23-C50 | ambiguity | S23 says "All metrics annualized" yet reports cumulative CumRet. |
| K274 | S23-C17, S23-C62 | ambiguity | S23 gives 145 out-of-sample days in one place and n = 143 in another. |
| K275 | S23-C15, S23-F01 | ambiguity | S23 trains HL-Gauss on a next-day target but measures IC at h = 21. |
| K276 | S23-C42, S23-C48, S23-C17 | ambiguity | S23 gives the training period as 2020-2023 in one place and the main split as 2020-01-02 to 2024-09-30 in another. |
| K277 | S18-C022, S18-C040, S18-C036 | contradiction | S18 says mid-turnover costs are 20-57 bp, while Table 3B gives 0.65 and 0.61. |
| K278 | S18-D74, S18-C175, S18-C176, S18-C177, S18-C178, S18-C179 | contradiction | S18 says PEAD has significant alphas in column 5, but FF4 alpha t-statistics are 0.79-1.04. |
| K279 | S18-C018, S18-C019, S18-C040 | ambiguity | S18 gives SMB/HML/UMD turnover "per year" in one place and per month elsewhere. |
| K280 | S18-D56, S18-R11 | ambiguity | S18 rebalances one third per month in one place and half quarterly in another. |
| K281 | S18-D100 | ambiguity | S18 says "t-costs quintile" for a tertile sort. |
| K282 | S18-F11 | ambiguity | S18 writes accruals with "−DP" in one place and "ΔDP" in another. |
| K283 | S18-F18 | undefined | S18 does not define φ. |
| K284 | S18-F19 | ambiguity | S18 measures SIGMA in months from daily returns without saying how. |
| K285 | S18-F20, S18-D23 | ambiguity | S18 defines SUE from income IBQ in one place and EPS in another. |
| K286 | S18-D75, S18-C172, S18-C191 | undefined | S18 does not define the "Accel." column, and blank weight cells in Tables 3-4, 6-10 and 16 are unexplained. |
| K287 | S18-D22, S18-D99, S18-I18, S18-D90, S18-R05, S18-F04 | ambiguity | S18 computes idiosyncratic volatility from market-model residuals in one place and FF3 residuals in another, without saying which one the matching uses. |
| K288 | S18-I02 | ambiguity | S18 Figure 1 title says "Average" but the caption says "Median". |
| K289 | S18-I28 | ambiguity | S18 Figure 4 says the sample starts in 1973, while the axis starts in 1964. |
| K290 | S18-C109 | ambiguity | S18 says "twenty-three anomalies" (41%) while Table 8 has 15 strategies. |
| K291 | S18-C007 | undefined | S18 says equal-weighted costs are "two to three times" larger with no results shown. |
| K292 | S18-D38, S18-D83 | ambiguity | S18 sample periods differ between sections. |
| K293 | S22-I07, S22-R16 | contradiction | S22 says y_{m,3} is the item count, but the code uses link[−1,3] = y_{m,4} and y_{m,3} is the merge distance. |
| K294 | S22-C18, S22-C36 | contradiction | S22 says the Monte Carlo standard deviation is 10%, while the code sets σ0 = 1e-2. |
| K295 | S22-C23, S22-C24, S22-C25, S22-F29, S22-F30 | ambiguity | S22 text measures the variance of out-of-sample returns, while the code measures the variance of terminal compounded returns across runs. |
| K296 | S22-C12, S22-D89 | ambiguity | S22 does not state the scope of its O(log₂ n) claim. |
| K297 | S22-F08, S22-R38 | ambiguity | S22 writes int[/L//2], while the Python 2 listing uses len(i)/2 (integer division only in Python 2). |
| K298 | S22-F17 | ambiguity | S22 A.1 assumes 0 ≤ ρ though correlations can be negative. |
| K299 | S22-R50, S22-R63 | ambiguity | S22 says "each row is a variable" where the code uses columns. |
| K300 | S22-I28, S22-I29 | ambiguity | S22 Exhibits 4 and 6 say "covariance" for correlation matrices. |
| K301 | S19-C18, S19-C278, S19-C279 | contradiction | S19 calls 0.69 (6.55) the FF abnormal return, but it is the Table III CAPM alpha; the 3-factor alpha is 0.66 (6.28). |
| K302 | S19-C28, S19-C331 | contradiction | S19 gives the CDS BAB t-statistic as 3.65 in text and 3.33 in the table. |
| K303 | S19-C33, S19-C350, S19-C349 | contradiction | S19 gives All BAB 0.77 (8.8), but All Assets is 0.71 (8.60)/0.73 (8.84) and 0.77 is All Equities. |
| K304 | S19-R25, S19-D193, S19-F21 | contradiction | S19 says the credit hedge uses a 1-year rolling regression in one place and an expanding regression in another. |
| K305 | S19-C25, S19-C321 | ambiguity | S19's pension example (1.65%, 4.76x) does not come from Table VI. |
| K306 | S19-C37, S19-D200 | contradiction | S19 says 16 of 19 asset classes are negative, while Figure 3 has 29 bars with 4 positive. |
| K307 | S19-D98, S19-D183, S19-C335 | contradiction | S19 claims a "consistent declining Sharpe", contradicted by Figure B1 Country Bonds and CDS bars vs Table VII. |
| K308 | S19-R35 | ambiguity | S19 Table X says "Panel B market loading" where Panels C/D hold it. |
| K309 | S19-D197, S19-C373 | ambiguity | S19 Table XI mixes long and short volatility, and its t-statistics copy the coefficients. |
| K310 | S19-R44 | contradiction | S19 Table B8 uses 1-year in one place and 2-year futures in another. |
| K311 | S19-D182, S19-C178 | ambiguity | S19 Table B9 lists P2 twice and lacks the "Pooled*" note. |
| K312 | S19-D179, S19-C130, S19-C131, S19-C132, S19-C133 | ambiguity | S19 Table B6 "Excess Return" column holds Sharpe ratios. |
| K313 | S19-C120 | ambiguity | S19 Table B5 Small-ME SR 0.03 against an implied 0.37. |
| K314 | S19-R16, S19-R17, S19-C324, S19-C330 | undefined | S19 (2010 NBER version) gives no rank-weight formula or split point for BAB ("weighted by the ranked betas"), and Table VII omits 1-3 year returns. |
| K315 | S19-F13, S19-F15, S19-F30 | contradiction | S19 uses ≥ in one formula and > in another for the same split. |
| K316 | S19-C10, S19-D195 | contradiction | S19 gives the sample start as 1965 in one place and 1963 in another. |
| K317 | S19-C48, S19-C137 | contradiction | S19 US BAB 4-factor alpha is 0.55 (5.12) in Tables III and B1 but 0.67 (6.30) in the Table B7 T-Bills row. |
| K318 | S26-F03, S26-F09, S26-F15, S26-F18, S26-R42, S26-R73 | undefined | S26 uses a scalar λ_F in one place and per-point λ_i elsewhere, with no default. |
| K319 | S26-F09, S26-F10, S26-F15, S26-F18 | undefined | S26 does not define N_u, N_f, N_b or u_0^i. |
| K320 | S26-F05, S26-F06, S26-C28, S26-C29 | ambiguity | S26 writes (1/N) Σ_{i=0}^{N} (N + 1 terms), does not give the evaluation grid, and reports relative errors above 1. |
| K321 | S26-C14, S26-C18, S26-C34, S26-C28, S26-C29, S26-C30, S26-C31, S26-C32 | contradiction | S26 gives the regular PINN error at β = 30 as 8.97e-1, as 7.38e-1 with 10,000 points, and as 1.69-0.982 depending on λ. |
| K322 | S26-C07, S26-C33 | ambiguity | S26 reports the "average of ten runs" in one place and the "lowest error per seed" in another. |
| K323 | S26-C05, S26-C06, S26-R28, S26-C21 | undefined | S26 does not give layer count, L-BFGS stopping, chosen learning rate, collocation counts or T. |
| K324 | S26-R45, S26-R46, S26-C16, S26-R49 | undefined | S26 gives the curriculum schedule only schematically. |
| K325 | S26-F20, S26-F23, S26-F26 | ambiguity | S26 gives the condition number as O(νN²)² in one place and O(νN²) "quadratically scaled" in another. |
| K326 | S26-R73, S26-C28, S26-C29, S26-C30, S26-C31, S26-C32 | ambiguity | S26 says error "decreases a little as λ increased", while values rise from 1.00 to 1.08. |
| K327 | S26-F10 | ambiguity | S26 sets Ω = [0, 2π) but evaluates the boundary loss at 2π. |
| K328 | S25-F20, S25-F24, S25-D55 | contradiction | S25 eq.15 gives roll-down −D(y^{T−1} − y^T), while eq.17 gives −D(y^{10Y} − y^{9Y11M}), the opposite sign convention. |
| K329 | S25-I02, S25-I06, S25-I16, S25-C62 | contradiction | S25 labels OMX as Norway in one place and Sweden elsewhere. |
| K330 | S25-R14, S25-D195 | contradiction | Look-ahead: S25 uses sample means/fixed effects in one place and a rolling 5-year mean in another. |
| K331 | S25-D68, S25-D129 | ambiguity | S25 says carry1-12 includes the most recent month in one place and runs t−12 to t−1 in another. |
| K332 | S25-C10, S25-C11, S25-C01, S25-C15 | contradiction | S25 gives the average carry Sharpe as 0.74 and 0.75. |
| K333 | S25-D18, S25-C16, S25-C228 | contradiction | S25 gives the credit dynamic weight as half in one place and 30% in another. |
| K334 | S25-D71, S25-D190, S25-C164, S25-C166 | ambiguity | S25 says "excess kurtosis" but the header "Kurtosis" holds values about 3.4-3.9. |
| K335 | S25-C12, S25-C169, S25-C171, S25-C177 | ambiguity | S25 text gives volatility ratios 10x/300x/30x, while Table II gives 28x/257x/9x. |
| K336 | S25-F15, S25-R03, S25-I43, S25-R27 | ambiguity | S25 computes commodity carry from the nearest and next contracts in one place and interpolates a 1-month carry from three contracts in another. |
| K337 | S25-D100, S25-C39, S25-C40, S25-D130 | ambiguity | S25 says carry1-12 is "significant even for commodities", though no regression is shown and option alphas are insignificant. |
| K338 | S25-D200, S25-C349 | ambiguity | S25 Figure 1 says the sample starts in 1972, while the axis starts about 1984. |
| K339 | S25-D27, S25-D25, S25-D72 | ambiguity | S25 says "nine asset classes" but lists eight. |
| K340 | S25-C05, S25-I21 | ambiguity | S25 says 20 FX contracts but lists 19 countries. |
| K341 | S25-R12, S25-D190, S25-D201 | contradiction | Look-ahead: S25 weights its global carry factor by inverse full-sample volatility. |
| K342 | S25-F43, S25-D133, S25-C22 | ambiguity | S25 Appendix D averages carry over 12 months, while carry is current carry elsewhere. |
| K343 | S25-C18, S25-C350 | ambiguity | S25 gives recession indicator averages 0.33/0.19, while Figure 2 peaks at about 0.09. |
| K344 | S28-F07, S28-F27 | contradiction | S28 gives the concentration bound as C/√/D/ in one place and C·R_max/((1−γ)√/D/) in another. |
| K345 | S28-R14, S28-R55 | contradiction | S28 Theorem 3.1 requires α > 0, while the proof says α ≥ 0 suffices. |
| K346 | S28-F30 | ambiguity | S28 derives α via min[μ/π_β] and concludes with max[...]^{−1}. |
| K347 | S28-F10, S28-F35 | ambiguity | S28 Theorem 3.2 threshold C_{r,T} lacks δ and has an unbalanced parenthesis. |
| K348 | S28-F12, S28-F20 | contradiction | S28 writes R(μ) = −KL in the text and +KL in Appendix A. |
| K349 | S28-F25, S28-F38, S28-F39, S28-F40, S28-F41, S28-F42 | ambiguity | S28 gives Δ̂^k two meanings (≥ 0 vs −α_k Δ). |
| K350 | S28-F49 | undefined | S28 Theorem D.2 condition is missing after "if:". |
| K351 | S28-F66, S28-F71, S28-F18 | contradiction | S28 Lemma D.4.1 uses √/A///D(s)/ in one place and √/D(s)/ in another. |
| K352 | S28-D042, S28-F18 | ambiguity | S28 names the margin ε in one place and ζ in another. |
| K353 | S28-F28, S28-F77 | ambiguity | S28 eq.12 has B^π on both sides and a max-backup without γ. |
| K354 | S28-C06, S28-I05, S28-C68, S28-C69 | contradiction | S28 gives the policy learning rate as 3e-5 in one place and "3e-5 or 1e-4" elsewhere; the Q learning rate is a default. |
| K355 | S28-C46, S28-D031, S28-R42 | contradiction | S28 Table 3 says "setting (1)" while the body uses setting (2). |
| K356 | S28-C25, S28-C18 | ambiguity | S28 walker2d-mixed baselines are identical to medium-expert. |
| K357 | S28-C79, S28-C83 | contradiction | S28 gives hopper-mixed as 1563.2 and 1866.1, and values repeat across Tables 5-7. |
| K358 | S28-R72, S28-R76, S28-C81 | contradiction | S28 says the Lagrange version outperforms, gives no large benefit, and is comparable. |
| K359 | S28-C44 | ambiguity | S28 says Kitchen is above 40% on all tasks, but one value is 31.3. |
| K360 | S28-C71 | undefined | S28 does not define X in "5X gradient steps". |
| K361 | S27-I03, S27-C88 | contradiction | S27 Figure 17 runs Moirai/SCUM on A10G, while Appendix C says V100 / CPU. |
| K362 | S27-I15, S27-I16 | ambiguity | S27 lists N-BEATS and N-HiTS as "Probabilistic: No" yet reports WQL scores for them. |
| K363 | S27-D118, S27-D126, S27-I03 | undefined | S27 omits SCUM from baselines and Table 5, and TimesFM appears only in Figure 17. |
| K364 | S27-D108, S27-C64 | contradiction | S27 calls Dominick weekly while the frequency is 1D. |
| K365 | S27-D115 | ambiguity | S27 says M3 was "used in the M1 competition". |
| K366 | S27-D87, S27-C45, S27-C46, S27-C47 | ambiguity | S27 describes Electricity as 370 households but uses 321 series hourly/weekly. |
| K367 | S27-F02, S27-F16, S27-R15 | ambiguity | S27 computes the mean scale over the context in eq.2 but over the full length l in Algorithm 1. |
| K368 | S27-F02, S27-F07, S27-F13 | undefined | S27 does not handle s = 0 (all-zero context) in mean scaling. |
| K369 | S27-X03, S27-D51 | ambiguity | Look-ahead: S27 says zero-shot data "must" start after pretraining data, but does not enforce it and calls the risk "minimal". |
| K370 | S27-C107, S27-C198, S27-R18 | undefined | S27 does not explain "−" cells, and failed runs are scored 1. |
| K371 | S27-C23, S27-D55 | ambiguity | S27 calls fine-tuning dataset-agnostic in one place and per dataset in another. |
| K372 | S27-C17, S27-D123 | ambiguity | S27 calls CRPS and WQL synonymous in one place and an approximation in another. |
| K373 | S27-X10 | ambiguity | S27 reports that an off-by-one in the decoded bin index changed results in V3. |
| K374 | S24-D043, S24-C012, S24-C180, S24-C181 | contradiction | S24 gives the sample as 158,998 headlines in one place and 159,137 in another. |
| K375 | S24-D043, S24-F007, S24-R022, S24-I009, S24-D202, S24-C013 | undefined | Look-ahead: S24 headlines between 9:00 and 9:30 a.m. fit neither the overnight nor the intraday window. |
| K376 | S24-D059, S24-C032, S24-I016 | ambiguity | S24 refers to Table 2 "column (5)/(6)" though the table has columns (1)-(4). |
| K377 | S24-C055, S24-C152 | contradiction | S24 gives the GPT-3.5 release as March 2022 in one place and 30 Nov 2022 in another. |
| K378 | S24-C152, S24-D209 | contradiction | S24 gives the GPT-3.5 knowledge cutoff as September 2021 in one place and June 2021 in another. |
| K379 | S24-F039, S24-I046, S24-F004, S24-F007 | contradiction | S24 Online Appendix C uses different return windows from the main close-open/open-close windows. |
| K380 | S24-C221, S24-I028, S24-I043, S24-C285, S24-D238, S24-R021 | contradiction | S24 counts 15 topics, shows 16 rows and ends with 20 final topics. |
| K381 | S24-R019, S24-C282 | ambiguity | S24 labels topics from explanations in one place and by embedding headlines in another. |
| K382 | S24-C102, S24-C040, S24-C279, S24-C290 | ambiguity | S24 gives leg sizes of 69/20 and 74/21. |
| K383 | S24-C028, S24-C234, S24-C280, S24-C293, S24-C288 | ambiguity | S24 gives turnover as 190% and 186%, and 46% and 45%. |
| K384 | S24-D207, S24-C295 | undefined | S24 cites short-only and long-only Sharpe ratios that are not in Table OA10. |
| K385 | S24-D082, S24-D206, S24-C294 | ambiguity | S24 says large-cap negative news has "no drift", but reports +0.06%. |
| K386 | S24-D037, S24-D039, S24-D040 | ambiguity | S24 refers to Propositions 1-3 and B.1-B.5 for the same results. |
| K387 | S24-D173, S24-F017, S24-D224, S24-F058 | contradiction | S24 gives λ's range as (0, 1] and [0, 1], uses λ(c, 0) = 0, and switches between strict and weak concavity. |
| K388 | S24-D191, S24-D193, S24-F024, S24-F048, S24-F050, S24-F055 | undefined | S24 does not define γ_I, μ_p, or t in eq.138 (vs θ). |
| K389 | S24-D214, S24-D216 | contradiction | S24 threshold derivative signs differ between E.1 and E.3. |
| K390 | S24-D169, S24-D225 | ambiguity | S24 places noise traders in the last period in one place and in Period 1 in another. |
| K391 | S24-X007, S24-C154, S24-X002, S24-X003, S24-D158 | ambiguity | Look-ahead: S24 acknowledges Llama 2's September 2022 cutoff falls after its sample start, so its results may be overstated. |
| K392 | S24-D070, S24-C123 | contradiction | S24 says basic models are "below 65%" while BERT is 0.65. |
| K393 | S29-F20, S29-F18 | contradiction | S29 eq.18 writes ρσv_x without u, while eq.16 writes ρσuv_x. |
| K394 | S29-F14, S29-F15, S29-X05 | contradiction | S29 integrates entropy from 0 in one place and from s in another. |
| K395 | S29-X02 | undefined | S29 writes P(U) with U undefined, where P(ℝ) is meant. |
| K396 | S29-R75, S29-F05 | contradiction | S29's DDPG terminal cost is (w − z) unsquared, while eq.5 uses (w − z)². |
| K397 | S29-F55, S29-F57, S29-F58, S29-F59, S29-F60 | ambiguity | S29 writes φ₂(T − t) in one place and φ₂(T − t_i) in another. |
| K398 | S29-F54, S29-F63, S29-R66, S29-C04, S29-C49 | undefined | S29's policy update assumes ρ > 0, says negative ρ works "similarly", yet the experiments use ρ < 0. |
| K399 | S29-F69, S29-F54, S29-F63 | ambiguity | S29's decaying λ reaches 0 at k = M, while the policy mean divides by λ. |
| K400 | S29-R68, S29-I03 | ambiguity | S29 Algorithm 1 updates per sample in the inner loop but describes a per-episode sample set. |
| K401 | S29-F62, S29-F64, S29-C10 | ambiguity | S29 defines a step-size sequence α_n but uses a fixed α = 0.05. |
| K402 | S30-D58, S30-D59, S30-D60, S30-F21, S30-F22 | contradiction | S30 Table 2a/2b/3 captions use q and (k−1)q+1..kq, while eqs.2.17-2.18 use n_o. |
| K403 | S30-F02 | ambiguity | S30 eq.2.2 writes α̂_[i:N] where α̂_[1:N] is meant. |
| K404 | S30-F04 | ambiguity | S30 fn.9 divides by a variance, not a standard deviation. |
| K405 | S30-F12 | ambiguity | S30 fn.14 has ξ_k on both sides. |
| K406 | S30-R28 | ambiguity | S30 refers the central χ²_q to (2.19) where (2.15) is meant. |
| K407 | S30-F32 | ambiguity | S30 indexes φ_k by k = 1..n with q portfolios. |
| K408 | S30-F06, S30-D57, S30-D58 | ambiguity | S30 states H as α = 0 in one place and α_i = 0 in another. |
| K409 | S30-C14, S30-C147, S30-C146, S30-C148 | contradiction | S30 text gives 20×25 size "32.3 percent" vs Table 4b 0.322, and 10×50 "82.0 percent" vs Table 4b 0.565 (0.820 is q = 10, n_o = 100). |
| K410 | S31-F35, S31-F30 | contradiction | S31 writes the drift ODE at q = −Q with αQ² + βQ, while the matrix corners use αQ² − βQ. |
| K411 | S31-F52, S31-F53 | contradiction | S31 writes the Hamiltonian exponent as −k/γ in one place and +k/γ in another. |
| K412 | S31-F53, S31-F08 | contradiction | S31's q = Q Hamiltonian uses x − s + δ^a and q + 1, while the HJB uses x + s + δ^a and Q − 1. |
| K413 | S31-X07 | undefined | S31's backtest fill rule covers the ask side only; there is no bid-side rule. |
| K414 | S31-R33, S31-C14, S31-X06 | undefined | S31 withholds the backtest dt, σ, A, k and γ. |
| K415 | S31-R11, S31-R12, S31-F20 | ambiguity | S31 says quotes are nearly independent of t, while the Avellaneda-Stoikov approximations it compares with are valid near T. |
| K416 | S31-R29 | ambiguity | S31 charges ξ/2 per quote in the render, while the text layer shows 2ξ. |
| K417 | S34-F41, S34-F31 | contradiction | S34 (B.3) writes tanh without (T − t), while (4.1) writes tanh(√(γσ²/λ)(T − t)). |
| K418 | S34-F35 | contradiction | S34 (A.3) has the opposite sign on b̄. |
| K419 | S34-R38, S34-F13, S34-F34 | contradiction | S34 starts ST-Hedging with Δφ = 0, while (2.13)/(A.2) give a nonzero formula. |
| K420 | S34-C70, S34-D28 | contradiction | S34 switches 100 days before maturity in one place, while Figure 11 says "last 30 days". |
| K421 | S34-C43, S34-C50, S34-C02, S34-C13, S34-C33 | contradiction | S34 says the FBSDE solver converges only for T < 21, yet Table 7 and Figure 7 report converged values at T = 21 cited as evidence; it says the method fails beyond about 252 while NaN appears at 252. |
| K422 | S34-R22, S34-R43 | contradiction | S34 attributes Deep Hedging's weakness to "overfitting" in one place and "under-fitting" in another. |
| K423 | S34-R53, S34-F24, S34-F32 | contradiction | S34 derives the leading-order rule from a "nonlinear SDE" in one place and from ODE (3.5) in another. |
| K424 | S34-C03, S34-F36, S34-R55, S34-D14 | ambiguity | S34 states the error as O(√λ/T) independent of G and also with an added O(√λ); the initial κ is O(√λ/T) while T − t_M = O(√λ). |
| K425 | S34-R30, S34-F29, S34-F01, S34-X01, S34-R62 | undefined | S34 leaves d in Algorithm 2, the κ* convergence test and H² undefined, and the promised nonlinear PDE is not given. |
| K426 | S34-F22, S34-D10 | ambiguity | S34 Algorithm 2 sums the loss over m = 0..N without 1/N, giving N + 1 increments. |
| K427 | S34-C31, S34-C36, S34-C34, S34-C39 | ambiguity | S34 reports identical MSEs for T = 252 and T = 2520. |
| K428 | S33-F07, S33-F09, S33-F13, S33-I03 | contradiction | S33 writes H = LLᵀ, while Figure 1 shows "LᵀL = H". |
| K429 | S33-I03, S33-F09 | ambiguity | S33 Figure 1 has all "+" nodes while eq.6 has a minus term. |
| K430 | S33-F15, S33-F18, S33-F20 | contradiction | S33 writes h_i = g(Wᵀh + b) in one place and a_i = Wh + b with h_1 = g_i(a_i) in another. |
| K431 | S33-I05, S33-F20 | contradiction | S33 Figure 2 colours learnable boxes orange in one place and green in another, and shows diag(a_i) where diag(g′(a_i)) is meant. |
| K432 | S33-I09, S33-I10, S33-R54 | ambiguity | S33 Figure 5a labels "MLP"/"Lagrangian" against FF-NN/DeLaN, and Figure 5b shows a median where the text says accumulated error. |
| K433 | S33-C10, S33-C13 | ambiguity | S33 gives Cosine 2/3 in one place and Cosine 0/1 in another. |
| K434 | S33-R71, S33-R46 | undefined | S33 refers to simulator "SL", undefined, against PyBullet elsewhere. |
| K435 | S33-X01, S33-F12, S33-C14, S33-C04, S33-F21, S33-C17 | undefined | S33 gives no training hyperparameters: R_0^n, n, N, I, λ, b, K_p, K_d, loss, network size, optimizer and seeds are not stated. |
| K436 | S33-R74 | contradiction | S33 says DeLaN and FF-NN beat SI/RNE on the physical WAM, but Figure 8c-d shows DeLaN MSE above SI at higher velocities. |
| K437 | S32-X12, S32-R44, S32-C03 | contradiction | S32 requires a bounded activation for its approximation result but uses ReLU. |
| K438 | S32-C27, S32-C29, S32-C30 | ambiguity | S32 sets ε_i = 2^{−i+5} (16 to 1), while the log axes in Figures 10-11 fit 2^{−i−5}. |
| K439 | S32-F16, S32-F17, S32-R39, S32-F06, S32-D16 | ambiguity | S32 adds the cost as +C_T in q(Z) and the arbitrage paragraph, but subtracts −C_T in PL_T and the arbitrage definition. |
| K440 | S32-F09 | ambiguity | S32's cross-surface cost formula has an unbound index i and a "1 +" inside the absolute value. |
| K441 | S32-C33, S32-C03, S32-I08 | ambiguity | S32 gives hidden width as 12 n_H, as d + 15, and draws 15. |
| K442 | S32-C31, S32-C32, S32-F53 | ambiguity | S32 §5.4 indexes pairs as h and 2h−1 and sums Z_i over h. |
| K443 | S32-C24, S32-C25 | ambiguity | S32 Figures 8 and 9 have identical captions and do not say which uses α = 0.95 and which 0.99. |
| K444 | S32-F24 | ambiguity | S32 Definition 4.1 edge direction conflicts with its index ranges. |
| K445 | S32-R67, S32-R68, S32-F44 | ambiguity | S32 calls P risk-neutral while Heston is specified under Q. |
| K446 | S35-C13, S35-C11, S35-C20, S35-C19, S35-C28, S35-C27 | contradiction | S35 runtimes differ between captions and tables: Figure 2 595 s vs Table 1 647 s; Figure 3 283 s vs Table 2 330 s; Figure 4 0.0039/566 s vs Table 3 0.004/617 s. |
| K447 | S35-C22, S35-C21 | contradiction | S35 gives the reference value at u(0, 0..0) in one place and at ξ = (100..100) in another. |
| K448 | S35-C12, S35-F41, S35-F42, S35-C29, S35-F57 | ambiguity | Reader arithmetic (not verified): S35 HJB (30) gives −2/∇u/² rather than (36), and Burgers with σ = d/√2 gives d²/4 rather than d²/2. |
| K449 | S35-I02, S35-F12, S35-F86, S35-I09 | contradiction | S35 shapes conflict: V_n maps ℝ^d → ℝ^d in one place and ℝ^{1×d} in another; σ maps to ℝ^d and ℝ^{d×d}. |
| K450 | S35-F13, S35-F14, S35-I03, S35-R05, S35-F20, S35-F79, S35-I14 | undefined | S35 leaves X_N, X_T, k, Λ, a stray s, v and H in Figure 1 undefined. |
| K451 | S35-F36, S35-F86 | undefined | S35 does not define the relative L1 error, the reference values in §4.5-4.7, or the BN map S in (28). |
| K452 | S35-I16, S35-F36, S35-F86, S35-D58, S35-C40 | contradiction | S35 code differs from text: input batch normalisation adds 2d parameters not in (34), output is divided by d, the caption says "Matlab code 1", and the CSV has 4 vs 3 columns. |
| K453 | S35-R01, S35-C30, S35-C31 | ambiguity | S35 claims "several 100-dimensional" examples, but Burgers uses d = 20, 50. |
| K454 | S35-C18 | ambiguity | S35 Table 2 m = 1500 std "0.006", and error 0.0013 < 0.0017 at m = 2000. |
| K455 | S36-R01, S36-R37, S36-R07, S36-R23 | contradiction | S36 says the indices have "robust correlations" in one place and are "generally uncorrelated" in another. |
| K456 | S36-F10 | ambiguity | S36 calls its measure "absolute normalised sensitivity" but the numerator has no absolute value. |
| K457 | S36-D08, S36-R14, S36-D13 | ambiguity | S36 reports FGP results, but only DWP is listed among methods. |
| K458 | S36-R29, S36-C27, S36-C28, S36-C29, S36-C30, S36-C31, S36-C32, S36-C33, S36-C34 | contradiction | S36 says DLS is best on all metrics except drawdown, against the middle panel of Table 1 (Std, DD, %+Ret). |
| K459 | S36-C25, S36-C22 | contradiction | S36 bolds DWP DD 0.067 while Allocation 4 has 0.052. |
| K460 | S36-C18 | undefined | S36 gives costs in "1bs", an undefined unit. |
| K461 | S36-F09, S36-D14, S36-C17 | undefined | S36 does not say whether σ_tgt is annualised while σ is a daily EWM, and gives no EWM decay or span. |
| K462 | S36-R26, S36-R27 | ambiguity | S36 does not say whether training uses eq.3 or eq.7 returns. |
| K463 | S36-F02, S36-C14, S36-F08, S36-C05, S36-C15 | undefined | S36 does not define T or the sample per mini-batch, the learning rate, tuned hyperparameters or the first training window. |
| K464 | S36-F08, S36-C16 | ambiguity | S36 stops "at convergence" in one place and after 100 epochs in another. |
| K465 | S36-D16, S36-D17, S36-D03 | undefined | S36 names metrics without formulas and gives no Figure 1 rolling window length. |
| K466 | S36-F09 | undefined | S36 does not say how w_{t−2} and σ_{t−2} are set in the first period. |
| K467 | S36-D13 | undefined | S36 uses market capitalisation weights (DWP) for ETFs without defining them. |
| K468 | S39-C07, S39-C08, S39-C18, S39-C24, S39-C29 | ambiguity | S39 gives 80,000 combinations with 60,000 for training, 60,000 Monte Carlo paths, and 68,000 + 12,000 splits. |
| K469 | S39-C32, S39-C30 | contradiction | S39 says average error is "< 0.5%" and maximum "25%", while Figure 6 bars show 1.00% and about 50%. |
| K470 | S39-C49, S39-C50 | contradiction | S39 says barrier average error is < 10 bps, while Figure 13 reaches 14 bps. |
| K471 | S39-F28, S39-C10, S39-C23 | ambiguity | S39's parameter count term 4 × (1 + 30) × 30 does not match 3 hidden blocks, though the total 6808 matches. |
| K472 | S39-F06, S39-C06, S39-C26 | ambiguity | S39 names the 1F Bergomi parameters (ξ0, β, η, ρ), "ν > 0", and (ξ0, ν, ρ, β). |
| K473 | S39-I04, S39-F20, S39-F24, S39-C09, S39-I07 | ambiguity | S39 indexes the grid as n = 8, m = 11 against 11 strikes × 8 maturities, and as (T_i, k_j) and (k_i, T_j). |
| K474 | S39-F32, S39-C41, S39-C42, S39-C47, S39-C43 | ambiguity | S39 forward-variance sum index, boundary and legend ξ labels are inconsistent. |
| K475 | S39-F35, S39-C43, S39-C25 | undefined | S39 does not describe the 5×9 historical-calibration network. |
| K476 | S39-R05, S39-C44 | contradiction | S39 says "10 years of SPX" while the data run 2010-01-01 to 2019-03-18. |
| K477 | S39-C45, S39-C47 | ambiguity | S39 gives H in [0.1, 0.15] while Figure 11 shows about 0.03-0.25. |
| K478 | S39-R35, S39-C46 | ambiguity | S39 calls LM "most balanced" while DE fits better. |
| K479 | S39-F17, S39-D18, S39-D19 | undefined | S39's theorem notation C_f, C_F*, F̂ and f is undefined, and the "above rule of thumb" is never stated. |
| K480 | S39-C53 | ambiguity | S39 classifier set sizes 11 × 20 vs 320,000 and the validation generation are unclear. |
| K481 | S39-F05, S39-C05, S39-D27 | ambiguity | S39 Bergomi eq.5 puts η_i outside the sum, leaves κ_i undefined, and does not fix n for section 5. |
| K482 | S39-R29, S39-C13 | ambiguity | S39 does not say whether IV normalisation is per point or global, and early stopping is "25 steps". |
| K483 | S39-R34, S39-C33, S39-C34, S39-C35, S39-C36, S39-C37, S39-C38, S39-C39 | undefined | S39 claims a flat-forward-variance speed-up without data. |
| K484 | S39-F16, S39-C11, S39-F34 | ambiguity | S39's ELU lacks the x ≥ 0 branch and α, and RMSE lacks 1/(nm). |
| K485 | S39-F18, S39-F21, S39-F22 | undefined | S39 leaves N_Train undefined, reuses n for w ∈ ℝ^n, and mixes K and k. |
| K486 | S39-C30, S39-C31, S39-R04 | ambiguity | S39 reports errors "across all training data" while claiming out-of-sample accuracy. |
| K487 | S40-F02 | ambiguity | S40 sums m_− over i = 0..k (k + 1 terms) divided by k while calling it the "mean of previous k". |
| K488 | S40-F06 | undefined | S40 never gives the label threshold α. |
| K489 | S40-R59 | undefined | S40 does not give the unit of the "t + 5" entry delay, the exit delay or a short rule. |
| K490 | S40-D20 | contradiction | S40's equivariance example shifts in the wrong direction. |
| K491 | S40-C104 | contradiction | S40 Figure 9 softmax outputs sum to 1.02. |
| K492 | S40-C74, S40-C17 | ambiguity | S40 gives 60k parameters for the whole model in one place and for the LSTM in another. |
| K493 | S40-I11, S40-I12, S40-I13 | undefined | S40 does not describe the 4×1@16 layers, the 1×10 stride, the LSTM input or Inception channels. |
| K494 | S40-C14, S40-C17, S40-C18 | undefined | S40 uses early stopping on a validation set it never names for FI-2010. |
| K495 | S40-R44 | undefined | S40 does not give the LSE z-score formula, the first-5-days rule or price/volume statistics. |
| K496 | S40-R01 | ambiguity | S40 says DeepLOB "outperforms all", while baselines have higher accuracy at k = 10 (best F1 throughout). |
| K497 | S41-F09 | undefined | S41's DQN target uses argmax with mismatched subscripts and an undefined r. |
| K498 | S41-F04, S41-F06 | ambiguity | S41 says 60-day span in one place and 60-day window in another, and σ_{t−2} is undefined. |
| K499 | S41-F06, S41-R24 | undefined | S41 does not give σ_tgt or the portfolio volatility target. |
| K500 | S41-R23, S41-C08, S41-C09, S41-C10, S41-R27 | undefined | S41 does not state the test cost rate; training uses 0.0020 and Figure 2 sweeps 1-45 bp. |
| K501 | S41-R19 | undefined | S41 does not give retraining boundaries or the validation split. |
| K502 | S41-I01, S41-F04, S41-F05 | undefined | S41 does not define close normalisation, the 1-3 month return scaling, m(L) or std(q). |
| K503 | S41-D30 | ambiguity | Reader arithmetic: S41 Calmar values are not E(R)/MDD. |
| K504 | S41-C14, S41-C38 | ambiguity | S41 bold cells are not the best values. |
| K505 | S41-R07, S41-R29, S41-R25 | contradiction | S41 says it outperforms baselines, but long-only is better on equity indices. |
| K506 | S41-R09, S41-R31 | ambiguity | S41 says portfolio optimisation is "included in this work" and also leaves it to future work. |
| K507 | S41-C42, S41-C92 | ambiguity | S41's contract list has duplicates and puts the Nikkei under FX. |
| K508 | S42-R57, S42-C14, S42-C28, S42-C34 | contradiction | S42 reports mean/std in one place, the average of the maximum reward in another, and median with 5/95 percentiles in a third. |
| K509 | S42-I02, S42-C28, S42-C30, S42-C37, S42-R07 | ambiguity | S42 calls its method PE-TS1, PE-TS-∞ and PE-TS. |
| K510 | S42-R45, S42-C17 | ambiguity | S42 ranks with "E-XX" while Figure 4 orders PE > P > DE > D. |
| K511 | S42-C30, S42-C36 | ambiguity | S42 gives noise as 0-20% in one place and 10% in another. |
| K512 | S42-F19 | undefined | S42 eq.2 does not say whether it is a variance or a standard deviation. |
| K513 | S42-R36, S42-R38, S42-R39, S42-R41, S42-F10, S42-F16 | undefined | S42 does not give TaskHorizon, K, NSamples, T or the CEM settings for the main runs. |
| K514 | S42-F10, S42-F16 | ambiguity | S42 plans T + 1 actions for horizon T. |
| K515 | S42-R52, S42-F18, S42-R53 | ambiguity | S42 says variance is bounded by training data, but uses learned bounds with an unsized penalty. |
| K516 | S42-R30 | ambiguity | S42 announces "four" propagation methods but describes three. |
| K517 | S42-F07 | undefined | S42 prints loss_D as "MSE" unsquared. |
| K518 | S38-F21, S38-R60 | ambiguity | S38 gives θ_OU five components but calls it "4-dimensional". |
| K519 | S38-F22, S38-F19 | ambiguity | S38 indexes θ_OU by l = 1..L from t−1, while inputs start at t−L−1. |
| K520 | S38-F13 | ambiguity | S38 allocation uses θ_{n,t} in one place and θ_{n,t−1} in another. |
| K521 | S38-F16, S38-R44 | ambiguity | S38 eq.4 penalises γ·Var, while footnote 3 uses the standard deviation; this changes the mean-variance objective. |
| K522 | S38-C14, S38-C15, S38-C16 | contradiction | S38 sets D_size = 3 in one place and 2 in another. |
| K523 | S38-F31 | undefined | S38 writes x^(2) = ReLU(y^(1)) without defining it. |
| K524 | S38-F36, S38-F37, S38-R26, S38-F44 | contradiction | S38 gives transformer head outputs as ℝ^{L×D/H} and ℝ^{L×D}, and θ ∈ ℝ^H. |
| K525 | S38-F43, S38-F45, S38-F44, S38-F30 | undefined | S38 leaves F undefined in App. B.C and transposes the W^(0) shape. |
| K526 | S38-F39 | undefined | S38 eq.A.1 writes y_{1,d} where y_{l,d} is meant. |
| K527 | S38-F44, S38-F45, S38-F35 | ambiguity | S38 calls attention "scaled" but applies no 1/√(D/H), and the head index range differs. |
| K528 | S38-C35, S38-C59 | contradiction | S38 gives OU+Thresh FF K = 8 mean 2.8% in one place and 1.0% in another. |
| K529 | S38-C69, S38-C84, S38-C76, S38-C91 | contradiction | S38 Tables III and IV give 4.2/4.6 and 17.4/17.2 for the same entries. |
| K530 | S38-R63, S38-C59 | contradiction | S38 says no pricing error is significant at 1%, while PCA K = 8 has t = 3.0**. |
| K531 | S38-C203, S38-C204, S38-C205, S38-C206, S38-C207, S38-C208, S38-C209 | contradiction | S38 says equally weighted residual results are "around 1% or lower", while Table A.VI gives 2.0% and 1.4%. |
| K532 | S38-C210, S38-C211, S38-C212, S38-C213, S38-C214, S38-C215, S38-C216 | ambiguity | S38 calls IPCA residuals "close to uncorrelated" and "highly correlated" (R² 84-89%). |
| K533 | S38-C196, S38-C197 | contradiction | S38 pairs 1250/750 days with "three and five years" in reversed order. |
| K534 | S38-C239, S38-C240, S38-C241, S38-C242, S38-C243, S38-C244 | ambiguity | S38 calls PCA results with frictions "very similar" while Sharpe is negative at K = 10 and 15. |
| K535 | S38-C193, S38-C194, S38-C195 | undefined | S38 does not define FLNB/FLSZ and writes ω^R vs w^R. |
| K536 | S38-R44 | ambiguity | S38 footnote 12 subtracts an annualised μ from daily R inside σ. |
| K537 | S37-R58, S37-C13, S37-C14, S37-C15, S37-C16 | contradiction | S37 says Table V reports the three main measures, but the numbers are in Table I. |
| K538 | S37-R80, S37-D182, S37-C199 | contradiction | S37 says Table A.V correlations are higher than 80%, while Table A.X shows 0.80/0.70/0.78. |
| K539 | S37-D35, S37-D36 | contradiction | S37 describes SVI-SV as "size and value" in one place and "size and investment" in another. |
| K540 | S37-F25, S37-F31 | ambiguity | S37's prose EV denominator is unsquared, while the formula squares it. |
| K541 | S37-F32, S37-F33 | undefined | S37 leaves R̂_{t+1,i} undefined in XS-R², and fn.25 writes XS-R² = 1 − Σα² with different scaling. |
| K542 | S37-R70, S37-C176 | contradiction | S37 calls the market-factor correlation 10% while it is −0.10. |
| K543 | S37-R90, S37-C97, S37-C16 | contradiction | S37 says IPCA-GAN Sharpe is higher for K ≥ 7, but K = 9 gives 0.72 < 0.75. |
| K544 | S37-D63 | contradiction | S37 Table VI caption says ω^{I-XS} while the row says ω^{I-EV}. |
| K545 | S37-D175, S37-R82, S37-D56, S37-D182 | contradiction | S37 says No Frict excludes past returns, yet Figure A.8 shows importance for return features. |
| K546 | S37-D174 | ambiguity | S37 Figure A.7 labels run reverse-alphabetically while bars decrease. |
| K547 | S37-F41, S37-F19 | ambiguity | S37 sets x_t = I_t in one place and a stationary transform in another. |
| K548 | S37-R68, S37-C47 | ambiguity | S37 says cross-sectional R² is "> 90% for all" while Variance is 0.90. |
| K549 | S45-R17, S45-R24, S45-R16 | contradiction | S45 states the target-network update direction differently in the text, Algorithm 1 and Figure 2. |
| K550 | S45-F16, S45-F18 | contradiction | S45's last-period target includes γQ in one place and omits it in another. |
| K551 | S45-F11, S45-F12, S45-F19 | contradiction | S45 limits the next action to [0, q_j − x_j] in one place and [0, q_j] in another. |
| K552 | S45-F21, S45-R22 | contradiction | S45 explores with Binomial(q_Tk, 1/(T_N − T_k)) using the target net in one place and Binomial(q_i, 1/T_i) with the main net in another. |
| K553 | S45-C02, S45-D10, S45-C01 | contradiction | S45 describes INTC prices in the text while Figure 1 shows Facebook. |
| K554 | S45-C15, S45-C33, S45-D46 | contradiction | S45 Table 1 values differ from the histogram insets. |
| K555 | S45-I04, S45-F07 | ambiguity | S45 uses T periods but indexes 0..N−1, and Δt mixes indices. |
| K556 | S45-F23, S45-R31 | ambiguity | S45 takes the price at the start of a second in one place and at the end in another. |
| K557 | S45-F09 | ambiguity | S45 writes q_t − q_{t−1} = x_t with x_t shares sold, a sign mismatch. |
| K558 | S45-R31, S45-D47, S45-F17, S45-F22, S45-D48 | undefined | S45 does not give initial ε, τ, minibatch J, learning rate, episodes, train/test split, "price trend", TIP/TIPQV, p in 4.7, p at i = 0 or the significance test. |
| K559 | S45-I05 | ambiguity | S45 claims s ∈ {2..5} but reports only s = 3, 4. |
| K560 | S43-R71, S43-C13, S43-C46, S43-C47, S43-C12, S43-D81 | contradiction | S43 Figure 1 says "80 of 95 predictors" with data through 2012, while the text has 97 predictors, 85 with t > 1.5, and a sample to 2013. |
| K561 | S43-C34, S43-C122 | contradiction | S43 text gives P × In-Sample −0.653, while Table VII gives −0.674. |
| K562 | S43-C20, S43-C75 | contradiction | S43 calls post-1993 "negative and significant", while the table shows −0.120 (0.074) without stars. |
| K563 | S43-R50, S43-C89 | contradiction | S43 calls the valuation decline "lowest (and significant)", while the table shows 0.186*. |
| K564 | S43-F01, S43-D82, S43-D83, S43-D92 | contradiction | S43 defines the post-sample dummy with a pre-publication condition, while the captions omit it. |
| K565 | S43-F05, S43-D90 | contradiction | S43 builds idiosyncratic risk from twelve industry portfolios in one place and from market and industry in another. |
| K566 | S43-D14, S43-D90, S43-D13 | ambiguity | S43 defines the dividend dummy and dollar volume differently in two places. |
| K567 | S43-D92, S43-D15 | ambiguity | S43 Table VI uses monthly ranks in one place and logs as the dependent variable in another. |
| K568 | S43-R62, S43-R55, S43-C112 | ambiguity | S43 gives conflicting signs for idiosyncratic risk post-publication. |
| K569 | S43-R59, S43-R60, S43-F04 | ambiguity | S43 does not say whether β2 or β2 + β3 is the post-publication effect. |
| K570 | S43-C16 | ambiguity | S43 reports "−0.210 basis point" while coefficients are in percent. |
| K571 | S43-C62, S43-C96, S43-C97, S43-C99, S43-C110, S43-C114, S43-C120, S43-C124, S43-C126 | undefined | S43 does not say whether parenthesised figures are standard errors or p-values, and stars disagree with them. |
| K572 | S43-C106, S43-C97 | ambiguity | S43 P × Div. duplicates column 5 values. |
| K573 | S43-C69 | ambiguity | S43 gives 51,944 and 51,851 observations. |
| K574 | S43-D86 | undefined | S43 defines I-Time, S-Time and P-Time but never uses them. |
| K575 | S43-F03, S43-F06, S43-F01, S43-R39 | ambiguity | S43 uses α_i fixed effects alongside time-invariant regressors and leaves e_it undefined. |
| K576 | S44-C32 | contradiction | Reader arithmetic: S44 fn.22's expression gives about 0.581, against the printed 0.8543 and text 85.4%. |
| K577 | S44-C36, S44-C35 | contradiction | Reader arithmetic: S44 fn.26's expression gives about 0.0658, against the printed 0.0534 and text 6.6%; fn.25-26 use 0.013 as the SD of absolute flows while Table 2A gives 0.025. |
| K578 | S44-F02, S44-F07, S44-D66 | ambiguity | S44 defines turnover as volume/shares in one place, dollar volume/market cap in another, and split-adjusted in a third. |
| K579 | S44-I12 | contradiction | S44 reverses the flows/mispricing replacement. |
| K580 | S44-F13 | undefined | S44 eq.5 has an outer sum, and per-ETF ownership and fund flows are undefined. |
| K581 | S44-F13, S44-I12 | ambiguity | Look-ahead: S44 Tables 5, 8 and 9 mix (t) and (t−1) lags and monthly-average vs prior-day ownership. |
| K582 | S44-F02 | ambiguity | S44 gives ETF ownership as a fraction in one panel and a percentage in another. |
| K583 | S46-C03, S46-C38, S46-C45, S46-C46 | contradiction | Reader arithmetic: S46 says net Sharpe is "about 20% better", while Table II gives 0.58/0.46 (about 26%) and 0.53/0.39 (about 36%). |
| K584 | S46-F36, S46-C10 | ambiguity | S46 converts mean-reversion rates 0.2519/0.0034/0.0010 to half-lives 2.4/206/700 without stating the formula. |
| K585 | S46-C11, S46-D37 | ambiguity | S46 shrinks correlations by 50% in one place and the covariance by 50% in another. |
| K586 | S46-F45, S46-F46 | ambiguity | Reader algebra: S46 (A.15) equals (A.14) only if Λ̄ commutes with Σ. |
| K587 | S46-D46 | ambiguity | Reader algebra: S46's symmetry in (λρ/(1−ρ), γ) conflicts with (A.24). |
| K588 | S46-F54 | ambiguity | S46 (A.28) drops a γ/λ factor. |
| K589 | S46-D78, S46-C15, S46-C16, S46-R33 | ambiguity | S46 Table II caption labels differ from row labels, and the panel λ values are not printed. |
| K590 | S46-X02 | undefined | S46 refers to "standard conditions" on Φ for stationarity without stating them. |
| K591 | S46-C34 | undefined | S46 has NaN volume for tin while λ is calibrated from volume. |
| K592 | S48-F04, S48-R10 | undefined | S48 eq.4 divides by std(z) with z undefined, while the prose compares /q/ with 1.41 × the past-year SD. |
| K593 | S48-F09 | undefined | S48 does not say how the summed signal Ỹ becomes a position. |
| K594 | S48-C02, S48-F36 | ambiguity | Look-ahead: S48 computes the ex-ante volatility as a 60-day span EWM "on r_{t,t+1}" (a forward return), and does not say whether σ is daily or annualised. |
| K595 | S48-R21, S48-C23, S48-C24, S48-C30, S48-C41, S48-C49 | contradiction | Reader arithmetic: S48's "LSTM beats the Sharpe-optimised MLP by 44%" matches Exhibit 3, not Exhibit 2. |
| K596 | S48-D31, S48-R23 | ambiguity | S48 labels "daily volatility" values of about 0.155 that look annualised. |
| K597 | S48-R16 | ambiguity | S48 applies dropout to eq.26, which is the MLP hidden state. |
| K598 | S48-I03, S48-R34, S48-R20, S48-C53, S48-R29, S48-F39 | undefined | S48 does not give day counts for the 1/3/6-month normalised returns, the winsorised series, the method for portfolio rescaling to 15%, or the rebalancing-cost formula and c units. |
| K599 | S48-D26 | ambiguity | S48 writes σ_t^(1) in one place and σ_1^(1) in another in Ω. |
| K600 | S48-C136, S48-C148, S48-D95 | ambiguity | S48's FX table includes a bond and the Nikkei, and the asset-class list omits equities. |
| K601 | S51-D69, S51-C33, S51-C34 | contradiction | S51 says FinBERT-domain is best, but Table 4 bolds FinBERT-task F1. |
| K602 | S51-D70, S51-C36, S51-C37, S51-C38, S51-C39, S51-C40, S51-I06 | contradiction | S51 describes "four settings" with baseline "NA", while there are five settings and the baseline is "None". |
| K603 | S51-C69, S51-C70, S51-C71, S51-C72 | contradiction | S51's 73%/5% sentence contradicts the confusion matrix (off-diagonal cells sum to 0.15: positive-neutral about 67%, positive-negative about 13% of failures). |
| K604 | S51-I08, S51-D90 | contradiction | S51 Example 1 says "Predicted: Negative" while the explanation says neutral. |
| K605 | S51-C12, S51-D55, S51-D66, S51-D68, S51-D72 | ambiguity | S51 does not say which experiments use hold-out and which 10-fold CV. |
| K606 | S51-D82 | ambiguity | S51 says fine-tuning after Layer-9 is the same, while §7 fine-tunes the last 2 layers; "last k" vs "First layer unfreezed" indexing differs. |
| K607 | S51-C73 | ambiguity | S51's "+15% accuracy" may be relative or in points. |
| K608 | S51-C74, S51-C28 | ambiguity | S51 gives 500 examples in one place and 250 at 80% in another. |
| K609 | S51-I01, S51-C15 | ambiguity | S51 gives the ULMFit head as two linear layers in one place and one FC layer in another. |
| K610 | S51-F03, S51-F04 | ambiguity | S51's discriminative learning-rate notation and base layer are unclear, and weighted CE is used both as a metric and as the training loss. |
| K611 | S51-F02, S51-C16, S51-C10, S51-D77 | undefined | S51 does not give the STLR turning point (vs warm-up 0.2), optimizer, further pre-training settings, FiQA hyperparameters, TRC2 keywords, or BERT base vs large. |
| K612 | S52-D10, S52-D25 | contradiction | S52 describes "five layers" in one place and "four components" in another; the bullets and Figure 1 show five. |
| K613 | S52-R07, S52-R32, S52-F02 | contradiction | S52 says it uses RLHF in one place and RLSP instead of RLHF in another. |
| K614 | S52-C03, S52-C06, S52-C07 | ambiguity | S52 gives 6.17B → 3.67M trainable parameters without naming the base model, and 8.3M for Llama-3.1-8B at r = 8. |
| K615 | S52-C06 | contradiction | Reader arithmetic: S52 calls 8.3M "well below 0.1%" of 8B, which is about 0.104%. |
| K616 | S52-F01, S52-R30, S52-F02 | undefined | S52 does not give the label thresholds θ_p, θ_n, θ, the horizon, the reward f(dp), dp or the RL algorithm. |
| K617 | S52-C20, S52-C01, S52-C02 | ambiguity | S52 claims about 1000x cost reduction without a full fine-tuning baseline, and "$2.3 rate" has no unit. |
| K618 | S52-R44, S52-R46, S52-D79 | ambiguity | S52 lists per-class P/R and AUC and a BloombergGPT baseline that are not reported. |
| K619 | S52-R12, S52-C11, S52-C12, S52-C13, S52-C14, S52-C15, S52-C16 | undefined | S52 does not list task-layer metrics, split, test size, optimizer, LoRA targets or Table 1 units. |
| K620 | S47-R08, S47-C300 | contradiction | S47 says ENet ρ is tuned, while it is fixed at 0.5. |
| K621 | S47-R13, S47-C301 | contradiction | S47 says GLM tunes λ and K, while #Knots = 3 is fixed. |
| K622 | S47-R18, S47-C302, S47-R47 | contradiction | S47 says RF B is tuned, while #Trees = 300 is fixed; features are "say √P" while a grid is tuned. |
| K623 | S47-R16, S47-R48, S47-F57 | ambiguity | S47 gives GBRT ν ∈ (0, 1) in one place and (0, 1] in another. |
| K624 | S47-F16, S47-F45, S47-I02 | ambiguity | S47 gives θ as K × N in one place and K × P in another. |
| K625 | S47-F49 | contradiction | S47's lasso proximal operator has a leading factor λ in λS(θ, λγ). |
| K626 | S47-F30 | ambiguity | S47 eq.20 uses n_3 and n_{3,t+1} and "year t+1" with monthly t. |
| K627 | S47-C28 | contradiction | S47 says "especially PCR" though PLS is higher. |
| K628 | S47-C92, S47-C61 | contradiction | S47 says linear methods fail, while ENet+H reaches 0.75. |
| K629 | S47-D91, S47-C126, S47-C98 | contradiction | S47 Table 6 claims to omit deterioration yet prints negatives, and says all fail while UMD is 0.01. |
| K630 | S47-C402, S47-C69 | ambiguity | S47 Table A.7 omissions conflict with Table 5 signs. |
| K631 | S47-D76 | ambiguity | S47 says importances "sum to one" but plots them on a 0-100 scale. |
| K632 | S47-R38, S47-D86 | contradiction | S47 text names idiovol while Figure 7 shows acc. |
| K633 | S47-D240 | contradiction | S47 Table A.10 says "Equally Weighted" while the note says value weighted. |
| K634 | S47-D238 | ambiguity | S47 Table A.8 says 25 portfolios but has 30 rows, and mixes MOM and UMD. |
| K635 | S47-D81, S47-C60 | ambiguity | S47 Figure 6 units are ×10^-3 while the text says monthly percentage. |
| K636 | S47-R32, S47-C297 | ambiguity | S47's list of Huber versions does not match Table A.5 columns. |
| K637 | S47-D217, S47-C241 | undefined | S47 does not give Adam settings, early-stopping h, BN ε, the learning-rate symbols, or Ẽ and n in the bottom-up formula. |
| K638 | S49-D35, S49-C12 | contradiction | S49 gives the PC2 p-value as "11%" in one place and 0.10 in another. |
| K639 | S49-D54, S49-C108 | contradiction | S49 says out-of-sample Sharpe is between 0.63 and 0.87, while anomaly timing reaches 0.96. |
| K640 | S49-C113, S49-C111, S49-C1 | contradiction | S49 gives SDF variance 1.67/1.71 against utility 1.66/1.69. |
| K641 | S49-C126, S49-C220 | contradiction | S49 writes "from 2.97 from 3.54" while the table gives 2.96. |
| K642 | S49-D69, S49-D144 | contradiction | S49 says the mean-predictability correlation is "close to zero" in one place and −20% in another. |
| K643 | S49-D63, S49-C114 | ambiguity | S49 does not say whether the 0.29 SD of market-timing SDF variance is for multi-predictor or bm-only. |
| K644 | S49-C2, S49-I2 | ambiguity | S49 says the first five PCs explain 60% in one place and "nearly two-thirds" in another. |
| K645 | S49-C18, S49-C21, S49-C30 | ambiguity | S49 says "only two below −1%", with values −4.7 and −1.0. |
| K646 | S49-F10, S49-F5, S49-F14, S49-F38, S49-F45, S49-F51, S49-F28 | undefined | S49 leaves Σ_{Z,t}, β_jt, the transposed δ, bm^F_t, c, u, β_i, X_{t+1}, R²_{j,i} and Σ_{R,t} undefined. |
| K647 | S49-F49, S49-F47, S49-F42 | ambiguity | S49 uses R²_max with two meanings and λ_i for both an eigenvalue and a loading. |
| K648 | S50-C47, S50-C09, S50-C11, S50-F60, S50-F59, S50-F40, S50-F41 | undefined | S50 never expands "KMP" and leaves b_*, c in eq.5.26, γ_t and Σ_ε undefined. |
| K649 | S50-F08, S50-F05 | contradiction | S50 writes the Stieltjes transform with (Ψ − zI)^{−1} while ridge uses (zI + Ψ)^{−1}. |
| K650 | S50-F02 | contradiction | S50 defines β as the "covariance with M" while the formula is Cov/Var. |
| K651 | S50-F44 | contradiction | S50 says the error rate is "bounded below by τ" while the formula gives E(F)/N ≤ τ. |
| K652 | S50-F41 | contradiction | S50 calls γ′Σ^{−1}γ the Sharpe ratio, though it enters squared. |
| K653 | S50-F56, S50-R150 | contradiction | S50 eq.5.22 maximises while the text says "inner minimization". |
| K654 | S50-F50 | contradiction | S50 eq.5.13 minimises over w while the objective is in β. |
| K655 | S50-F48, S50-F17, S50-F14 | ambiguity | S50 omits a transpose (Ch.5 fn5), has a dimension mismatch in eq.3.11, and writes a GAM over P variables with Q × 1 coefficients. |
| K656 | S50-D26, S50-C19, S50-C47, S50-D30 | ambiguity | S50 Table 3.5 caption names drawdowns and turnover not in the table, Table 3.1's 12-month row has identical halves, Figure 3.3's x-axis label mismatches its bars, and Table 4.1 does not explain parentheses and stars. |
| K657 | S54-I11, S54-I12, S54-I14 | contradiction | S54 uses h_t for both shares owned and the high price. |
| K658 | S54-I15, S54-F03, S54-F01 | contradiction | S54 uses v_t for volume and R_t = v_t − v_{t−1} for portfolio value change. |
| K659 | S54-I16, S54-F03 | contradiction | S54 uses R_t for both RSI and the per-period value change. |
| K660 | S54-F03, S54-C16 | undefined | S54's Sharpe reward and metrics have no risk-free rate or annualisation. |
| K661 | S54-F04, S54-X01 | undefined | S54's turbulence index does not define the prime, the history window, the threshold or what "gradually" means. |
| K662 | S54-I04, S54-I19, S54-R26 | contradiction | S54 says adaptive DDPG is provided, while the user example builds it. |
| K663 | S54-R05, S54-I08, S54-C04, S54-C05, S54-C06, S54-C07, S54-C08, S54-C09, S54-C10, S54-C11, S54-C12 | ambiguity | S54's algorithm lists differ, and Figure 2's actor-critic inputs and outputs are unclear. |
| K664 | S54-R42, S54-R38, S54-D09, S54-I06 | contradiction | S54 lists "information penetration" as the third use case in one place and portfolio allocation in another. |
| K665 | S54-C17 | ambiguity | S54 lists five baselines but results show Min-Var and indices. |
| K666 | S54-C13, S54-C14, S54-C15, S54-D37, S54-D43 | ambiguity | S54 Figure 3 tests from 2016 while tables use 2019-2020. |
| K667 | S54-C01, S54-I05, S54-C03, S54-R25 | undefined | S54 does not name the six datasets or five exchanges and gives no data-format instructions. |
| K668 | S54-C22, S54-C27, S54-C31 | ambiguity | S54 tables may contain errors (a duplicated 33.41%, final values all ending in 1,120). |
| K669 | S55-D27, S55-D47 | contradiction | S55 calls GOOG small-tick and INTC large-tick in one place, and INTC "a small-tick stock" in another. |
| K670 | S55-F07 | ambiguity | S55 eq.5 has r on both sides where p_t is presumably meant. |
| K671 | S55-F06, S55-F07, S55-F08 | ambiguity | S55 uses s for two-sided time in eq.4 and a horizon in messages in eq.5 and Figure 8. |
| K672 | S55-F04, S55-F05, S55-F02, S55-I10 | ambiguity | S55 calls ŷ logits in one place and probabilities in another. |
| K673 | S55-I08, S55-I14, S55-I06, S55-I02, S55-I05 | undefined | S55 does not give the dt token count or precision, nanoseconds vs seconds, or the digit-group to token map. |
| K674 | S55-I04, S55-R14, S55-I06 | ambiguity | S55 reference field holds the original size in one place and the "delta size"/"cancelled size" in another. |
| K675 | S55-C02 | ambiguity | S55 uses "12 days" for validation/test with a 12-27 November gap. |
| K676 | S55-I13, S55-D36 | ambiguity | S55 Figure 3 writes b(t+1) = sim(b(t), m(t)) against a generated m(t+1). |
| K677 | S55-C09, S55-R24 | ambiguity | S55 does not say whether "6 S5 layers" is combined or total. |
| K678 | S55-I03, S55-I09, S55-I11, S55-R25, S55-D49, S55-R39 | undefined | S55 does not give P, H, L, L_m, L_b, learning rate, batch, epochs, token IDs or state size, does not define the Figure 8 band, and gives no numbers for "competitive with deep learning". |
| K679 | S53-I02, S53-I17 | contradiction | S53 Figure 1 predicting date is 2022-01-25, while Figure 3 shows 2023-01-25. |
| K680 | S53-C09, S53-F05, S53-C10 | ambiguity | S53 says the ratio θ_l "decreases to threshold 5", while importance is purged at 5. |
| K681 | S53-R18, S53-C10, S53-C14 | ambiguity | S53 scales to [0, 1] before summing, but purges before scaling and adds 5 points; the method is not given. |
| K682 | S53-I22, S53-R07, S53-R20, S53-C15, S53-F07, S53-F08 | undefined | S53 does not define M look-back, "brief period", access-counter criteria, action_t encoding, n or R_f. |
| K683 | S53-D64, S53-C21, S53-C22 | contradiction | S53 says TSLA/NFLX have the lowest volatility and MDD, while Table 2 bolds GA volatility. |
| K684 | S53-D65, S53-C50 | contradiction | S53 says others "yield negative values", while GA COIN is +3.4627. |
| K685 | S53-D64, S53-C21, S53-C28 | ambiguity | S53 says CR surpasses 0.35 while the column is in percent (61.78, 36.45, 23.26). |
| K686 | S53-D73, S53-C69 | contradiction | S53 says davinci/Llama2 have the lowest volatility and MDD, against Table 3 MDD values. |
| K687 | S53-C72, S53-C73 | contradiction | S53 Table 4 B&H daily volatility is 3.9527 vs 3.8050, the annualised row repeats daily, and self-adaptive is 2.7419 vs 2.5960. |
| K688 | S53-D61, S53-C63, S53-D60, S53-C16, S53-C55 | contradiction | S53 extends the TSLA test from 2022-02-11 while Figure 7's axis starts 2022-07, and data start 2021-08-15 while training starts 2021-08-17. |
| K689 | S53-R27 | contradiction | Look-ahead: S53 selects the risk setting on test-period cumulative return. |
| K690 | S53-R21, S53-I25 | ambiguity | S53 trades a single share while the prompt asks how many shares are held; Hold in eq.7 is not stated. |
| K691 | S56-C04, S56-C15 | ambiguity | S56 calls σ² a standard deviation. |
| K692 | S56-C14, S56-C16 | contradiction | S56 gives 1000 two-body trajectories in one place and 200 × 50 in another. |
| K693 | S56-F08 | ambiguity | S56 eq.5 pendulum form differs from the textbook. |
| K694 | S56-F09 | ambiguity | S56 eq.6 has a plus sign and squared distance, and four (p, q) pairs for eight degrees of freedom. |
| K695 | S56-I02, S56-F03, S56-I13 | contradiction | S56 Figure 1 output labels conflict with eq.2 and Figure A.1(b). |
| K696 | S56-D04, S56-D38, S56-C22, S56-C23, S56-C25 | contradiction | S56 says the HNN "trains faster and generalizes better", but also "trains as quickly", and the baseline has lower test loss on tasks 2, 3 and 5. |
| K697 | S56-D38, S56-C23 | contradiction | S56 says the HNN is tied with the baseline on loss, against the real-pendulum row. |
| K698 | S56-C32 | undefined | S56 does not define bold or ± and Table 2 bolds the baseline. |
| K699 | S56-C08, S56-C09, S56-C10, S56-C11, S56-C27, S56-C30 | ambiguity | S56 §3.1 has no weight decay while App. A uses 1e-4. |
| K700 | S56-R10, S56-R11, S56-R06, S56-C12, S56-D42 | undefined | S56 does not give task 5 loss weights or split, the energy-MSE horizon, the solve_ivp method or the task 3 noise level. |
| K701 | S56-F11, S56-F06 | ambiguity | S56 eq.7 derivative target sign and time unit are unclear, and un-squared norms are called L2 loss. |
| K702 | S58-F25 | contradiction | S58 eq.15 puts a λ^a term in the second max under δ^b. |
| K703 | S58-F32, S58-F33, S58-F34, S58-F36, S58-F40 | contradiction | Verifier arithmetic: with expansion (22) θ = θ0 + qθ1 + ½q²θ2 and (16), r^b = θ1 + ((1+2q)/2)θ2, but S58's printed (23)/(24) are twice as large, and (25), (29), (30) follow the printed forms; the expansion as written gives r = s − ½qγσ²(T − t). |
| K704 | S58-R15 | contradiction | S58 says quotes are computed "at time T" where t is meant. |
| K705 | S58-F21, S58-F22, S58-C02 | undefined | S58 leaves K, B and q_max undefined and γ unnamed. |
| K706 | S58-X11 | undefined | S58 gives no units for T, t, dt, σ, A or k and no value for the "typical tick time". |
| K707 | S58-R10, S58-F40 | ambiguity | S58 says exponential intensities "coincide", which holds only for the linear approximation. |
| K708 | S58-D28, S58-R18 | undefined | S58 does not define the scope of the symmetric strategy's average spread, profit marking, or double fills in one dt. |
| K709 | S57-F73, S57-F72, S57-F27 | contradiction | S57 eq.64 ‖Φ‖ = 1 − (V/E)^{1/2} is negative when V > E. |
| K710 | S57-R58, S57-R56 | contradiction | S57 prints the trend-following and mean-reverting scenarios with the same kernels. |
| K711 | S57-F77, S57-D40, S57-D41 | contradiction | S57's HIM eq.65 sets φ^(s) = 0 yet cross terms use φ^(s), has f(r_1), and "dN^1 (resp. dN^1)". |
| K712 | S57-F09, S57-F06 | contradiction | S57 Proposition 2 writes the exponential kernel e^{βt} without the minus sign of the definition. |
| K713 | S57-C04, S57-F39 | contradiction | S57 Figure 3's crossover uses β while eq.34 uses γ. |
| K714 | S57-X06, S57-X04, S57-D11 | ambiguity | S57 says "spectral norm" where the spectral radius is meant. |
| K715 | S57-C24, S57-I10, S57-C15, S57-C31, S57-R45, S57-C42, S57-R64, S57-C51, S57-F83, S57-C49, S57-I16 | contradiction | S57's Appendix A table conflicts with the text for [42] vs [6], [27] D = 1 vs 3, [69] D = 2 vs 4, [49] exponential vs logistic normal, and [12] exponential vs sum of exponentials. |
| K716 | S57-I05, S57-R38 | contradiction | S57 Figure 6 caption reverses the attribution. |
| K717 | S57-F96, S57-F94 | ambiguity | S57 eq.75 drops the factor 2 of eq.73. |
| K718 | S57-F88 | ambiguity | S57 thinning step 3 uses λ_t where λ^(tot) is meant. |
| K719 | S57-R32 | ambiguity | S57's clustering index runs 1 ≤ i ≤ N where D is meant. |
| K720 | S57-F60, S57-X04 | ambiguity | S57 calls (H) "criticality" while it is the stability condition. |
| K721 | S57-C02, S57-F53, S57-R87 | ambiguity | S57 writes h(x) as an indicator, uses s twice in eq.48, and calls a scaling limit the [56] model "Eq. 53". |
| K722 | S57-F81, S57-F84, S57-F31 | undefined | S57 leaves μ_t, m and X_±(t) undefined. |
| K723 | S59-I02, S59-C06 | contradiction | S59 gives the Vodafone sample as May 2000-Dec 2002 in one place and 1999-2002 in another. |
| K724 | S59-C16, S59-I09 | contradiction | S59 says R_l rises by a factor 2 between l = 1 and 1000 in one place and between 1 and 100 in another. |
| K725 | S59-I14, S59-C20 | contradiction | S59 Figure 14's legend slope is 2.14 in one place and 2.86 in another. |
| K726 | S59-F36, S59-F50, S59-F142 | contradiction | S59 writes β_c = β = (1 − γ)/2 in one place and β = 1 − γ/2 in another. |
| K727 | S59-F06, S59-F55 | contradiction | S59 writes H = 1 − γ/2 in one place and H = 1/2 − β in another. |
| K728 | S59-X13, S59-F36, S59-D87 | ambiguity | S59 says "if and only if 0 < β < 1" while also requiring β = β_c. |
| K729 | S59-F113, S59-F114 | contradiction | S59 gives S ≈ 2μ/ρ(0) in one place and 0.28μ/ρ(0) in another. |
| K730 | S59-F108, S59-F109, S59-F110, S59-F111, S59-F112 | contradiction | S59 G_min sign switches between − and + across eqs.9.2-9.5 and fn.27. |
| K731 | S59-F26, S59-F78, S59-F80 | ambiguity | S59 gives different MRR R_l variants. |
| K732 | S59-C15, S59-C23 | ambiguity | S59 gives 87% in one place and 85% in another. |
| K733 | S59-I16, S59-C22 | contradiction | S59 Figure 16 shows positive Δ only while the text says positive and negative. |
| K734 | S59-I13, S59-F90 | ambiguity | S59 writes β^{−1} in one place and (1 − β)^{−1} in another. |
| K735 | S59-C33 | ambiguity | S59 writes τ^{α_M} with α_M ≈ 1.6 as decaying, without a minus sign. |
| K736 | S59-F104, S59-F105 | ambiguity | S59 eq.8.6 ω sign differs. |
| K737 | S59-C07, S59-C08, S59-C10, S59-F09, S59-C17, S59-F129, S59-D162 | ambiguity | S59 gives γ between 0.5 and 0.7 across markets, and Vaglica exponents differ from 1.5. |
| K738 | S59-D91, S59-D84, S59-F39 | ambiguity | S59 does not say whether the predictor belongs to the liquidity provider or the taker. |
| K739 | S59-X17 | ambiguity | S59 compares buy-after-buy with sell-after-sell inconsistently. |
| K740 | S59-F120, S59-F106, S59-R05, S59-F35 | undefined | S59 does not define P(0), p0, nv = V, b in eq.8.7, the Glosten-Milgrom update, I(γ, β) or the fit values A, l0. |
| K741 | S60-C02, S60-C56 | contradiction | S60 says 3.71% under the "heaviest cost regime", which is BM04 at 36 bps, while the heaviest regime is BM11 at 60 bps with 2.1552%. |
| K742 | S60-C05, S60-D125 | contradiction | S60 calls the issue "previously undocumented" though it describes a "cryptic docstring". |
| K743 | S60-D16 | contradiction | S60 defines ES as CV and DAF against a zero-cost baseline in one place, while eq.5 uses ES^range as primary with BM01 as reference. |
| K744 | S60-R03 | contradiction | S60 says "both variants reported", but ES^cv is not printed. |
| K745 | S60-C163 | contradiction | S60 says ES scales with cost intensity, but ES for BM04 is below BM03. |
| K746 | S60-D105 | contradiction | S60 Figure 8 uses $1B AUM in one place and $1M in another. |
| K747 | S60-D81, S60-D77, S60-D110 | contradiction | S60 figure captions do not match their contents (Figure 6 Lin's CCC vs ES colour bar, Figure 3 axes, Figure 11 box plots). |
| K748 | S60-C124, S60-C125 | contradiction | S60 excludes the ablation from the permutation test, yet reports p = 0.0001 for it. |
| K749 | S60-C126 | contradiction | S60 places bootstrap CIs "in Appendix C", which does not contain them. |
| K750 | S60-C10, S60-C30 | contradiction | S60 gives BM08 a rolling 6-month window in one place and a 2018-2019 training period in another. |
| K751 | S60-F07 | ambiguity | S60 Conjecture 1 counts N events in one place and N trades in another. |
| K752 | S60-I10, S60-F15 | ambiguity | S60 Algorithm 1 reuses T, leaves p_t undefined and charges cost on pre-cost V_t while targeting V_t^net; the order of cost and rebalancing is undefined. |
| K753 | S60-C40, S60-C107, S60-C127, S60-I18 | undefined | S60 does not give the pairwise divergence formula, CSI_sharpe frac, the "+" suffix, score units, benchmark selection rules and weights, or the 0.18% floor. |
| K754 | S60-C59, S60-D74, S60-C137 | contradiction | S60 tier membership and bug-frequency counts are inconsistent across §5.2, §6.4, §7.1 and §8. |
| K755 | S60-D02, S60-C05, S60-C43 | ambiguity | S60 says engines "agree exactly" at zero cost, while divergences of 1e-7/1e-8 appear. |
| K756 | S61-F48, S61-F49, S61-R39, S61-D22, S61-F52, S61-D14, S61-D16 | ambiguity | S61 states thresholds with ≥ in one place and > in another (≤ vs <), and defines a false discovery as "nonpositive" in one place and "negative" in another. |
| K757 | S61-D20, S61-C72, S61-R75 | ambiguity | S61 says SE_ols is the diagonal of the alpha covariance Σ̂ without a square root, and Σ̂ is the residual covariance in one place and Σ̂/T in another. |
| K758 | S61-F44 | ambiguity | S61's τ_w² estimator sums i = 1..N while there are NK elements. |
| K759 | S61-C51, S61-F45, S61-C91 | ambiguity | S61 gives the BY critical t as 2.7 in one place and uses 2.78 as the cutoff in another. |
| K760 | S61-F28, S61-R14 | ambiguity | S61 eq.18 uses strict < while p.15 uses ≤. |
| K761 | S61-F31, S61-F32, S61-F37, S61-F57, S61-F59 | ambiguity | S61 writes the prior mean as α^o, α_0 and α^0. |
| K762 | S61-C66, S61-C67, S61-C11, S61-C53, S61-C55 | ambiguity | S61 Figure 6 labels World 82.4% as "EB - Region" while it is the global model; US is 81.5%. |
| K763 | S61-R65, S61-F41, S61-F43 | ambiguity | S61 calls the band a "95% CI" while it is ±2 posterior SD, and elsewhere 1.96. |
| K764 | S61-D17 | undefined | S61 does not define ĉ, ŝ, t_0^i or the parentheses in Figures 7-8, and the Internet Appendix is not included. |
| K765 | S62-F03 | contradiction | S62 eq.5 defines the best bid as a min, where the best bid must be the max. |
| K766 | S62-I13 | contradiction | S62 Table 3 caption says N = 100 while rows use N = 10, 100 and 1000. |
| K767 | S62-I16, S62-I07 | contradiction | S62 Figure 1 shows "Msg Features (6)" with 8 entries and swaps OID/TID order against eq.6. |
| K768 | S62-C43, S62-C46, S62-C42, S62-C01 | contradiction | S62 cites "5x speedup in Table 2" while it appears in §5.3/Table 6, and gives 7x vs 5x speedups in different contexts. |
| K769 | S62-I14, S62-I15 | ambiguity | S62 Table 4 caption refers to Table 2 (likely Table 3), and claims "more than 1000 books" while Table 5 stops at 1000. |
| K770 | S62-C22 | ambiguity | S62 starts initial OIDs at −9000 while cancels require < −9000, and P_cancel is undefined. |
| K771 | S62-F11, S62-F05, S62-R14, S62-I17, S62-I18, S62-R11, S62-F08, S62-I29 | undefined | S62 leaves eq.10's "Σ Q_j < task size" role, n, ticksize, max_int, N_orders/N_features/N_trades vs N, P_a, Q_ask, Q_bid, n_obs, n_act, task size/side and the action-to-quantity map undefined. |
| K772 | S62-F01 | ambiguity | S62 writes Q_a′ without a max(0, ·) clamp. |
| K773 | S64-F09, S64-F07, S64-D19 | undefined | S64 leaves m in r_N(t) undefined, sums j = t−N..t (N + 1 terms) scaled by 1/N, and gives no ε(j) when there is no market order. |
| K774 | S64-F05, S64-F06 | ambiguity | S64 eqs.2-3 are missing parentheses. |
| K775 | S64-I13, S64-I14, S64-D19, S64-D17 | undefined | S64 does not give the type/side code mapping; D19 uses +1 = sell, and side/quantity are reversed by "respectively". |
| K776 | S64-I15, S64-R50, S64-F10 | ambiguity | S64 gives depths in ℤ in one place and normalised to [−1, 1] in another, and does not give qty type values or ranges. |
| K777 | S64-I11, S64-R56, S64-C08 | undefined | S64 does not give T, k, layer sizes, optimizer, learning rate, epochs, GP coefficient or train/test calendar dates ("3 to 4 days" per stock). |
| K778 | S64-R37, S64-F04 | ambiguity | S64 does not say which depth sign is bid and which ask. |
| K779 | S64-D27, S64-C10, S64-R69 | ambiguity | S64's λ list conflicts with (0, 1], titles say "~10%", and a buy-only burst is reported. |
| K780 | S64-D28, S64-I23, S64-I25, S64-I26 | undefined | S64 does not give the normalised mid-price method or the unit of "window=30". |
| K781 | S64-R41, S64-R49 | ambiguity | S64's CGAN uses explicit gamma inter-arrivals and beta-binomial queue position without saying where they enter. |
| K782 | S66-C11, S66-C07, S66-R29 | ambiguity | Look-ahead: S66 calls P2 (from July 1, 2024) "post-cutoff" for DeepSeek 3.2, whose cutoff is July 2024, so P2's first month overlaps the cutoff. |
| K783 | S66-D14, S66-D15, S66-C21, S66-C22, S66-R47 | contradiction | S66 says standard models degrade as they scale, but 70B P2 is +4.02 against 8B −3.42, and "relative to the peak" is undefined. |
| K784 | S66-C28, S66-C19, S66-C20 | ambiguity | S66 calls Mean Reversion the "worst strategy" without a measure, while MA Crossover and Random Noise have the lowest alphas. |
| K785 | S66-R44 | ambiguity | S66 gives Random Noise ±40/20% as probabilities in one place and weights in another. |
| K786 | S66-R37, S66-R39, S66-R32, S66-R46, S66-F01, S66-D11 | undefined | S66 does not define the top/bottom half of five tickers, "insufficient history", initial capital, costs, return convention, R_LLM/R_B&H, agent weight normalisation or shorting. |
| K787 | S66-R41 | undefined | Look-ahead: S66 does not say how SMA 50/100 are warmed up inside a 6-month window. |
| K788 | S66-C01 | ambiguity | S66's "alpha decay exceeding −15 pp" has no stated direction. |
| K789 | S65-C61, S65-C64, S65-C67 | ambiguity | S65 counts 1,079/159 events in the text but 913 in Table IX. |
| K790 | S65-C97, S65-C191, S65-C194 | ambiguity | S65 counts 3,289/382 in the text but 341/2,490 in Table XV. |
| K791 | S65-R101, S65-C45 | ambiguity | S65 says "five of seven measures" have intervals above zero, but Volatility's interval is [+0.0, +2.1]. |
| K792 | S65-R140, S65-C75 | ambiguity | S65's pilot with "all four risk rules" gains +7.3 while the study loses −7.5; same name, different setups. |
| K793 | S65-C19 | undefined | S65 gives run coverage per model only in Tables XIII/XIV. |
| K794 | S65-F03 | ambiguity | Look-ahead: S65's check runs "up to the cut" on p.4 and "before the cut" on p.13; whether the cut day itself is checked is unstated. |
| K795 | S65-R55, S65-I12 | contradiction | S65 says the models' training cutoffs fall "before, inside or after the 2026 period", but Table II has none after it (latest June 2026). |
| K796 | S67-F06 | undefined | S67 uses utility with ρ on p.14 while eqs.9-13 use γ; ρ is undefined. |
| K797 | S67-F05, S67-F22 | contradiction | S67 uses σ̲ = 5 in Section 4, σ̄^1 = 5 and σ̄^2 = 7.5 in Section 5 and Figure 5, and eq.18 σ̄ = σ̲ Φ^{−1}(1 − π). |
| K798 | S67-X07, S67-D22, S67-F18 | contradiction | S67 defines bankruptcy as W_t ≤ 0 on p.15 but W_1 < 0 in eq.14. |
| K799 | S67-F18 | ambiguity | Reader derivation: S67's φ_1 normalisation in Section 2 may conflict with App. A eqs.37-42. |
| K800 | S67-D24, S67-R66, S67-F24 | ambiguity | S67 Proposition 4 concerns uninformed speculators while the proof says "When the speculator is informed". |
| K801 | S67-F38 | undefined | S67 leaves b_0 and the superscript i in eqs.44 and 49 undefined. |
| K802 | S67-F22 | ambiguity | S67 writes θ̄ without the asset superscript in eqs.17 and 19. |
| K803 | S67-D26, S67-F20 | ambiguity | S67 Definition 1(iii) cites the VaR eq.6 only, not the short-margin eq.7. |
| K804 | S67-C14, S67-C16 | ambiguity | S67's example values (p_0 = 130, v_1 = 120, Δv = −5, E_0[v] = 140) never state v_0. |
| K805 | S68-I05, S68-F06, S68-C22 | ambiguity | S68 sizes the market order as −Inv in Table 1 and −α·Inv in another place with α unvalued, while α is also the learning rate 0.001. |
| K806 | S68-C25, S68-F13, S68-F14, S68-C21 | ambiguity | S68 uses λ for the trace (0.96) and for LCTC weights. |
| K807 | S68-F03, S68-F04 | undefined | S68 eq.1 writes p = Ref + Dist for both sides; the bid sign is not given. |
| K808 | S68-D15, S68-F06, S68-R32 | ambiguity | S68 makes buy volume negative while −α·Inv clears inventory; the sign of Inv is undefined. |
| K809 | S68-X03, S68-F05 | ambiguity | S68 says the spread must be a multiple of the tick, but uses a moving average of s/2 with no rounding rule. |
| K810 | S68-C57 | ambiguity | S68 Table 5 CRDI.MI and GSK.L full-state cells are identical. |
| K811 | S68-C16, S68-C17, S68-C04 | ambiguity | S68 draws 1000 episodes from about 120 days within 8 months of data without split dates. |
| K812 | S68-C27, S68-C28, S68-F15, S68-I08, S68-I09, S68-I10, S68-I11, S68-D27, S68-C48, S68-C59 | undefined | S68 does not define ε_Floor, the ε_T schedule, the ND-PnL spread window and 10^4 scaling, the market-variable formulas and look-backs, or the consolidated agent's η. |
| K813 | S68-R02, S68-R18, S68-R75, S68-C61, S68-C64, S68-C67 | contradiction | S68 says the consolidated agent beats benchmarks, while Fixed θ = 5 is bold for 3 stocks and bold is undefined. |
| K814 | S71-C14 | ambiguity | S71 sets the horizon T = 16 in the text while Table 4 gives H = 15, and T is also the batch length 64. |
| K815 | S71-R19, S71-F18, S71-D09, S71-R104 | contradiction | S71 trains the reward predictor with the symlog squared loss on p.4 but with the symexp twohot loss on pp.7, 18 and 20. |
| K816 | S71-C64, S71-R122 | contradiction | S71 Table 3 gives the 12M model 1024 recurrent units while "8d" gives 2048. |
| K817 | S71-R38 | undefined | S71 does not give the critic EMA regulariser formula or target, and "KL balance" is undefined. |
| K818 | S71-R66, S71-C03 | contradiction | S71 says Dreamer beats R2D2+ at 1B, but Table 8 has R2D2+ only at 10B. |
| K819 | S71-R71, S71-C06 | contradiction | S71 compares with D4PG, DMPO and MPO, while Table 11 lists DDPG and no MPO. |
| K820 | S70-R27, S70-R20, S70-F29 | contradiction | S70 samples a_{t+1} ~ π_t in one place and a_t ~ π_t in another. |
| K821 | S70-F09, S70-F32, S70-I01 | ambiguity | S70 eq.1 sums k = 0..K while the text says "k = 1...K". |
| K822 | S70-F11, S70-R65, S70-F17 | ambiguity | S70 eq.2 uses Q while pUCT uses the normalised Q̄. |
| K823 | S70-R30, S70-F33, S70-R77 | contradiction | S70 trains board-game rewards with a squared loss in one place and sets l^r = 0 in another. |
| K824 | S70-F33, S70-F34, S70-F35 | ambiguity | S70 Figure S2 losses lack the minus sign of cross-entropy. |
| K825 | S70-C41, S70-C40 | undefined | S70's Reanalyse weights 0.25/1.0 are not in eq.1, and "2.0 samples per state" is unexplained. |
| K826 | S70-R62, S70-C01, S70-F15, S70-F16 | ambiguity | S70 bounds values in [0, 1] while outcomes are {−1, 0, 1}, and the alternating-player backup sign is unstated. |
| K827 | S70-R20, S70-F18, S70-C26 | ambiguity | S70 says π is proportional to visits and also uses temperature T < 1. |
| K828 | S70-R43, S70-C17, S70-F19, S70-R49 | ambiguity | S70 uses 6 simulations, fewer than the 8/18 actions, and "Train 5 sims". |
| K829 | S70-R35, S70-C104 | ambiguity | S70 says 42 of 57 while Table S1 # best is 37. |
| K830 | S72-D14, S72-F02, S72-I05 | contradiction | S72 says market orders fill at minimum_tick_size from mid, while the code uses mid ∓ half_spread. |
| K831 | S72-D15, S72-F04 | contradiction | S72 says the touch uses minimum_tick_size, while the code uses half_spread. |
| K832 | S72-X03, S72-F06, S72-F11 | ambiguity | S72 requires κ^α large enough for Hawkes stationarity, while κ is also the Hawkes parameter. |
| K833 | S72-C02 | ambiguity | S72 says max_depth gives a 1% non-fill probability without the derivation. |
| K834 | S72-R32, S72-R33 | contradiction | S72 says _update_state is problem-specific in one place and a single function across models in another. |
| K835 | S72-F12 | ambiguity | S72 eq.7 writes M_t where dM_t is meant. |
| K836 | S72-F06, S72-F13, S72-F15, S72-F19, S72-F10, S72-F11, S72-F20 | ambiguity | S72 reuses κ, γ and α for different quantities. |
| K837 | S72-F19 | ambiguity | S72 writes ExponentialUtility as exp(−γ(Y_T − Y_0)) without the leading minus, so the sign of the reward to maximise is unclear. |
| K838 | S72-C14 | ambiguity | S72 Table 2's CJR-14 pure-jump row is unclear. |
| K839 | S69-F24, S69-F10, S69-F47 | ambiguity | S69 writes φ^hold(w) in eq.12 and φ^hold(w, c) in eqs.5 and 19. |
| K840 | S69-F49, S69-F47 | contradiction | S69 names a "worst-case risk limit" but prints σ ≤ σ^tar while eq.19 uses σ^wc. |
| K841 | S69-F37 | contradiction | S69 calls s^f = diag(Σ^f)^{−1/2} volatilities (they are inverse volatilities), and the β exponents are inconsistent. |
| K842 | S69-F45, S69-F44, S69-I12 | ambiguity | S69 eq.18 puts an indexed /w_i/ inside the inner product, while eq.17 and the code use /w/. |
| K843 | S69-C20, S69-C31, S69-C33, S69-C35, S69-C38, S69-C40, S69-F13, S69-F31 | undefined | S69 gives σ^tar = 0.10 annualised, T^tar = 25 unqualified, per-period T in a daily back-test, and z bounds without a period. |
| K844 | S69-D39, S69-C21, S69-C22, S69-C23, S69-C24, S69-C25, S69-C26, S69-C27, S69-C28 | undefined | S69 does not define Table 1 columns (annualisation, leverage max or average, excess or raw Sharpe, drawdown). |
| K845 | S69-C20, S69-F01, S69-C29 | ambiguity | S69's basic Markowitz uses 1ᵀw = 1 without cash, while cash weight limits apply elsewhere. |
| K846 | S69-F51 | ambiguity | Look-ahead: S69's synthetic forecast uses the forward week's mean return by design and is not usable as a live forecast. |
| K847 | S69-R67, S69-R97, S69-R82, S69-R100, S69-R08, S69-F30, S69-C17 | ambiguity | S69 states the 80th and 70th percentile, ±20% and +25/−20%, and shorting cost 5% and 7.5%. |
| K848 | S73-I05, S73-D14, S73-R38, S73-I07 | contradiction | S73 defines the state as ob_{t−T:t}, while Figure 2 uses s_{t−T:t−1}. |
| K849 | S73-D15, S73-F12 | ambiguity | S73 defines an open interval (−po_max, po_max) while eq.10 clips to ±po_max, and po_max has no value. |
| K850 | S73-F12, S73-C21, S73-I06 | undefined | S73 eq.10 has no case for a_t = 0 and does not state the buy/sell sign. |
| K851 | S73-F09, S73-F11 | ambiguity | S73 does not fix the Δmid subtraction order or the averaging window, and eq.9 uses the prediction. |
| K852 | S73-F08, S73-R39, S73-C22, S73-F13, S73-I09, S73-C03 | undefined | S73 leaves γ, H, the reward sigmoid parameters, T (not set to 40, reused for the AE time dimension) and the validation selection method undefined. |
| K853 | S73-C24, S73-X01 | ambiguity | S73 charges a fee of "2% of PnL per quantity unit" while executing at mid-price. |
| K854 | S73-D24, S73-D25, S73-D27, S73-R54, S73-R56 | ambiguity | S73 mixes "aggressive" and "progressive" and does not give the momentum rule or classifier threshold. |
| K855 | S73-R18, S73-C25, S73-R56, S73-R57, S73-R65 | contradiction | S73 says the method "consistently outperforms", while momentum beats RL in some segments, DQN is poor, and results are weak in oscillating markets. |
| K856 | S76-C28, S76-F05 | undefined | S76 sets an annualised 12% target while σ̂² is on a monthly scale (21 × daily), with no conversion printed. |
| K857 | S76-F06, S76-F05 | undefined | S76 never defines σ̂_t as the square root of σ̂_t². |
| K858 | S76-C29 | undefined | S76 puts no cap on the scaling weight; reported weights range from 0.13 to 2.00. |
| K859 | S76-F10, S76-F06 | ambiguity | S76 eq.10 turnover divides by L_t, while eq.6 multiplies. |
| K860 | S76-C51, S76-C86 | contradiction | S76 reports a post-war Sharpe increase of 0.29, while Table 6 gives 0.86 → 1.16 (0.30). |
| K861 | S76-C12, S76-D48, S76-D50, S76-I04, S76-C20 | ambiguity | S76 gives the sample start as 1926-07, 1927-03 and daily 1926-08. |
| K862 | S76-C05, S76-C25, S76-C43, S76-C67 | ambiguity | S76 gives out-of-sample R² of 57.82% for one month and 43.82% for six months without reconciling them. |
| K863 | S76-R29, S76-D51 | ambiguity | S76 says "all its risk is systematic" while the market is the systematic component. |
| K864 | S76-D49, S76-R46, S76-F02 | ambiguity | S76 defines RV as the sum of squared daily returns "in each month" in one place and over the previous 21 sessions in another. |
| K865 | S76-C09, S76-C26, S76-R59 | undefined | S76 reports max drawdowns −96.69%/−45.20% with no method, and "calm"/"turbulent" and the EWMA are undefined. |
| K866 | S74-R48, S74-F03 | contradiction | S74 says the estimator "converges almost surely" by Proposition 2, while Proposition 2 states uniform convergence in probability. |
| K867 | S74-F25, S74-D16 | ambiguity | S74 fn19 calls σ a variance but uses σ², leaves y undefined, and log-volatility is ½ log v in one place and log v in another. |
| K868 | S74-C16, S74-C06 | contradiction | S74 gives the GARCH sample as "Dec 1 1996 through Dec 1 1996", while the in-sample period is Dec 1 1986 to Dec 1 1996. |
| K869 | S74-C28, S74-C31, S74-C91 | undefined | S74 Table 2 has merged cells ("10074.2-", "12983.20.430"), and a Table 3C row is misaligned. |
| K870 | S74-D96, S74-C17, S74-C06 | contradiction | Look-ahead: S74 Figure 6 calls three episodes "out-of-sample" while their start dates lie inside the in-sample period. |
| K871 | S74-R79, S74-C109, S74-C110, S74-C111 | contradiction | S74 says VAR-RV is "systematically favored" at 10 days, but Table 3D yen/DM R² 0.293 is below 0.299 and 0.328. |
| K872 | S74-R77, S74-C46 | ambiguity | Reader arithmetic: S74's b1 = 1.079 (0.025) is about 3.2 SE from 1, while the text says none can be rejected. |
| K873 | S74-R89 | ambiguity | S74 calls Table 4 values percentages while they are fractions. |
| K874 | S74-D97 | contradiction | S74 says Figure 7 has three subplots, while it has six panels. |
| K875 | S74-F27, S74-F13, S74-F24, S74-F33 | undefined | S74 eq.15 leaves μ, A(L) and L undefined, reuses Ω, and does not define T or [·] in m = [T^{4/5}]. |
| K876 | S74-I07, S74-I09, S74-I11 | undefined | S74 starts evaluation on Dec 1 1987 (2,223 observations) while estimation starts Dec 1 1986, with no explanation for the gap. |
| K877 | S74-R76 | undefined | S74 forecasts v_t from a VAR on y_t without giving the log-to-level conversion. |
| K878 | S74-X07, S74-D16, S74-C02 | undefined | S74 does not give the holiday list, the log base or the annualisation factor behind 15.8%. |
| K879 | S75-C04, S75-C52 | contradiction | S75 gives the bear-market up-beta as −1.51 on p.3 and −1.796 on p.16. |
| K880 | S75-C18, S75-C10, S75-C11, S75-C12, S75-C13, S75-C14, S75-C15, S75-C16, S75-C17, S75-C79 | contradiction | S75 §2.2 text gives 7.6/0.71/0.40/22.3/8.5, while Table 1 gives 7.7/0.60/0.41/22.2/7.3. |
| K881 | S75-C05, S75-C137 | contradiction | S75 gives the all-markets dynamic Sharpe as 1.18, while Table 10 gives 1.139/1.223. |
| K882 | S75-F08, S75-D22 | contradiction | S75 normalises I_Bσ² so that its sum is 1 in one place and its mean in another. |
| K883 | S75-F09, S75-F18 | contradiction | S75 writes σ² with R² in one place and (r − μ)² in another. |
| K884 | S75-R114, S75-C161, S75-C162 | contradiction | S75 says one quantity is "always smaller", but FI shows 0.475 vs 0.220. |
| K885 | S75-D25, S75-C11 | contradiction | S75 says WML is scaled to 23% volatility, while Table 1 gives WML σ = 30.0. |
| K886 | S75-D15, S75-D11, S75-D16 | ambiguity | S75 defines an up-market as excess return above r_f in one place and R^e > 0 in another. |
| K887 | S75-D19, S75-D22, S75-F12 | ambiguity | S75 does not say whether σ̂²_m uses returns or excess returns, where the window ends, or the annualisation. |
| K888 | S75-R60 | ambiguity | S75's mean forecast "interaction" does not match Table 5 column 5. |
| K889 | S75-R05, S75-R61, S75-C78, S75-F09, S75-X05 | contradiction | Look-ahead: S75 calls its dynamic strategy "implementable", yet uses full-series GARCH, an in-sample λ, an in-sample Sharpe objective and known μ/σ. |
| K890 | S75-D26, S75-D27, S75-D30, S75-D32, S75-D34 | ambiguity | S75 global combination weights are ex post in one place and equal-volatility in another. |
| K891 | S75-C90, S75-C134, S75-C154 | ambiguity | S75 gives inconsistent start dates for EU, JP and UK. |
| K892 | S75-F13 | ambiguity | S75 eq.9 has no β_0. |
| K893 | S75-F17 | ambiguity | S75 writes D_t = (1 + r)^{20/252} with a positive exponent for a discount factor. |
| K894 | S75-C77, S75-C150 | ambiguity | S75 gives −0.50 for WML-HML in one place and for HML-d-UMD in another. |
| K895 | S75-R91, S75-D31 | undefined | S75 promises per-asset mean-forecast specifications that are not printed and gives no cvol weight formula. |
| K896 | S78-F17, S78-F20, S78-F15, S78-F19 | contradiction | S78 (2.7)/(2.9) swap the cost arguments relative to (2.6)/(2.8). |
| K897 | S78-C43, S78-C64 | contradiction | S78's SPO grid is 17 × 6 × 5 = 510 while the text says "410". |
| K898 | S78-D068, S78-F52 | contradiction | S78's worst-case δ signs conflict with R̂^wc. |
| K899 | S78-F10, S78-F82 | ambiguity | S78 gives σ in dollars in the cost term (2.2), while the estimate is unitless log volatility with b = 1; the units of σ in the impact term are unclear. |
| K900 | S78-I05 | ambiguity | S78 sets u_t ∈ ℝ^n but uses (u_t)_{n+1}. |
| K901 | S78-F59 | ambiguity | S78's long-only next value mixes dollars and weights. |
| K902 | S78-R54, S78-F77 | ambiguity | S78 starts the 1ᵀz_τ = 0 range at t+1 in one place and t in another. |
| K903 | S78-F87 | ambiguity | S78 calls σ_r a "variance" where σ_r² is meant. |
| K904 | S78-F13, S78-R53 | ambiguity | S78 writes φ^hold without t and ψ_t vs ψ_τ. |
| K905 | S79-F02, S79-F13, S79-F31, S79-F14 | contradiction | S79 writes Ẋ = −v in one place, v = Ẋ in another and v* = −Ẋ* in a third, so the trading-rate sign is undefined. |
| K906 | S79-D02, S79-C07, S79-C23, S79-F14, S79-R39, S79-F15, S79-C29 | contradiction | S79 uses κ for permanent impact in one place and for the inventory-holding weight/risk penalty in another. |
| K907 | S79-R46, S79-C30 | contradiction | S79 says Adam in one place and AdamW 5e-4 in another. |
| K908 | S79-C24, S79-F40, S79-R49 | contradiction | S79 gives memory as O(N_dt × P) in one place and O(N_dt × B × A) = O(J N_dt P) in another. |
| K909 | S79-F39, S79-F38 | ambiguity | S79's terminal-only BPTT keeps dl_k but drops dl_N. |
| K910 | S79-C11, S79-I01, S79-C36 | ambiguity | S79 writes initial states as X_0^(0) and X_0^(p), with n_X = 41, n_S = 20. |
| K911 | S79-I01, S79-F06, S79-F36, S79-R52, S79-R55, S79-F51, S79-F43, S79-D18 | undefined | S79 leaves the X_0 and S_0 sets, t_k, the S_k rollout, U, L_T, the DWA update, c, η, γ and the H forms undefined. |
| K912 | S79-F43, S79-F45, S79-F46 | ambiguity | S79's residual sign convention is inconsistent. |
| K913 | S79-R61, S79-F53 | ambiguity | S79 calls exposure the "average inventory" while the formula is a mean square. |
| K914 | S79-F54, S79-C16, S79-C17, S79-C18, S79-C19, S79-R32, S79-R83 | ambiguity | S79 reports shortfall in negative bps that "rises" with λ. |
| K915 | S79-F57, S79-F59, S79-C42 | undefined | S79's r_i needs S_{t_0}, and the units of ΔT_W and the annualisation of 6% are not given. |
| K916 | S79-C20, S79-C37 | ambiguity | Reader arithmetic: S79 calls Feb 10-19 2025 "seven days" while it spans 8 weekdays. |
| K917 | S79-D10, S79-F56, S79-X10 | ambiguity | S79 allows inventory in [−1, 1] (over-liquidation) while assuming no shorting. |
| K918 | S79-R78, S79-C54, S79-C57, S79-C60 | contradiction | S79 says it has "consistently best RMSE", while bold marks Vanilla rows. |
| K919 | S79-C02, S79-C67 | ambiguity | S79 uses ε = 0.05 for synthetic data and 0.025 for SPY. |
| K920 | S77-C010, S77-C004, S77-C009 | contradiction | S77 text gives Bear 16.8% and Correction + Rebound 34.8%, while the figures give 16.7/24.5/10.5. |
| K921 | S77-C084, S77-C034 | contradiction | S77 Table 7A Avg//MaxDD/ is 0.15/0.16, against 0.14/0.17 in Table 2. |
| K922 | S77-C179, S77-C180, S77-C096, S77-C097 | contradiction | S77 Table H.1 AU/CA speeds differ from Table 9. |
| K923 | S77-C081, S77-C076 | contradiction | S77 Table 6 notes start 1981-07 while the row starts 1984-01. |
| K924 | S77-C144, S77-C154 | contradiction | S77 fn.21 describes negative betas in Panel B that are in Panel A. |
| K925 | S77-F01, S77-D008, S77-D016, S77-D041 | ambiguity | S77 defines r_{t−12,t} as an average in one place and a sum in another (sign-equivalent). |
| K926 | S77-D038, S77-D040, S77-D039 | ambiguity | Look-ahead: S77 says speeds are estimated on "data before window beginning 1926-07", while windows run 1926-07 to 1968-12/2003-12. |
| K927 | S77-C023, S77-C090 | ambiguity | S77 states the alpha-to-cost ratio in opposite directions and gives 3% vs 2%. |
| K928 | S77-F28, S77-D125, S77-D126, S77-C164 | ambiguity | S77 defines σ_t² as realised monthly variance in one place, the previous month in another, and 22-day variance in a third. |
| K929 | S77-I02, S77-D042, S77-D127 | ambiguity | S77's futures data end 2018-02 while evaluation runs to 2018-12. |
| K930 | S77-C179, S77-D127 | ambiguity | S77 Table H.1 header says "Sharpe Ratio" while the notes say avg//MaxDD/. |
| K931 | S77-C109, S77-C115 | ambiguity | S77 calls MOM6 "similar" while Sharpe is 0.30 vs 0.41. |
| K932 | S77-R146, S77-R147, S77-R149, S77-F16, S77-F35, S77-F47, S77-F29 | undefined | S77 Appendix J leaves X³ undefined. |
| K933 | S80-F14, S80-F11, S80-F12, S80-F29, S80-F33 | contradiction | S80 eq.10 has no minus sign, while eqs.8, 9, 28 and 32 use −tr. |
| K934 | S80-F49, S80-F43, S80-F47 | contradiction | S80 Algorithm 2 starts a_t at −∂L/∂t_1, while eq.48 defines a_t := ∂L/∂t. |
| K935 | S80-I06, S80-D18, S80-R92, S80-F52 | ambiguity | S80 encoder notation varies, and the encoder reads backwards while Figure 6 arrows go forward. |
| K936 | S80-F53, S80-D18, S80-R52, S80-C11 | ambiguity | S80's ELBO sums to M beyond t_N, has no expectation over q, and leaves the prior dimension unstated. |
| K937 | S80-R66, S80-R67, S80-R45, S80-D13 | undefined | S80 leaves K undefined in minibatching and normalising-flow depth. |
| K938 | S80-C20, S80-C21, S80-C06, S80-R73, S80-I04, S80-I05 | undefined | S80 does not give the tolerance type and default or whether §4-5 use the §3 LSODE/VODE solver. |
| K939 | S80-R85, S80-F34 | ambiguity | S80 says "extra state of D" while the ODE has size D + 1. |
| K940 | S80-D11, S80-D84, S80-R82, S80-X01 | ambiguity | S80 assumes uniform Lipschitz continuity while the proof needs extra boundedness. |
| K941 | S80-F21, S80-F22 | ambiguity | S80 calls a rate a probability. |
| K942 | S80-F10, S80-F12, S80-F29, S80-F13, S80-F30, S80-F06, S80-F49 | undefined | S80 leaves the planar-flow u, w, b, h, J_n, d, g and /θ/ undefined. |
| K943 | S84-F75, S84-F105 | contradiction | S84 Proposition 4 f(t) differs from App. B f(t) in sign, arrangement and κρ vs κ. |
| K944 | S84-F54, S84-F73, S84-F45, S84-F81, S84-F100 | contradiction | S84 writes β_t D_t in one place and βXD in another. |
| K945 | S84-F45 | ambiguity | S84 Proposition 2 writes F_0 where F_t is meant. |
| K946 | S84-F76, S84-F112, S84-F88, S84-F90 | undefined | S84 uses a Latin k alongside κ without defining it. |
| K947 | S84-F26 | ambiguity | Reader reading: S84 eq.16 λΣX_n(X_{n+1} − X_n) sign. |
| K948 | S84-F64, S84-F65, S84-D22 | ambiguity | S84 writes J_0^CM − J_0 without tildes and a Δ subscript. |
| K949 | S84-D21, S84-C03, S84-C04 | undefined | S84 Table 2 has no unit, mixes x_N and x_T, uses ρ = 2.231, and leaves σ and s unvalued. |
| K950 | S84-D17 | ambiguity | S84 Definition 1 writes F_{t_k} in one place and F_{τ_k} in another. |
| K951 | S81-F44, S81-F54 | contradiction | S81 gives the convex conjugate of f(x) = x² as x², while the standard result is x²/4. |
| K952 | S81-F22, S81-F20 | ambiguity | S81's per-decision estimator has a double 1/n and mixes t and t′. |
| K953 | S81-F07, S81-F08, S81-F16, S81-F18 | undefined | S81 leaves N, α and C undefined. |
| K954 | S81-R089 | ambiguity | S81 defines OOD states with s ~ d^{π_β} in one place and d^π in another. |
| K955 | S81-F71 | ambiguity | S81's MoREL threshold is "below" while the error oracle is "above". |
| K956 | S81-C06, S81-C11 | contradiction | S81 says QT-Opt used "about" 500,000 grasps in one place and "over" 500,000 in another. |
| K957 | S81-R112, S81-D063 | ambiguity | S81 cites "(Figure 7)" for the Kumar et al. result, which does not match its own Figure 7. |
| K958 | S85-F18, S85-F19 | undefined | S85's LP auxiliary variables run k = 1..r but sum to q; r is undefined. |
| K959 | S85-D12, S85-R44 | ambiguity | S85 calls σ(x) a variance while σ² = xᵀVx. |
| K960 | S85-F24 | contradiction | S85 eq.19 puts the square outside the exponential; Table 4 values need exp((erfinv(2β − 1))²). |
| K961 | S85-C14, S85-C15, S85-C16, S85-C21 | ambiguity | S85 Table 5 Dif(%) signs are inconsistent and the Dif formula is not printed. |
| K962 | S85-D23 | undefined | S85 Figure 1 is blank in the PDF, and the one-instrument hedge bound (eq.20) and hedging units and scales are undefined. |
| K963 | S82-X09, S82-C60, S82-C82, S82-D20, S82-C01, S82-C105 | contradiction | S82 states the leverage constraint as /y_t/ ≤ 5, as the sum of absolute weights on risky factors, on risky assets, on portfolio positions, and as L ≤ 5 with L undefined. |
| K964 | S82-D02, S82-D03, S82-D09 | contradiction | S82 dates the Fama-French five-factor model 1993 in one place and 2015 in another. |
| K965 | S82-C161 | ambiguity | S82 says industry predictors are excluded while I-ADJ is included. |
| K966 | S82-C109, S82-C114 | ambiguity | S82 Table 7 rows γ = 10 and L ≤ ∞ equal the base case. |
| K967 | S82-F02, S82-F05, S82-C36 | undefined | S82 leaves α, β, ε, f̄, the 22 and the units of c* undefined. |
| K968 | S82-C145, S82-C146 | undefined | S82 cites Belo 2014a/b without defining them. |
| K969 | S83-C27, S83-C25 | contradiction | S83 text gives x̄ as "1, 100 shares, 0.11%", while Table 1 gives 11,000 shares (reader arithmetic about 11,080). |
| K970 | S83-C29, S83-C32, S83-C33, S83-C34, S83-R172 | contradiction | S83 text gives ρ = 0.5, 0.2, 0.1, while Table 2 gives −0.1, −0.2, −0.5. |
| K971 | S83-D36, S83-R112, S83-R113 | contradiction | S83 defines VaR as a percentile in one place and as the level exceeded "more than a fraction p" of the time in another. |
| K972 | S83-F36 | ambiguity | S83 writes the last factor of n_j^(k) as X where x_k is meant. |
| K973 | S83-F31, S83-D31 | ambiguity | S83 calls θ a "half-life" but defines it as the time to deplete by a factor of e. |
| K974 | S83-R128, S83-X09 | ambiguity | S83's "small variance increase, much larger cost reduction" conflicts with its first-order/second-order statement. |
| K975 | S83-R78, S83-D30, S83-C07, S83-D62 | ambiguity | S83 requires λ > 0 for strict convexity in one place, λ ≥ 0 in another, and uses negative λ. |
| K976 | S83-C38, S83-D62, S83-C09, S83-C17 | ambiguity | S83 trades 10 million shares in the two-security example while Figure 6 axes are ×10^5. |
| K977 | S83-C37 | ambiguity | S83 Table 3 "Annual variance" holds percentages, and security 2 impact parameters are missing. |
| K978 | S83-D01, S83-D40, S83-D53 | ambiguity | S83 gives three definitions of L-VaR. |
| K979 | S83-F62, S83-X08, S83-D42, S83-D51 | undefined | S83 leaves v_k and κ_j undefined and reuses α, (E_0, V_0) and κ_j. |
| K980 | S83-R48 | ambiguity | S83 writes the rebalancing boundary as x_1 = Y in one place and x_N = 0 in another. |
| K981 | S86-R122, S86-C26 | contradiction | S86 text says 5.98% → 3.99% per month, while Table I 6-month values are 0.0368/0.0396. |
| K982 | S86-R128, S86-C26 | contradiction | S86 says "368 to 288 bp" but 0.0288 is the "All" column. |
| K983 | S86-R74, S86-C24, S86-C14 | contradiction | S86 counts 6 and 11 negative periods, against 9% and 16% of 408. |
| K984 | S86-R01, S86-I01, S86-R74, S86-R102, S86-R103, S86-R104, S86-C14, S86-D40, S86-D41 | ambiguity | S86 describes the sample as 1962-1997 and 1962-1996, 34 and 35 years, and 2/1963 and 8/1963. |
| K985 | S86-R101, S86-R102, S86-R103, S86-D41, S86-C81, S86-C82, S86-C83, S86-C84, S86-C85, S86-C86, S86-C87 | contradiction | S86 reports weekly VaR and worst-month numbers that are in no table; Table IV is monthly only. |
| K986 | S86-R106, S86-D46 | contradiction | S86 Figure 2 says "same-day" while the legend says "top20wait". |
| K987 | S86-R92, S86-C56 | contradiction | S86 says annualised SD is 4%-6%, against 0.0359-0.0497. |
| K988 | S86-R115, S86-C89, S86-C120 | contradiction | S86 attributes skew and kurtosis to Table VI, and the signs disagree with Table V. |
| K989 | S86-R116 | undefined | S86 gives round-trip counts by sector that are in no table. |
| K990 | S86-R118, S86-C42 | contradiction | S86 says pairs are open 1.5 months, while Table II gives 3.8-4.0. |
| K991 | S86-R91, S86-D40 | contradiction | S86 reports the S&P 500 as a total return in one place and excess return in another. |
| K992 | S86-C62, S86-C64, S86-C65, S86-C76, S86-C78, S86-D16 | ambiguity | S86 Table III has missing decimals, a t-statistic sign error, a duplicated 2.6748 and an SMB definition slip. |
| K993 | S86-R50, S86-D38, S86-D39, S86-D42, S86-D43, S86-R133 | ambiguity | S86 opens when prices diverge "by more than two" SD in one place and "by two" in another; strictness of the trigger is unstated. |
| K994 | S86-D39 | ambiguity | S86 does not say whether Table II uses the wait rule. |
| K995 | S86-R39, S86-R50, S86-R51, S86-F01 | undefined | S86 does not define which SD is used and how it is estimated, the index base, "crossing", delisting or missing prices, stocks in several pairs, SIC mapping, overlap aggregation, the risk-free series, or commissions, short costs and margin. |
| K996 | S87-R07, S87-F04, S87-R09, S87-R08, S87-R19, S87-R20, S87-R30 | contradiction | S87 calls the HJB "linear" in one place and "nonlinear" in another, and per-iteration problems linear and nonlinear. |
| K997 | S87-X04, S87-F23, S87-X01 | contradiction | S87 sets σ = 0 for /x/ ≥ R while assuming uniform ellipticity. |
| K998 | S87-R38, S87-R39 | contradiction | S87 swaps the names of r_n and q_n. |
| K999 | S87-D11, S87-R33, S87-R34, S87-F18 | contradiction | S87 calls exact policy iteration "Algorithm 2" where it is Algorithm 1, mismatches step numbers, and calls the KL loss a residual. |
| K1000 | S87-F17 | ambiguity | S87 Theorem 1 uses C in one place and C_X in another. |
| K1001 | S87-F28 | ambiguity | S87 Lemma 3 mixes b^π and b^{π̃} and gives no boundary condition. |
| K1002 | S87-F30, S87-F38, S87-F50, S87-F53, S87-F55 | undefined | S87 leaves C_ρ, T[·] and C_2 undefined and reuses C_1. |
| K1003 | S87-F52, S87-F55 | contradiction | S87 uses 1/(2C_0) in one place and 1/C_0 in another. |
| K1004 | S87-F16, S87-F49, S87-F47 | ambiguity | S87's L_Φ omits a ‖b‖ factor. |
| K1005 | S87-F25 | ambiguity | S87's q_n mixes exact and PINN iterates, and the π̂ index is inconsistent. |
| K1006 | S87-I02, S87-I03, S87-F18, S87-F19, S87-F20 | undefined | S87 does not give the L_policy signature, u_j, or how the integral is evaluated and normalised. |
| K1007 | S87-D16, S87-D17, S87-D18, S87-D19 | ambiguity | S87's metric is "discounted reward per iteration" while plots show "Average Total Reward" against time. |
| K1008 | S87-R49, S87-C04 | undefined | S87 claims "high noise" while only σ = 0.1 is stated. |
| K1009 | S88-C03, S88-C04, S88-R29, S88-D11, S88-D12, S88-C19, S88-C05 | ambiguity | S88 does not define layer counting; 3021 parameters fit only 8 hidden layers × 20 (reader arithmetic), and the same setup gives 6.7e-4 in one place and 9.6e-4 in Table 2. |
| K1010 | S88-C30, S88-R47, S88-D20, S88-C43, S88-D18, S88-C24 | ambiguity | S88 says "4 layers" in one place and "4 hidden layers" in another, and "5-layer" is undefined. |
| K1011 | S88-C02, S88-C03, S88-C10, S88-C11, S88-C12, S88-C13, S88-C14, S88-C15, S88-C21, S88-C22, S88-C28, S88-C45 | contradiction | S88 says N_u is a few hundred to thousands "in all benchmarks", while 50-250 are used. |
| K1012 | S88-R48, S88-R49, S88-C35, S88-C43 | ambiguity | S88's time-step claims conflict with the non-monotone Table 4. |
| K1013 | S88-D19, S88-R48 | ambiguity | S88 calls q = 1 the "trapezoidal rule", while a 1-stage Gauss rule is the midpoint rule (general knowledge, not in rows). |
| K1014 | S88-F38, S88-F30 | ambiguity | S88's Allen-Cahn SSE_b sum scope differs between equations. |
| K1015 | S88-F18, S88-F12 | undefined | S88 leaves the superscript i on h^i undefined and does not give the relative L2 formula, RK coefficients, L-BFGS settings or activation. |
| K1016 | S91-F12, S91-C37, S91-F16 | ambiguity | S91 uses λ for the λ-return parameter and the Lyapunov exponent. |
| K1017 | S91-F13 | ambiguity | S91 does not say whether the critic target uses V(w) or V′(w′). |
| K1018 | S91-F10, S91-F11 | undefined | S91 leaves Δt undefined and gives no physical parameters. |
| K1019 | S91-R67, S91-D33 | ambiguity | S91's underactuated list conflicts with Cartpole's "unactuated pole". |
| K1020 | S91-C04, S91-C24, S91-R63, S91-R62 | undefined | S91 does not define "Steps", the aggregation, the solved criterion, bold, error units, reward functions, goal states, or the MLE log base, norm and convergence rule; bold marks the larger Reacher error. |
| K1021 | S91-R74, S91-R81, S91-D22 | undefined | S91 gives the SAC update count only by reference and reports energy error "(mJ)" without units or masses. |
| K1022 | S91-F14, S91-F15 | ambiguity | S91 does not state the tanh-squash correction in log π. |
| K1023 | S89-F13 | ambiguity | S89 eq.2.11 superscript n_b is unexplained, and F vs script F differ. |
| K1024 | S89-F09, S89-F27, S89-F31, S89-R18, S89-R42 | contradiction | S89 uses the stochastic policy gradient (eq.2.7) while TD3 uses a deterministic gradient, and says "descent" where ascent is meant. |
| K1025 | S89-F04, S89-F05, S89-F06, S89-F07 | ambiguity | S89 sums the value from k = 1 with r(u) while the Bellman equation uses r(u_t, a_t). |
| K1026 | S89-D36, S89-R35, S89-D32 | ambiguity | S89 Table 2 names the threshold L_D while the text uses λ. |
| K1027 | S89-C14, S89-D35 | undefined | S89 does not define P_D, ρ, update_every, J, n_b, M, N, the batch mix or the PDE model sizes. |
| K1028 | S89-R86, S89-R37 | ambiguity | S89's model-free Algorithm 2 tests {D^r, D^f}, and Algorithm 1 lines 21-22 swap buffers with j+2 indices. |
| K1029 | S89-R33, S89-R85, S89-I02 | ambiguity | S89 gives no TD3 exploration or smoothing and uses discrete Cart-Pole actions. |
| K1030 | S89-F17, S89-F19, S89-C07, S89-C08 | contradiction | S89 sets Burgers t ∈ [0, 2π], while 60 × 500 × 0.01 gives a different span. |
| K1031 | S89-R62, S89-D26 | ambiguity | S89's "total return 0.1" conflicts with the Figure 8 axis, and the 65%/46.7% ratios are unexplained. |
| K1032 | S89-F18, S89-F20 | ambiguity | S89 eqs.3.5 and 3.7 have positive exponents. |
| K1033 | S89-R77, S89-R76, S89-C18 | ambiguity | S89 writes "l_M ≤ 8 or l_M ≥ 8", calls l_M = 8 best while Table 2 KS uses l_M = 3. |
| K1034 | S89-R66, S89-R65 | ambiguity | S89 says results "stabilized after 200" of 400 steps. |
| K1035 | S89-F14 | ambiguity | S89 Cart-Pole eq.3.1 is missing l and cos θ, and parameters are unvalued. |
| K1036 | S90-R27, S90-D10 | contradiction | S90 writes "uniform distribution X ~ N(μ, σ²)". |
| K1037 | S90-F10, S90-D75, S90-D73 | contradiction | S90 says Acrobot's unactuated joint is a1 = 0, while Figure 9 shows a2 = 0. |
| K1038 | S90-C43, S90-C49 | contradiction | S90 sets horizon H = 4 in Table 4 but per-task 5, 5, 4, 6, 4, 3 elsewhere. |
| K1039 | S90-R49, S90-F22 | contradiction | S90 calls the Cartpole reward "negative distance", while it is exp(‖s − s_goal‖²). |
| K1040 | S90-D27, S90-C02, S90-C03, S90-C04, S90-C05, S90-C06, S90-C07 | contradiction | S90 Figure 5's ms axis runs 0-0.6 while Table 1 gives 6.32-11.14 ms. |
| K1041 | S90-D69, S90-D74, S90-C14 | contradiction | S90 uses raw angles in one place and cos/sin observations in another. |
| K1042 | S90-R34, S90-C05, S90-C57, S90-R58 | contradiction | S90 says it is "without being worse on the others", while TD-MPC is better on Cartpole and TD3 is faster. |
| K1043 | S90-D07, S90-F08, S90-R25 | ambiguity | S90 writes p(s_0) vs ρ_0 and Q(s_H) vs Q(s, a). |
| K1044 | S90-F10, S90-F15, S90-F17, S90-F18 | ambiguity | S90 Acrobot eq.6 has Σ1 and m2 slips, m_tot vs m_total, and unbalanced parentheses. |
| K1045 | S90-C34, S90-C48 | ambiguity | S90 conflates exploratory steps, samples needed and sample efficiency. |
| K1046 | S90-R27, S90-C38, S90-C39 | ambiguity | S90's N_π and N_rand do not match Table 4 population names. |
| K1047 | S90-C19 | ambiguity | S90's s_goal uses y, which is outside the state. |
| K1048 | S90-D15 | undefined | S90 leaves T, T′, epochs, rollout length, ODE solver, friction, masses, g, dt unit, normalisation and bootstrap count unvalued, and applies a 90%-of-max metric to negative returns. |
| K1049 | S92-F08, S92-F10 | contradiction | S92 writes the call boundary S_max − K e^{−rt}, while eq.5 uses e^{−r(T−t)}. |
| K1050 | S92-F10, S92-F11 | undefined | S92 leaves X and N(·) undefined while the strike is K elsewhere. |
| K1051 | S92-F05 | ambiguity | S92 MSE_ivp is missing a parenthesis. |
| K1052 | S92-D09, S92-F02 | contradiction | S92 calls the Black-Scholes PDE "nonlinear", though it is linear in V. |
| K1053 | S92-R18, S92-R57 | contradiction | S92 announces American and European puts, while it analyses a European call and an American put. |
| K1054 | S92-R53, S92-I08 | contradiction | S92 swaps the data sources between the Figure 1 caption and the text/Table 1. |
| K1055 | S92-R45, S92-R67, S92-R78, S92-D31 | ambiguity | S92's American benchmark is FD plus binomial in one place and binomial in another. |
| K1056 | S92-F21, S92-D30, S92-R43 | ambiguity | S92 defines S_f as a max over t and says "spot price is K − S". |
| K1057 | S92-D29 | ambiguity | S92 Figure 9 caption says American put while the panel shows a European call. |
| K1058 | S92-C05 | ambiguity | S92 writes the time domain as [0, 1], (0, 1) and [[0, 1]]. |
| K1059 | S92-R79 | ambiguity | S92 claims "real-time" use while using historical data from Jan 2021 to Jul 2022. |
| K1060 | S92-R03, S92-C11, S92-C12, S92-C13 | undefined | S92 claims a "30%" improvement with y_bench undefined. |
| K1061 | S92-R58, S92-R25 | ambiguity | S92 says an American call is "never" exercised early, which holds only without dividends. |
| K1062 | S94-R43, S94-R103, S94-R105 | ambiguity | S94's sign restriction sets the coefficient to zero in one place and uses the historical mean in another. |
| K1063 | S94-R43, S94-R83 | ambiguity | Look-ahead: S94 takes the expected sign "estimated over the full sample" in one place and from theory in another. |
| K1064 | S94-F14, S94-D10, S94-F16 | contradiction | S94 writes the utility with (γ/2)Var in one place and γVar in another. |
| K1065 | S94-F15, S94-R87 | contradiction | S94 includes max(0, ·) in the data-generating process but not in eqs.10-11. |
| K1066 | S94-C01, S94-D57, S94-F10, S94-D61 | ambiguity | S94 targets total returns in one place and excess returns in another. |
| K1067 | S94-R22, S94-R44, S94-I08, S94-D59 | ambiguity | S94's floor is "positive" in one place and "non-negative" in another. |
| K1068 | S94-R34, S94-D07 | ambiguity | S94 says "three" variables but lists four; payout t = −0.65. |
| K1069 | S94-R72 | contradiction | S94 calls book-to-market "significant" with t = 1.39. |
| K1070 | S94-C03 | contradiction | S94 says data "continue to end of 2003" while series end 2003m1 and 2003m3. |
| K1071 | S94-R89 | ambiguity | S94 fn.5 normalises by σ in one place and multiplies by variances in another. |
| K1072 | S94-C93, S94-C97, S94-C101 | ambiguity | S94 starts smooth E/P in 1871q1 in one place and 1881 in another. |
| K1073 | S94-I03, S94-I06 | ambiguity | S94 does not fix the sign direction of ΔRMSE. |
| K1074 | S94-F01, S94-F03, S94-F12, S94-F13 | undefined | S94 leaves symbols in its R²_OS and forecast equations undefined. |
| K1075 | S96-R25, S96-I02 | contradiction | S96 says post-holding months 13 to 24 in one place and the time line shows 13 to 60. |
| K1076 | S96-R47, S96-D49, S96-C70, S96-C71, S96-C72, S96-C73, S96-C74, S96-C75, S96-D55, S96-R13 | contradiction | S96 splits subperiods as 1965-1980/1981-1997 in one place and 1965-1981/1982-1997 in another. |
| K1077 | S96-C01, S96-C71 | contradiction | S96 gives SMB as −.09 (−.37) in one place and −.10 (−.57) in another. |
| K1078 | S96-C76, S96-C81 | contradiction | S96 gives WRSS as .00379 in one place and 0.00380 in another. |
| K1079 | S96-I12, S96-F10, S96-X07 | ambiguity | S96 defines the post-holding window as j = t+13 in one place and "13 months after the holding period" in another. |
| K1080 | S96-I11, S96-R56, S96-C77 | ambiguity | S96 Table 6 variance excludes the 5% tails while the text says "all stocks". |
| K1081 | S96-D48, S96-I09, S96-R45 | ambiguity | S96 prints the second Table 5 panel as "Panel A" while the text calls it Panel B. |
| K1082 | S96-C72, S96-C74, S96-C75 | ambiguity | S96 Table 5A t-statistics lack minus signs. |
| K1083 | S96-I10 | ambiguity | S96 Table 5A says "one, two, three years" for five columns. |
| K1084 | S96-I13, S96-I08, S96-D56 | ambiguity | S96 table notes do not match printed columns, and Figure 3 axes are swapped (annual vs six-month means). |
| K1085 | S96-D45, S96-I11, S96-D08, S96-D09, S96-F13 | undefined | S96 does not define Percent Positive, the t-statistic type, the HAC estimator, size breakpoints, the FF data source or r̄. |
| K1086 | S95-R023, S95-X09, S95-C042, S95-C047 | contradiction | S95 says skill is "of order 1e-3" while values reach 0.2289. |
| K1087 | S95-C041, S95-C046, S95-C047, S95-C073, S95-C079, S95-C102 | contradiction | S95 Table 5 runner-ups do not match the appendix tables. |
| K1088 | S95-D43 | contradiction | S95 Table 9 says "ascending MAE" while it is out of order. |
| K1089 | S95-F67, S95-C095, S95-C096, S95-R110 | contradiction | S95's skill = 1 − MAE/MAE_RW is inconsistent with the MAE ordering. |
| K1090 | S95-R016, S95-C038, S95-C039, S95-R070, S95-R066, S95-R094 | contradiction | S95 calls KAN "consistently top tier" and "strong on GOOG", while Table 4 shows it no longer leads GOOG. |
| K1091 | S95-R100, S95-C032 | ambiguity | S95 claims "robust ability" while calling the results "exploratory evidence" with no multiple-testing correction. |
| K1092 | S95-R087, S95-D41 | ambiguity | S95 states a two-sided DM test but applies a one-sided one. |
| K1093 | S95-F68 | ambiguity | Look-ahead: S95's seasonal naive forecast y_{t+h−5} uses post-origin values for h > 5. |
| K1094 | S95-D37, S95-C021, S95-F65 | contradiction | S95 Figure 5 shows dates before the evaluation start, price-level ticks and absent models. |
| K1095 | S95-R076, S95-X22, S95-I12, S95-I13, S95-I14, S95-I15, S95-I16, S95-I17, S95-I18 | undefined | S95 lists TimeGPT and NBEATS without results, and AR(1) and EWMA are missing from Table 2. |
| K1096 | S95-R018, S95-R047, S95-F38 | ambiguity | S95 calls q = 0.5 "mean-like", while it is the median. |
| K1097 | S95-F16, S95-D08 | ambiguity | S95's directed-information reduction conflicts with the F_t definition. |
| K1098 | S93-F18, S93-F34, S93-F35 | contradiction | S93 writes the TD(λ) weight as λ^{s−t} in one place and λ^{t−s} in another, and λ is undefined. |
| K1099 | S93-F24, S93-F90, S93-F91 | ambiguity | S93 eq.13 has −dW while App. A has +dW. |
| K1100 | S93-F74, S93-F77, S93-R63 | ambiguity | S93's Lagrange update of w has no target z. |
| K1101 | S93-R59 | contradiction | S93 Algorithm 3 writes ζ = η(...), possibly a typo. |
| K1102 | S93-F66, S93-F71, S93-F72, S93-F75 | ambiguity | S93 writes p̂ with two arguments in one place and three in another. |
| K1103 | S93-R64, S93-R71, S93-D38, S93-D39, S93-D40 | ambiguity | S93 reports metrics on a "training set from same distribution" while calling them out-of-sample. |
| K1104 | S93-C08, S93-I07 | ambiguity | S93 uses 128 trajectories per iteration but one episode per j, and N for iterations and episodes. |
| K1105 | S93-F81, S93-F78 | ambiguity | S93 eq.30's diffusion term differs from eq.27. |
| K1106 | S93-F103, S93-F97, S93-F98 | ambiguity | S93 App. B2 has CD vs 2CD, a stray ^1 exponent and π vs π*. |
| K1107 | S97-R36, S97-F14, S97-F29, S97-D14 | ambiguity | S97 uses γ for utility risk aversion and for the discount factor e^{−r dt}. |
| K1108 | S97-R37, S97-F13, S97-R28, S97-R30 | contradiction | S97 eq.13 sums to T while the text says t = 0..N, and N is reused. |
| K1109 | S97-F13, S97-F15, S97-F28, S97-F29 | ambiguity | S97 discounts with e^{−rt} on integer steps in one place and γ = e^{−r dt} in another. |
| K1110 | S97-R57, S97-R58, S97-R59, S97-X04, S97-R72, S97-F40, S97-F47 | ambiguity | S97 does not say which λ limit gives the Black-Scholes delta. |
| K1111 | S97-F43, S97-F40, S97-F17 | ambiguity | S97 mixes S_t and X_t arguments, writes Q without a star, and C vs Ĉ. |
| K1112 | S97-R44, S97-R72 | ambiguity | S97 says convergence is "guaranteed" in one place and "at least finite-state" in another. |
| K1113 | S97-F03, S97-F55, S97-F26, S97-F62, S97-F56, S97-F67, S97-F76 | undefined | S97 leaves r, α^k, k, the X/A sets, U_W, A_t, m_j/p_j/b_j and K undefined. |
| K1114 | S99-F05 | ambiguity | S99 writes Pool_{T+1} = Pool_T ∪ {pool_{t+1}} with a lowercase t. |
| K1115 | S99-F03, S99-F06, S99-F09, S99-F07, S99-I07 | undefined | S99 leaves OldBasicData_T, a_new, i_t, Pool_query, Attr_query, time_start, time_end, the HTE σ and N in the .bin size undefined. |
| K1116 | S99-F08 | ambiguity | S99 calls (upper − close)/mean "Bollinger upper bounds". |
| K1117 | S99-C17, S99-C11 | ambiguity | S99 says "about 24%" while Table 1 gives 137.7/179.8. |
| K1118 | S99-R86, S99-C10, S99-C11, S99-D21, S99-C13 | ambiguity | S99 says the Combine step is included in Compute Expr., while Table 1 has a separate cell; "Filter data" vs "Filter by Pool(s)". |
| K1119 | S99-I09 | undefined | S99 does not say what the sp500.txt date columns mean. |
| K1120 | S99-X03, S99-X04 | ambiguity | Look-ahead: S99's point-in-time handling covers only daily pool membership; costs, slippage and limits are not modelled. |
| K1121 | S98-D31, S98-F91 | contradiction | S98 Figure 2 caption writes N(ψ1 x + ψ2, e^{ψ3}), while §7.2 uses γe^{ψ3}. |
| K1122 | S98-I04, S98-I06 | contradiction | S98 says online and offline are "Algorithms 2 and 3 respectively", while the listing titles are reversed. |
| K1123 | S98-F57, S98-F47 | ambiguity | S98 Algorithm 1's ψ update has different arguments and no discount relative to F47. |
| K1124 | S98-F88, S98-F83, S98-C02 | ambiguity | S98 Algorithm 5's w update has no target z. |
| K1125 | S98-C04, S98-R71 | ambiguity | S98 uses batch size 32 while drawing one trajectory per episode. |
| K1126 | S98-C38, S98-D27 | contradiction | S98 Table 2 bolds SR 0.201 over 0.202. |
| K1127 | S98-D33 | contradiction | S98 Figure 4 caption says "average reward" while the panels show ψ. |
| K1128 | S98-F13 | ambiguity | S98 eq.12 βJ*(t, x; π) has a policy argument. |
| K1129 | S98-R95, S98-R105 | contradiction | S98's original B_δ uses "> δ" while the erratum uses "< δ"; the erratum version supersedes the original. |
| K1130 | S98-X21, S98-R103, S98-R107, S98-F118, S98-F129 | contradiction | S98's erratum supersedes original Theorems 6, 7, 9 and 12 and the §2.2 continuum-sampling construction; the algorithms are unaffected. |
| K1131 | S98-F111, S98-F109, S98-F129 | ambiguity | S98 App. B4 derivative vector conflicts with the Q form (reader's reading), and the erratum Theorem 12(iii) superscript and grid clause and X̃ vs X are unclear. |
| K1132 | S98-C92, S98-I08, S98-D25 | undefined | S98 leaves the ergodic LQ α_θ, α_V, l(t) for t < 1, test functions, β, r, the Sharpe formula and the NA criterion undefined; r is reused for reward. |
| K1133 | S100-R037, S100-C077 | contradiction | S100 describes a "daily long-short" strategy while backtests are top-50 long only. |
| K1134 | S100-C077, S100-R083 | contradiction | S100 says the strategy "sells all holdings" while highly ranked stocks are "retained". |
| K1135 | S100-C077, S100-C078 | contradiction | S100 trades at the open of t+1 in one place and at the closing price in another. |
| K1136 | S100-C081, S100-C078 | contradiction | S100 gives the CSI 300 cost as 0.5% in one place and 0.05% buy / 0.15% sell in another. |
| K1137 | S100-F09, S100-I11, S100-F16, S100-F17 | ambiguity | S100 writes the reward as r = wᵀx_t while Algorithm 2 uses θᵀx_t; w, τ and σ are unused or undefined. |
| K1138 | S100-R129 | undefined | S100 gives no bound on consecutive bandit exploration. |
| K1139 | S100-F10, S100-C076 | ambiguity | S100's state includes IR and SR, stated to be identical, and Rank(IC) is undefined. |
| K1140 | S100-F49, S100-D121, S100-F07, S100-F08 | ambiguity | S100 defines IC on rankings (Rank IC) and does not state the dedup correlation type or use an absolute value. |
| K1141 | S100-F54, S100-F55 | ambiguity | S100's MDD formula is non-negative while tables show negative values. |
| K1142 | S100-F28, S100-F26, S100-F24, S100-D098 | ambiguity | S100 eq.10 trains on raw y in one place and normalised ỹ in another. |
| K1143 | S100-R075, S100-C003 | ambiguity | S100 calls its evaluation "walk-forward" while using a single fixed split. |
| K1144 | S100-R047, S100-I08 | contradiction | S100 reports "8 of 36 trials" with 35 loop indices. |
| K1145 | S100-R088, S100-C125, S100-C126 | contradiction | S100 says the bandit "consistently outperforms in IC", while Table 9 gives 0.0523 > 0.0497 for another scheduler. |
| K1146 | S100-R096, S100-C140, S100-C141, S100-C142, S100-C143 | contradiction | S100 says the evolving scheduler wins "across all top-k", against Table 11 cells. |
| K1147 | S100-D011, S100-D111, S100-F29, S100-F48 | contradiction | S100 calls Alpha 20 "momentum, value, quality, growth" while its formulas use price and volume only. |
| K1148 | S100-C072, S100-C059, S100-R077 | undefined | S100 does not give LLM parameters for o1/o4-mini or how non-ARR metrics are aggregated. |
| K1149 | S100-F57 | contradiction | S100 describes 10_day_volatility as "average volume" while the formula is std(R). |
| K1150 | S100-R128 | undefined | S100's health-check modules, "small tolerance" and "high correlation" are unquantified. |
| K1151 | S101-F08 | contradiction | S101 eq.2.9 uses V*_t where eqs.2.8 and 2.10 use t+1. |
| K1152 | S101-F70 | ambiguity | S101's Almgren-Chriss revenue uses q_t as the holding in one place and the amount sold in another. |
| K1153 | S101-F72 | ambiguity | S101 leaves t_j and t_{j−1/2} undefined and uses γ for permanent impact (also the discount factor) and λ for risk aversion. |
| K1154 | S101-F81 | contradiction | S101 defines δ^a_t = S_t − S^a_t, the opposite sign of (4.7) and (4.8). |
| K1155 | S101-F85 | undefined | S101 HJB (4.10) leaves u undefined and has no σ² term. |
| K1156 | S101-F88 | contradiction | S101 calls A(X, ξ) the "total number of shares" while it weights by (h + r_k). |
| K1157 | S101-F89 | ambiguity | S101 (4.14) writes L_k without a sum and a stray "+" subscript. |
| K1158 | S101-F50, S101-F32 | undefined | S101 leaves λ in the R-MAX bounds and K in the [142] bound undefined. |
| K1159 | S101-F33 | ambiguity | S101 writes β_n = 1/n^w while the text uses ω. |
| K1160 | S101-D036 | contradiction | S101 describes the UCB bonus as "inversely proportional" in one place and "proportional to confidence" in another. |
| K1161 | S101-F25, S101-F39, S101-X01 | contradiction | S101 algorithm line references are off by one. |
| K1162 | S102-D003, S102-D005 | contradiction | S102 defines V/L/M as "Not on disk", but 82 such entries (80 works) now have a PDF in trading-papers/, so the index status is stale. |
| K1163 | S102-D003, S102-D005, S102-R03, S102-C03 | undefined | S102 points to a "RefDocs/" location and a download-papers.sh script that do not exist; files are in docs/reference/trading-papers/. |
| K1164 | S102-D008, S102-R01, S102-X09, S102-X10 | ambiguity | S102's 39 status-M entries are unverified citations from memory and are not evidence. |
| K1165 | S102-I13 | ambiguity | S102 lists "Babu et al. 2020" as both supporting and challenging. |
| K1166 | S102-D224, S102-D225, S102-D226, S102-D227, S102-D228, S102-D229 | undefined | S102 lists six "not open access" books without a status code. |
| K1167 | S103-F43, S103-F46 | contradiction | S103 eq.(37) gives k1's numerator as P(N − k2D²) − QR, while solving eq.(34) needs an extra Q k2(B + CD) term; the verifier confirmed the printed k1 leaves an eq.(34) residual of −0.1224. This matters for coding the LQ policy mean. |
| K1168 | S103-F30 | contradiction | S103 eq.(24) line 1 has −(N/2)u² + Qu while the reward is −((N/2)u² + Qu). |
| K1169 | S103-F53 | ambiguity | S103 Remark 5's case C̃1 = 0 still contains √(C̃1² + D̃). |
| K1170 | S103-F79, S103-F17 | ambiguity | S103 eq.(53) writes D² where D̃² is meant, and eq.(13) writes σ̃(X_t^π) where X_t is meant. |
| K1171 | S103-X12, S103-X17 | ambiguity | S103's admissibility conditions differ from S93's Assumption 1 and Definition 1, and S103 reuses N, C, B, P, σ, C1 and R_t internally. |
| K1172 | S106-R28, S106-C01, S106-C13, S106-C25 | contradiction | S106 gives calibration error as 1e-5 to 1e-4 in one place, MSE 1e-9 to 1e-8 in another and absolute O(1e-4) in a third (different quantities). |
| K1173 | S106-C13, S106-I10, S106-I11, S106-I12 | contradiction | S106 cites Figure 5.1 for the 6-month MSE, but the figure has only 8/10/12-month panels. |
| K1174 | S106-F06 | ambiguity | S106's Radon-Nikodym density has "+½∫/ζ/²" where the usual form has "−". |
| K1175 | S106-F15 | ambiguity | S106's CLT interval probability tends to "1" where 1 − α is meant. |
| K1176 | S106-F42, S106-F45 | ambiguity | S106's Z SDE multiplier is N in one place and N_m in another. |
| K1177 | S106-R48, S106-R52, S106-R44, S106-C09 | contradiction | S106 says "Euler scheme" in one place and tamed Euler in another. |
| K1178 | S106-F30, S106-F28, S106-F29, S106-F31 | ambiguity | S106's ξ-update sum starts at j = 0 in one place and j = 1 in another, and the penalty is λh + ch² while the update uses MSE. |
| K1179 | S106-I09, S106-I14 | contradiction | S106 figure captions say "lower bound" while axes say "Lookback UB". |
| K1180 | S106-R47 | ambiguity | S106 says "calibrate the SDE (5.3)" where (1.1) is meant. |
| K1181 | S106-C40, S106-C44 | ambiguity | S106 Table 2 LB Lag. mult. and LB Augmented rows are identical (possible copy error). |
| K1182 | S106-F54, S106-F56 | undefined | S106 does not give the Lagrange-multiplier and upper-bound algorithms, epochs, learning rates, initial λ and c, or how local-volatility positivity is enforced. |
| K1183 | S106-C12, S106-C14 | ambiguity | S106 uses 10 runs in one place and 2 initialisations in the tables. |
| K1184 | S106-F51 | ambiguity | S106 calls the lookback an "ATM" call while the payoff has no strike, and writes X_0 vs S_0. |
| K1185 | S106-C22, S106-D25 | ambiguity | S106 uses V_0 for Heston and v_0 for an LSV parameter. |
| K1186 | S104-C004, S104-C071 | contradiction | S104 says 11 of the 161 significant anomalies have q-alphas with t ≥ 3, while Table 4 has 13 columns with /t_q/ ≥ 3 and per-category counts summing to 13. |
| K1187 | S104-C074, S104-C593 | contradiction | S104 text gives the Bm investment loading t = 3.09, while Table 5 column 38 gives 13.09. |
| K1188 | S104-C079, S104-C421, S104-C428 | contradiction | S104 text reports the supplier-industries momentum (Sim) q-alpha as 0.61% (t = 2.18), which matches Table 4 Sm1, while Table 4 Sim1 gives 0.54 (t = 1.65). |
| K1189 | S104-C096, S104-C001 | contradiction | S104 heads the profitability panel "(78)" but lists 79; panel counts sum to 446 against the caption's 447. |
| K1190 | S104-X02, S104-X05, S104-X04 | ambiguity | Look-ahead: S104 says F^q uses data "at least four quarters ago", while the rule for quarterly data is a four-month lag. |
| K1191 | S108-R031, S108-R035, S108-R071 | contradiction | S108 says Power Peg was only on the eighth server, but also that it was "present on those [seven] servers". |
| K1192 | S108-C13, S108-R117 | ambiguity | S108 describes the 2005 change as moving a function earlier in one place and as accessing code for another application in another. |
| K1193 | S108-R051, S108-R041, S108-R042 | ambiguity | S108 says 212 orders came "before the market open", while pre-market orders are described as distinct from the 212. |
| K1194 | S108-X08, S108-X14 | ambiguity | S108 refers to "credit and capital" thresholds in one place and "credit or capital" thresholds in another. |
| K1195 | S108-R010, S108-C08 | ambiguity | S108 requires compliance from July 14, 2011, with an extension to November 30, 2011 for unnamed requirements. |
| K1196 | S108-C02, S108-C09, S108-C17, S108-R039 | undefined | S108 gives the duration as about 45 minutes with no clock start or stop. |
| K1197 | S108-C03, S108-C17, S108-C06, S108-C09, S108-C20 | ambiguity | S108 gives "over 4 million" and "4 million" executions, and losses of "over", "more than" and "realized a" $460 million. |
| K1198 | S105-C0020, S105-C0023 | ambiguity | S105 gives Chronos Base/Large as 201M/709M in Figure 3 and about 200M/710M in fn11. |
| K1199 | S105-D034, S105-C0901, S105-D146 | ambiguity | S105's "TimesFM (200M)" is TimesFM 1, while TimesFM 2.5 is also 200M and citations are reused. |
| K1200 | S105-R036, S105-D089 | ambiguity | S105's "Liu et al., 2024" resolves to the DeepSeek-V3 report. |
| K1201 | S105-R064 | undefined | S105 reports MDD, largest one-day loss, skewness and excess kurtosis without formulas. |
| K1202 | S105-R085, S105-R080 | undefined | S105 does not give the validation block size, random seed value or TSFM fine-tuning hyperparameters. |
| K1203 | S109-I07, S109-I10, S109-I12, S109-I15, S109-I17, S109-C09, S109-C46, S109-C47 | ambiguity | S109 labels alphas "annualized in percent" while the printed magnitudes do not fit. |
| K1204 | S109-F14, S109-C07, S109-C49, S109-C58 | undefined | S109 writes eq.(14) for a 12-month window but applies it at T = 60 and 120. |
| K1205 | S109-F14 | ambiguity | Look-ahead: S109 eq.(14) at k = 0 gives r_{t+1}, the forecast target, as printed, while Figure V and p.10 imply lag 1 = r_t. |
| K1206 | S109-F38, S109-F39, S109-C45 | ambiguity | S109 reuses the r_{t+1} symbol for the standardised return. |
| K1207 | S109-I04, S109-R50, S109-I01 | ambiguity | S109 Figure IV says "t.s. mean weight" while the text describes a cross-sectional mean. |
| K1208 | S109-F15 | undefined | S109 writes N(0, 0.01) without saying whether 0.01 is a variance or a SD. |
| K1209 | S109-D08, S109-C02, S109-C08 | undefined | S109 does not define the information ratio or the sample period, does not name the 14 Goyal-Welch variables, and defines z only in fn7. |
| K1210 | S109-R31, S109-X02, S109-I07 | ambiguity | S109 says to "standardise the dependent variable" in one place and "without standardizing the predicted return" in another. |
| K1211 | S109-I14, S109-I16 | ambiguity | S109 Figures A.1 and A.2 captions name a kernel strategy that is not plotted. |
| K1212 | S109-R81, S109-R82, S109-X09, S50-R151 | ambiguity | S50 cites Didisheim et al. (2023) favourably, while S109 treats T = 360 as more credible than the short windows those results rely on. |
| K1213 | S107-R117, S107-D022 | contradiction | S107 text uses β = 5 for Panel 4, while the header and Figure 7 use 25. |
| K1214 | S107-R127, S107-C43 | contradiction | S107 says out-of-sample Sharpe "halves" while values go 0.526 → 0.706, and volatility 0.080 vs Table 4 0.082. |
| K1215 | S107-F049, S107-F164 | contradiction | S107 eq.(49) has a minus sign where (42), (D.9) and (C.2) have plus. |
| K1216 | S107-F022 | ambiguity | S107 eq.(22) inverts the capital-market-line ratio. |
| K1217 | S107-F009 | contradiction | S107 eq.(9) omits r while the text includes it. |
| K1218 | S107-F008 | contradiction | S107 says C_t is "of Eq.(12)" where it is (16). |
| K1219 | S107-F064, S107-F169 | ambiguity | S107 eq.(64) writes μ_0 vs μ, and μ̄ is undefined. |
| K1220 | S107-I04, S107-R145 | contradiction | S107 cites Λ in Eq.(21), which does not contain it. |
| K1221 | S107-F066 | ambiguity | S107 eq.(66) is missing the S-gradient terminal condition. |
| K1222 | S107-R086 | contradiction | S107 calls v² the "sole hyperparameter" while λ_TC is also one. |
| K1223 | S107-C07, S107-X27, S107-R144 | contradiction | S107 Table 1 says "calibrated" while the text says the parameters are "illustrative ... not fitted". |
| K1224 | S107-X22 | contradiction | S107 says the model "imposes this persistence" while eq.(80) is memoryless. |
| K1225 | S107-X34, S107-R186 | contradiction | S107 says the PINN solves eq.(54) while the deployed solver solves (D.7). |
| K1226 | S107-F090, S107-R142 | contradiction | S107 says a saturating envelope bounds turnover while τ_sat = None. |
| K1227 | S107-C38 | ambiguity | S107 measures z_tg with T in days against "ten percent annualized". |
| K1228 | S107-X27, S107-R117 | ambiguity | Look-ahead: S107's engineered signal (eq.80) uses future realised returns, σ_i is full-sample, the tilt κ is chosen for in-sample Sharpe, variants are compared on the test block, and 120 test episodes overlap 62 of 63 days; results are not evidence of edge. |
| K1229 | S107-R170, S107-F148, S107-F145, S107-F124, S107-F125, S107-F176, S107-F178, S107-F171, S107-F143 | contradiction | S107 appendices conflict with the main text: Lemma 1 a = 2βσ_k vs σ_k², (C.10)/(C.2) forms, ρ_ij undefined in (A.22), (D.19) C^impl vs C^jmp, (D.21) cost sign without discount, and (D.14) uncentred risk. |
| K1230 | S110-F23, S110-F24, S110-F59, S110-R081 | contradiction | S110 writes γ = τ/(κT) in one place and τ/(κ²T) in another. |
| K1231 | S110-F25, S110-F46, S110-F48, S110-F57 | ambiguity | S110 eq.(29) lacks a transpose, Appendix A mixes N and H, and B.1's Wishart scale 1/σ conflicts with E = σ². |
| K1232 | S110-R065 | undefined | S110 has a broken reference "(refeq:AP-eq)". |
| K1233 | S110-I15, S110-R137 | contradiction | S110 mentions "four restricted benchmarks" in one place and "three" in another. |
| K1234 | S110-F45 | contradiction | S110 lists FF5 as "SMB, HML, UMD, RMW, CMA", which includes UMD. |
| K1235 | S110-I05 | contradiction | S110 Figure 2b's legend shows FF3 while the caption says SMB + HML only. |
| K1236 | S110-C005, S110-C006, S110-C093, S110-R158 | ambiguity | S110 says K = 3 withholds "about 23 years", but FF25 1926-2016 gives about 30 years per fold. |
| K1237 | S110-X04, S110-R091, S110-R092, S110-F40, S110-F41 | ambiguity | S110 says "do not normalize or center" in one place, while §4.2 centres and normalises. |
| K1238 | S110-R075 | ambiguity | S110's cross-validation applies eq.(22) for the dual penalty, which needs eq.(28). |
| K1239 | S110-R155, S110-R051, S110-R024, S110-R096 | ambiguity | S110 B.1 uses a Wishart-regularised covariance "throughout our empirical work", while p.25 largely ignores covariance uncertainty and pp.5-6 call its impact "negligible"; per-fold re-estimation is unstated. |
| K1240 | S110-R131, S110-R132, S110-C005, S110-F39, S110-R095, S110-R096 | contradiction | Look-ahead: S110 chooses penalties on the entire sample (except 5), uses full-sample betas and volatility rescaling, and selects the anomaly set ex post. |
| K1241 | S110-R116, S110-C174, S110-C185 | ambiguity | S110 characteristic names differ between the text and Table 2a, and Table 6 rows 31 and 42 are both "Total Debt/Total Assets". |
| K1242 | S110-I19, S110-I20 | undefined | S110 leaves the shrinkage factor s undefined. |
| K1243 | S110-I08, S110-I11, S110-I13, S110-I14 | ambiguity | S110 says "absolute t-statistics" in one place and "t-statistics" in another, and Figure 8a's caption does not match its lines. |
| K1244 | S111-C005 | ambiguity | S111 uses 256 days as the annual return offset, while 252 is used elsewhere. |
| K1245 | S111-C006 | ambiguity | S111's MACD pair (16, 28) differs from (8, 24), (32, 96), and the MACD formula and short/long order are undefined. |
| K1246 | S111-F03, S111-F05 | ambiguity | S111 calls σ_n the "noise variance" while σ_n² is meant. |
| K1247 | S111-F20, S111-C103 | ambiguity | S111 eq.(15) writes "R + −C" and does not give C's units. |
| K1248 | S111-R86, S111-R87, S111-R88, S111-R89, S111-R90 | ambiguity | S111 says it outperforms up to 2 bps, while the cost-aware loss helps above 1 bp. |
| K1249 | S111-I12, S111-C020, S111-C022 | contradiction | S111 Exhibit 3 bolds a volatility of 1.72% while 1.57% is lower. |
| K1250 | S111-I13, S111-C026 | ambiguity | Look-ahead: S111 Exhibit 4 is rescaled to exactly 15.00%, possibly ex post. |
| K1251 | S111-C099, S111-X01, S111-R54 | ambiguity | Look-ahead: S111 winsorises at 5 EWM SD with a 252-day half-life without stating the series or causality, precomputes CPD features, implies causality on the test window only by "online", and does not state the causality of σ_t in the loss. |
| K1252 | S111-C004 | undefined | S111 does not define metric formulas, the EWM parameterisation (span or half-life) or σ_t annualisation. |
| K1253 | S112-D10, S112-R73, S112-C31, S112-C32, S112-C33, S112-C34, S112-C35, S112-C36 | undefined | S112 folds the temperature α into the reward scale and gives no α value. |
| K1254 | S112-F14, S112-F15, S112-F16, S112-C17 | undefined | S112 defines step sizes λ_V, λ_Q, λ_π but Table 1 gives one learning rate. |
| K1255 | S112-F02, S112-F18 | undefined | S112 leaves H, T (infinite horizon) and N undefined. |
| K1256 | S112-F10, S112-F19, S112-R45, S112-F20 | ambiguity | S112 eq.(9) writes Q(a_t, s_t), eq.(13) Q without θ, the min over two Qs appears only in prose, and eq.(14) writes s_l, a_l for s_t, a_t. |
| K1257 | S112-F21 | ambiguity | S112's r_π entropy term is undiscounted, unlike eq.(15). |
| K1258 | S112-R38, S112-R86 | contradiction | S112 Theorem 1 says "from any" in one place and "to any" in another. |
| K1259 | S112-C12, S112-R91, S112-C25, S112-C28 | ambiguity | S112 copies the hard target every "1000 gradient steps" in one place and "1000 iterations" in another; the interval unit is missing. |
| K1260 | S112-D57, S112-R66, S112-D58 | contradiction | S112's deterministic ablation uses a value update, while the text says it "does not use a value function". |
| K1261 | S112-D56, S112-F29 | ambiguity | S112 uses calligraphic D for the buffer and italic D for the action dimension. |
| K1262 | S112-F09 | undefined | S112 describes a target V network only; no target Q networks are described. |
| K1263 | S115-X03, S115-F25 | ambiguity | S115 sets the interest rate to zero "throughout", while r_t is added in G̃. |
| K1264 | S115-C11 | undefined | S115 does not define the c_t = 2% basis or fee accrual. |
| K1265 | S115-C14, S115-C15 | contradiction | S115 says R² is "~0.2" while the value is 0.18. |
| K1266 | S115-D21, S115-R49 | contradiction | S115 says trend explains "all the alpha" in one place and "most of the alpha" in another. |
| K1267 | S115-F33, S115-F49, S115-F29, S115-F60, S115-F62 | ambiguity | S115 eq.(26) has a stray "+" and missing dK, eq.(44) a sign slip, eq.(23) a "≥", and μ̂, σ_μ are undefined. |
| K1268 | S115-F13, S115-F28, S115-F29, S115-F50 | undefined | S115 leaves t_i, T_{k,t}, G_{k,t} and Cap undefined. |
| K1269 | S115-F23, S115-F29 | ambiguity | S115 may weight by w_k twice in eq.(20) relative to eq.(16). |
| K1270 | S115-D24 | ambiguity | S115 Figure 10's axis is √τ T^RP while eq.(24) defines T^RP. |
| K1271 | S115-F15 | ambiguity | S115 normalises eq.(15) and eq.(49) differently. |
| K1272 | S115-R68 | ambiguity | S115 compares implied volatility with a sum of squares without stating the conversion. |
| K1273 | S115-R36, S115-C07 | ambiguity | S115 aggregates over τ in Figure 5 and τ′ in Figure 4. |
| K1274 | S115-R48, S115-C12, S115-R71, S115-C06, S115-C08 | ambiguity | Look-ahead: S115 fits τ = 180 and λ in-sample to the SG CTA Index (Jan 2000 - Oct 2015), and γ and λ = 0.01/√τ on the full sample. |
| K1275 | S115-F26, S115-C14, S115-C15 | ambiguity | S115's convexity R² values are contemporaneous fits without significance tests. |
| K1276 | S115-X01, S115-X02, S115-X05 | ambiguity | S115 says trend following gives no protection against moves faster than the rebalancing interval or much shorter than τ, such as overnight gaps. |
| K1277 | S113-C003, S113-D26, S113-C068 | contradiction | S113 gives the exit as 0.5 in one place, while s_bc = 0.75. |
| K1278 | S113-R31, S113-R73 | contradiction | S113's variable-PCA rule uses "eigenvalues exceeds" in one place and "eigenvectors is equal to" in another. |
| K1279 | S113-C005, S113-R90 | contradiction | S113 gives the factor count as 10-20 in one place and 10-30 in another. |
| K1280 | S113-F19, S113-F16 | ambiguity | S113 eq.(10) sums to N where m is meant, and correlation sums start at k = 0. |
| K1281 | S113-F27 | ambiguity | S113 calls σ_eq the "equilibrium variance" while the formula gives a SD. |
| K1282 | S113-F35 | ambiguity | S113 writes the Sharpe ratio as "μ − r/σ" without grouping. |
| K1283 | S113-R59 | contradiction | S113's "0.15 × 7/300 ≈ 0.3" is wrong as printed. |
| K1284 | S113-D23 | ambiguity | S113 caption periods do not match rows (Figures 19, 23, 24, 27, 29, 31), and Figure 9 is missing OIH and XLE. |
| K1285 | S113-F33, S113-R63 | ambiguity | S113 uses Λ_t as a leverage factor in one place and the maximum fraction per stock in another. |
| K1286 | S113-R51, S113-R68, S113-R96 | undefined | S113 hedges with beta-weighted ETFs, uses S&P futures for synthetic ETFs, and states no PCA hedge. |
| K1287 | S113-C108 | ambiguity | S113 gives the PCA correlation window (1-year, 252 days) only in captions. |
| K1288 | S113-F40, S113-R61, S113-R53, S113-R58, S113-R69, S113-R76, S113-C095, S113-F51, S113-F52 | ambiguity | Look-ahead: S113 computes the signal and fills at the same close, calibrates cutoffs on 2000-2004 inside the reported back-test (on ETFs, then reused for PCA), chooses mean-centring and the 55% cutoff in the back-test, and needs all stocks' same-day close for the cross-sectional mean. |
| K1289 | S116-R117, S116-F06, S116-D12 | contradiction | S116 says SimNorm τ → ∞ gives one-hot and τ = 0 uniform, which conflicts with eq.(5), and states both "τ > 0" and "τ ∈ [0, ∞)". |
| K1290 | S116-D85 | contradiction | S116 Table 2 caption says "19 original ... 11 new" of 39 tasks, while rows show 28 N + 11 Y. |
| K1291 | S116-F07, S116-R031, S116-D13, S116-F06 | ambiguity | S116 eq.(6) samples H + 1 actions for "length H", discounts γ^h not relative to t, and eq.(5)'s concatenation index is unclear. |
| K1292 | S116-C015, S116-R059, S116-C157 | contradiction | S116 gives the 19M model's 80-task score as 57.1, 54.2 and 56.54. |
| K1293 | S116-R043, S116-R096 | contradiction | S116 gives the Humanoid action dimension as 21 in one place and 24 in another. |
| K1294 | S116-F03, S116-C127, S116-C128, S116-C129 | undefined | S116 eq.(3) has no loss weights while Table 8 gives 20 / 0.1 / 0.1. |
| K1295 | S116-R023, S116-R082 | undefined | S116 does not define the discrete regression (log transform, bin support, encoding). |
| K1296 | S116-F05, S116-R026, S116-C140, S116-C141 | undefined | S116 does not give the α percentile scaling or say which coefficient "entropy coef. 1e-4" is. |
| K1297 | S116-C110, S116-C139, S116-D09 | undefined | S116 leaves ‖A‖ in the iteration rule undefined and does not tie "Q-fn. momentum coef. 0.99" to the Q̄ EMA. |
| K1298 | S116-F10 | ambiguity | S116 says "magnitude of" while eq.(9) has no absolute value. |
| K1299 | S116-R056, S116-R102 | ambiguity | S116 gives few-shot as 20k in one place and 40k in another. |
| K1300 | S116-D40 | ambiguity | S116 cites SAC arXiv 1812.05905, not S112's paper, and reuses S, T, R, H, A and "temperature" internally. |
| K1301 | S114-C24, S114-F41 | contradiction | S114 requires "at least 10 bins, sample > 100" in one place and N > 10 in the Supplement. |
| K1302 | S114-C22, S114-F34, S114-F44 | contradiction | S114 says the liquidation horizon "exceeds 60 s" in one place and "≥ 60 s" in another. |
| K1303 | S114-R042, S114-R008, S114-R039 | contradiction | S114 Figure 5 rejects models "that supported universality", while elsewhere those models support nonuniversality. |
| K1304 | S114-R138, S114-C19 | contradiction | S114 dates Dataset 2 as 2015-2018 in one place and 2015-2019 in another. |
| K1305 | S114-C41, S114-C21 | contradiction | S114 says "about one thousand" stocks while there are 2,299 data points. |
| K1306 | S114-C42, S114-C01, S114-C21 | ambiguity | S114's Supplement includes ETFs and REITs while the main text says stocks only. |
| K1307 | S114-D062, S114-F24 | ambiguity | S114 defines σ_D from daily prices in one place and from midprices in another. |
| K1308 | S114-F04, S114-F11, S114-F14, S114-F51 | ambiguity | S114 uses prefactors c0, c, c_s and C_s, leaves c0 undefined, and (S2) mixes "∝" with c. |
| K1309 | S114-D061, S114-I10, S114-F12, S114-F31 | ambiguity | S114 uses signed Q in examples but positive Q bins. |
| K1310 | S114-C46, S114-F59 | ambiguity | S114 places the 11:30-12:30 lunch break inside an 18,000 s clock. |
| K1311 | S114-I25, S114-F60, S114-R146 | contradiction | S114 Figure S21 table omits σ_D relative to (SE3), and says "intraday" in one place and "daily" volatility in another. |
| K1312 | S114-F51 | contradiction | S114 (SB4) weights by I in one place and I² in another. |
| K1313 | S114-C51, S114-F39, S114-C06 | ambiguity | S114 gives the δ error bar as 0.057 in one place and 0.063 in another. |
| K1314 | S114-R139, S114-X11 | undefined | S114 leaves χ_s and the "extraordinarily large" order threshold undefined. |
| K1315 | S114-D091, S114-F23 | ambiguity | S114's null model assigns the tick per metaorder in one place and per transaction in another. |
| K1316 | S117-C019, S117-D25, S117-D29 | contradiction | S117 counts Volatility indices as 41 in one place and 31 in another, and Retail as 130k vs > 135k. |
| K1317 | S117-F16, S117-F17, S117-F24, S117-F30 | undefined | S117 leaves 1/H, d and T undefined. |
| K1318 | S117-R086, S117-I15, S117-I16 | contradiction | S117 §7.2's α(t, 1, τ) and τ set do not match Figure 4 axes and τ values. |
| K1319 | S117-R054, S117-R059 | undefined | S117 cites Appendix A for hyperparameter optimisation, which has no such details. |
| K1320 | S117-I13 | contradiction | S117 Table 3 highlighting does not match the ">0.1" caption. |
| K1321 | S117-R091, S117-C074 | ambiguity | S117 Figure 5 says the training period is 2001-2015, while data start 2000-01-03. |
| K1322 | S117-R097, S117-R098, S117-R099, S117-R100, S117-D30, S117-C069, S117-C063, S117-C071, S117-C072, S117-C073, S117-R026, S117-X01, S117-X04 | ambiguity | Look-ahead: S117 does not state the split for z-score statistics, uses Retail "Open" as a known future input, does not source future "On-promotion" values, may overlap Electricity/Traffic test and validation windows, says "up till and including t", and its masking allows self-attention (α = 0 only for i > j). |
| K1323 | S118-C014, S118-C075 | contradiction | S118 gives the FVIX/STR correlation as 0.83 in the text and 0.75 in Table II. |
| K1324 | S118-C044, S118-C140 | contradiction | S118 gives the turnover control as −1.19 (t −8.04) in the text and −1.46 [−10.7] in Table VII. |
| K1325 | S118-C052, S118-C159 | contradiction | S118 gives the 1/1/1 5-1 alpha as −0.82 in the text and −0.88 [−4.63] in Table X. |
| K1326 | S118-R55, S118-C027, S118-D87 | contradiction | S118 text sorts on β_FVIX while Table IV sorts on β_ΔVIX. |
| K1327 | S118-C026, S118-C089, S118-C090, S118-C091, S118-C092, S118-C093 | contradiction | S118 says alphas "monotonically increase" while values are −3.12, −3.39, ..., and one negative alpha has a positive t. |
| K1328 | S118-C144, S118-R95 | contradiction | S118 Table VII note rows do not match the table. |
| K1329 | S118-C028, S118-C105, S118-C106 | ambiguity | S118 calls t = −2.49 / −2.32 "significant at 1%" without stating sidedness. |
| K1330 | S118-C006 | undefined | S118 gives no minimum-observation rule for idiosyncratic volatility (S104 uses 15 daily returns). |
| K1331 | S118-X03, S118-X05, S118-R38, S118-R61, S118-R46, S118-R93, S118-R83, S118-D18, S118-C056, S118-C167, S118-C168 | ambiguity | Look-ahead: S118's FVIX is "formed with future information", b weights are estimated in the month applied, Fama-MacBeth and post-formation betas are full-sample, the AR innovation lag is chosen by BIC on the whole sample, only M = 1 is "definitely available at time t", and stable/volatile periods and NBER recessions are ex post. |
| K1332 | S119-F01, S119-F03, S119-R30 | ambiguity | S119 eq.(1) includes E[SR_n] while SR0 in eq.(2) omits it (H0: SR = 0); how SR0 is set when trials' mean SR ≠ 0 is unstated. |
| K1333 | S119-C07, S119-F04, S119-C09 | ambiguity | S119 does not fix the units of V[SR_n] (1/2 vs 1/(2 × 250)). |
| K1334 | S119-F02, S119-D21 | ambiguity | S119's PSR denominator needs raw kurtosis γ4 (Normal = 3), while the estimators are unstated. |
| K1335 | S119-C05, S119-I07 | contradiction | S119 Exhibit 1 uses V = 1 in one place and V ∈ {1, 4} in another. |
| K1336 | S119-C13, S119-C19, S119-D18 | ambiguity | S119 Exhibit 3.1 prints "[−10, −10]", cites a nonexistent Exhibit 2.1, and calls Z a cumulative function and a distribution. |
| K1337 | S119-F15, S119-R49 | undefined | S119's N̂ can be non-integer with no rounding rule, and the information-theoretic estimator has no formula. |
| K1338 | S119-D27, S9-D130 | ambiguity | S119 and S9 give different titles for SSRN 2326253. |
| K1339 | S120-F14, S120-F33, S120-F43, S120-F49, S120-F59 | contradiction | S120 defines acceleration four ways. |
| K1340 | S120-D17, S120-F13, S120-F32, S120-F42, S120-F48, S120-F57, S120-F21 | contradiction | S120 takes velocity from different sources in different equations. |
| K1341 | S120-F20, S120-F38, S120-F39, S120-C17, S120-F63, S120-F61 | ambiguity | S120 defines λ_adapt as √var in one place and √(var + 1e-6) in another, with the clamp unspecified vs (0.1, 10), and Algorithm 4 has L_phys on both sides. |
| K1342 | S120-I02, S120-C02, S120-C03, S120-C04, S120-C05, S120-C06, S120-C07, S120-C08, S120-C09, S120-C10, S120-C11, S120-C12 | contradiction | S120 says "twelve" indicators while 11 rows are listed. |
| K1343 | S120-F17 | undefined | S120 eq.(12) reuses n and m, and the ψ_1j index is undefined. |
| K1344 | S120-R054, S120-F04, S120-F09, S120-F05, S120-R057 | ambiguity | S120's reward uses w_{t−1} while μ_t depends on w_t, and eq.(5) starts at t = 0. |
| K1345 | S120-F18 | contradiction | S120's MDD in eq.(18) is non-negative while tables show negative values. |
| K1346 | S120-F17, S120-D27 | ambiguity | S120 does not give the Sharpe return frequency, "years", p_{t_f}, p_0, or APV and profit-loss ratio formulas. |
| K1347 | S120-R005 | ambiguity | S120's TD3 = DDPG and CRP = PAMR rows are identical in all tables. |
| K1348 | S120-R005, S120-R087, S120-R109 | contradiction | S120 claims PINN variants "consistently" outperform, while PPO_PINN is below UBAH/CRP and A2C_PINN (VN100) and TD3_PINN (CSI 300) are below UBAH. |
| K1349 | S120-F22 | undefined | S120 calls Vol_EMA "penalizing" but only logs it. |
| K1350 | S120-F13, S120-F32, S120-F48, S120-X04 | ambiguity | Look-ahead: S120's physics loss uses s_{t+1}/p_{t+1} in the actor loss (acceptable only as a training target), there is no validation period or tuning procedure, no asset selection rule, a single run, and no train/test gap with 60-day indicator look-backs. |
| K1351 | S121-R072, S121-R057, S121-R075 | contradiction | S121 calls Actor-Critic "least represented" while model-based methods are less represented. |
| K1352 | S121-R037, S121-C04 | contradiction | S121 calls Jin and El-Saawy the "first DQN" while it sits in the Q-learning row. |
| K1353 | S121-R039, S121-X20, S121-R040, S121-R130 | ambiguity | S121 calls Jiang and Liang the "first RL portfolio" against Jangmin 2006, and describes Jeong as single-stock in one place and indices in another. |
| K1354 | S121-C01, S121-D052 | contradiction | S121's search covers 1996-2022 while it cites 2023-2024 references, and the 167 publications are not identified. |
| K1355 | S121-F11 | ambiguity | S121 describes the TD error as expected minus actual reward, against its formula. |
| K1356 | S121-X15, S121-R103 | ambiguity | S121 says value-based methods are "exclusively" discrete while QT-Opt uses continuous CEM. |
| K1357 | S121-R118 | ambiguity | S121 announces "three distinct reward signals" but names two. |
| K1358 | S121-C29 | undefined | S121 says "SR above 3 is exceptional" without a citation or annualisation. |
| K1359 | S121-R068 | ambiguity | S121 says policy-based methods "converge more swiftly" and have a "slower learning rate". |
| K1360 | S122-C60, S122-C61, S122-C62 | undefined | S122 states no leverage cap or σ floor, while mean exposure reaches 186%. |
| K1361 | S122-R64 | undefined | S122 states the rebalancing frequency only for portfolios (daily), not for single assets. |
| K1362 | S122-R21, S122-F01 | undefined | S122 does not print the annualisation factor or say whether half-lives are in calendar or trading days. |
| K1363 | S122-C22, S122-X03 | undefined | S122 gives costs only for six asset classes, Exhibit 15 is gross, and roll turnover is excluded. |
| K1364 | S122-R66 | undefined | S122 gives no formula for the portfolio second-step scaling. |
| K1365 | S122-R16, S122-R70, S122-R72, S122-R73, S122-R74 | ambiguity | S122 says scaling adds momentum where a leverage effect exists and is "a bet on mean reversion" elsewhere, so gains outside equities and credit are not expected. |
| K1366 | S122-R47, S122-C04 | ambiguity | S122 gives start dates of 1957 vs 1958 and 1962 vs 1963 for bonds, and C52 "6.4%" is missing a minus sign. |
| K1367 | S123-R030, S123-F01 | contradiction | S123 R030 says "e_n = q^B_{n−1}" when the bid falls, while F01 gives −q^B_{n−1}. |
| K1368 | S123-R026, S123-F01 | ambiguity | S123 assumes one event between observations, while NBBO updates can change both sides. |
| K1369 | S123-R035, S123-D07, S123-D08, S123-D09, S123-C003, S123-C004, S123-C005, S123-F03 | contradiction | S123 §2.2 event names differ from the bullets and figure labels. |
| K1370 | S123-F09 | ambiguity | S123's AD_i normaliser is 2(N(T_i) − N(T_{i−1}) − 1). |
| K1371 | S123-R067, S123-F14 | ambiguity | S123 calls the intercept of the log regression "an estimate of parameter c", while it estimates log c. |
| K1372 | S123-R093, S123-R111, S123-R114, S123-R115 | undefined | S123 does not give the units of β, c and AD, the log base, the indicator I or the TAQ codes. |
| K1373 | S123-C169 | ambiguity | S123 reports outliers: WIN c = 5.81, λ = 1.60; APOL, AZO and CME R² 2-13%. |
| K1374 | S123-X01, S123-C011, S123-R073, S123-I12, S123-I13 | ambiguity | Look-ahead: S123's regressions are contemporaneous with no lagged or out-of-sample test, footnote 3 notes a "possible tautology" (R² 35-60% when price-changing events are excluded), AD_i is measured in the same half-hour as β, and intraday patterns are normalised by full-sample averages; the 65% R² is explanatory, not a forecast. |
| K1375 | S124-F01, S124-F02, S124-F08, S124-D18, S124-D22, S124-D29 | ambiguity | S124's overfit boundary is "≤ N/2" in one place, "< N/2" in another and λ ≤ 0 in a third, with the median in one place and the mean in another and no tie rule. |
| K1376 | S124-C05, S124-C20, S124-F03, S124-C13, S124-C14, S124-C17, S124-C11, S124-C09 | contradiction | S124 gives 12,780 combinations while C(16, 8) = 12,870, Figure 3 PBO as 4%, 0.04% and 0.04, and 78% vs 0.74. |
| K1377 | S124-R30, S124-R32, S124-R37 | ambiguity | S124 step c) says "(the testing set)" for the training set J, writes r^c_{n*} in Ω*_{n*}, and says "outperformed" for underperformance. |
| K1378 | S124-C23, S124-C25, S124-C31 | contradiction | S124 gives 8,800 nodes while 22 × 20 × 11 × 2 = 9,680, stop-losses −1/−10 lie outside [0..10], and SR 1.3 vs 1.27. |
| K1379 | S124-F14, S124-F13 | ambiguity | S124 reuses N as the sample size and x as both a limit and a variable. |
| K1380 | S124-C20, S124-C21, S124-X13, S124-C22 | undefined | S124 does not state N, T or S in figures, the SR formula and annualisation, what happens when T is not divisible by S, or PSR, MinTRL and MinBTL formulas. |
| K1381 | S125-C27, S125-C20, S125-C02, S125-C53 | contradiction | S125 Table 1 Nonlinear gives 0.6% / 0.47 / 1.2 / 2.5 while the text gives 1% / 0.46 / 1.23 / 2.48; it says "t near 3.0" while SR t is 4.5 and IR t 2.9; and it says "monthly alpha of 5.8% per annum". |
| K1382 | S125-I11 | contradiction | S125's headline c = 1000 is unreachable for T = 60 and 120. |
| K1383 | S125-F058, S125-F089, S125-F090, S125-F091 | contradiction | S125 gives z* differently in Proposition 6, Appendix D and eq.(158). |
| K1384 | S125-F059, S125-F017, S125-F063, S125-F067, S125-F087, S125-F074, S125-F009 | ambiguity | S125 has a μ sign slip, Var_t[R²], a missing first-order cos term, an eq.(25) slip, "(Z + Z)", m(z; c) vs m(−z; c) and b* vs b*,P. |
| K1385 | S125-R086, S125-R107, S125-I11, S125-I16, S125-R117, S125-I24, S125-R134, S125-C30, S125-C12, S125-R102, S125-C10 | ambiguity | Look-ahead: S125 scales returns by trailing 12-month SD without defining the alignment with R_{t+1}, uses full-sample scaling in Figure 15, rescales to equal volatility ex post in App. G, averages over 1,000 RFF draws rather than one tradable strategy, and picks c = 1000, z = 10^3 from a grid without multiple-testing adjustment. |
| K1386 | S125-F062, S125-R089, S109-R31 | ambiguity | S125 scales random Fourier features as P^{−1/2}[sin, cos], while S109 uses √(2/P)(cos, sin) and says KMZ do not pre-multiply. |
| K1387 | S125-R010, S125-X07, S125-R080, S125-R084 | ambiguity | S125 says "always use the largest approximating model", but also that it is "not a license to add arbitrary predictors", subject to Theorem 7's conditions, with double ascent an "artifact of insufficient shrinkage". |
| K1388 | S125-I24 | ambiguity | S125 gives sample periods as 1926, 1930 and 1931 and subsamples without reconciling them. |
| K1389 | S126-C017 | undefined | S126 requires "Σ_{j=0}^{∞} (1 − δ)δ^j = 60 days", but the sum equals 1 for any δ, so δ is undetermined (the factor j is missing). |
| K1390 | S126-F03, S126-F04, S126-F15, S126-F23, S126-I13 | ambiguity | Look-ahead: S126 writes the volatility as σ_t in one place and σ_{t−1} in another, and t is daily in eq.(4) but monthly in eq.(3). |
| K1391 | S126-R52, S126-F09 | ambiguity | S126's wild bootstrap does not impose β = 0 but is described as a test of the null. |
| K1392 | S126-F11, S126-F17, S126-F19, S126-I19, S126-R26 | undefined | S126 does not give the pairs bootstrap draw scheme and T, says TSH cumulative return in one place and mean × t in another, and leaves "investable", N, N_buy, N_sell, the roll rule and Newey-West lags undefined. |
| K1393 | S126-C030, S126-C345, S126-R20, S126-R73, S126-C352, S126-C366, S126-C028, S126-C338, S126-R45, S126-C169 | contradiction | S126 text conflicts with its tables: p 0.29 vs [0.26]; "always indifferent from zero" vs Table 10 0.32*, 0.42*, 0.45**; "only five" vs 7 significant; "strongly rejected" vs ANOVA p = 0.08. |
| K1394 | S126-R39, S126-C181, S126-C182, S126-C194, S126-R21, S126-C367, S126-C372, S126-C010, S126-C082 | contradiction | S126 says t ≈ 4 at 12 months while h = 12 gives t = 0.29 and h = 11 gives 3.63 (Panel B 4.34), calls slopes "close to zero" while they are 0.19 and 0.30, and gives FTSE 15.87 vs S&P 15.20. |
| K1395 | S126-F12, S126-F13, S126-F14, S126-R46, S126-R52, S126-C045, S126-F02 | ambiguity | Look-ahead: S126's fixed-effects demeaning uses the full sample (the paper calls it "looking-forward bias"), the wild bootstrap is drawn from full-sample estimates, the simulation is calibrated to the full sample, and the R²_OS window is unstated. |
| K1396 | S127-C002, S127-C026, S127-C030, S127-I19 | contradiction | S127 counts currencies as 12 cross pairs from 9 currencies, 10 exchange rates, 9 USD rows and 10 currencies in Figure 2, and Table 1 has 55 rows against 58 instruments. |
| K1397 | S127-C018, S127-C021, S127-R103, S127-C015, S127-R035, S127-R105 | contradiction | S127 text conflicts with tables: correlations 0.10/0.07 swapped; R² 60%/12% vs 56%/14%/17%; "first four rows" vs five; loadings "not significant" vs t 2.67, 2.02; net long except natural gas vs cotton −0.1%; spot vs roll "almost the same" 0.017 vs 0.030. |
| K1398 | S127-F07, S127-F08, S127-X03, S127-C008 | contradiction | Look-ahead: S127 eq.(5) and the diversified-factor formula divide by σ_t, while the text says volatility at t−1 is applied to time-t returns and sizes positions at 40%/σ_{t−1}. |
| K1399 | S127-F02, S127-F07 | ambiguity | S127 mixes daily and monthly time indices and does not say which daily σ is used for a month; r̄_t is "computed similarly" with causality unstated. |
| K1400 | S127-C004, S127-F07 | undefined | S127 leaves costs, roll date and method, risk-free rate, simple vs log returns, what 261 counts, sign(0), leverage caps or volatility floors, asset-class weighting, portfolio target, currency-pair construction and XS-MOM rank scaling undefined. |
| K1401 | S127-R040, S127-R112, S127-R113, S127-R116, S127-I15, S127-C009 | ambiguity | Look-ahead: S127's pooled regressions, Table 6, Figure 4 curve, Figure 2 constant-vol scaling and VAR coefficients are full-sample. |
| K1402 | S128-C02, S128-C10, S128-C11, S128-C12, S128-C13, S128-C14, S128-C15, S128-C16, S128-R78 | contradiction | S128 lists Apple, Nvidia, Microsoft, Meta and Google, while results cover AAPL, GOOGL and AMZN. |
| K1403 | S128-C20, S128-C15 | contradiction | S128 says MDD does "not exceed 2" while AMZN is 2.11. |
| K1404 | S128-F02, S128-C06, S128-C15, S128-C21, S128-C24 | ambiguity | Unverified arithmetic: S128's ARR is barely above CR over about 3 months, inconsistent with the eq.(S2) annualisation. |
| K1405 | S128-C16, S128-C09 | ambiguity | S128's "Improvement(%)" is mostly a points difference (7 of 9 cells; GOOGL SR 4.26 and AMZN CR 6.10 match no baseline), against "margin of 6.1%". |
| K1406 | S128-C11, S128-C13, S128-C14 | ambiguity | S128 gives ZMR GOOGL CR −0.58 vs ARR 0.58, SR/MDD identical to SMA, and MACD AMZN "−". |
| K1407 | S128-D64, S128-C10 | ambiguity | S128 says Buy and Hold invests "equal amounts in all selected stocks" while results are per ticker. |
| K1408 | S128-R46, S128-R47, S128-D18, S128-R72, S128-R75, S128-D17, S128-X02, S128-R10, S128-F03, S128-F04, S128-C19 | undefined | S128 leaves debate rounds n, the facilitator rule, the reflective agent, the global-state schema, risk limits, F04 symbols and the Sharpe frequency, risk-free rate and annualisation undefined. |
| K1409 | S128-R58, S128-R29, S128-C06, S128-I21 | undefined | S128 gives no execution price or time, order type, sizing, capital, costs or slippage, and says "Long / Short" while actions are buy/sell/hold. |
| K1410 | S128-C02, S128-C18, S128-C15, S128-R71, S128-R75 | ambiguity | S128 tests on a 3-month window with no stated runs or seeds, no dispersion and no ablation, yet credits the debate and risk team. |
| K1411 | S128-C15, S128-C19, S128-R66, S121-C29, S121-X25, S121-X26 | ambiguity | S128 reports Sharpe 8.21 / 6.39 / 5.60 and calls "above 3" excellent, while S121 says SR above 3 is exceptional and a sign of overfitting or forward-looking bias. |
| K1412 | S128-R59, S128-D64, S128-D65, S128-D66, S128-D67, S128-D68, S121-X24 | ambiguity | S128 gives agents news, social, insider, fundamentals and 60 indicators while baselines use prices only, which S121 lists as an unequal-information pitfall. |
| K1413 | S128-I16, S128-I19, S128-I32, S128-I38, S128-I42, S128-X05 | ambiguity | Look-ahead: S128's news has no timestamps, fundamentals are not point-in-time, and demo tool calls run up to the decision date; X05's claim covers input data only. |
| K1414 | S129-D035, S129-F07 | contradiction | S129 measures ME in million USD in one place and billion in another, and uses log(1 + ME) vs log(me). |
| K1415 | S129-R021, S129-C040 | contradiction | S129 says the exponent is "close to ½", while the log-log coefficient is 0.35 (0.346 in Figure A1). |
| K1416 | S129-F07 | ambiguity | S129 eq.(7) uses θ_2 twice and omits θ_1, and the x_{t−1} subscript is inconsistent. |
| K1417 | S129-F08, S129-R101 | contradiction | S129 computes a from sample medians in one place and means in another, and calibration uses column (10) vs (5). |
| K1418 | S129-F08, S129-R097, S129-R103 | ambiguity | Look-ahead: S129's a comes from full-sample medians, coefficients are in-sample and applied back to 1984, the time trend is extrapolated, r_mkt and r_dgtw over the trade life must be zero ex ante, and MI_temp uses the next-day close. |
| K1419 | S129-F07, S129-F08 | undefined | S129 does not print θ_0, country fixed effects or the medians, so the full model cannot be reproduced, and whether turnover is one-way is unstated. |
| K1420 | S129-C003 | ambiguity | S129 states the effective spread as "0.015% per year", a unit that does not fit a spread. |
| K1421 | S130-F12, S130-F10 | contradiction | S130 eq.(11) uses R_t while eq.(9) defines R_{t+1}. |
| K1422 | S130-F13 | undefined | S130 leaves X_t undefined in eq.(12). |
| K1423 | S130-F04, S130-D15, S130-C144, S130-F01 | ambiguity | S130 writes the head count as h in one place and H in another, and M(x_κ) vs M(x_q). |
| K1424 | S130-R38, S130-C007 | contradiction | S130 says "1995 to 2021" while data end in 2020, and Scenario 3 ends 15 Oct 2020. |
| K1425 | S130-R56 | undefined | S130 reports "25 commodity futures" Sharpe 1.23 in no table. |
| K1426 | S130-D62 | ambiguity | S130 labels a "Test From" column as the out-of-sample training window. |
| K1427 | S130-I04 | undefined | S130 does not define the TSMOM and Long-Only benchmark rules, the MACD formula, the 60-day EWM convention, daily vs annualised σ, r_{t+1}, metric formulas or the risk-free rate. |
| K1428 | S130-C123, S130-I08, S130-D18, S130-C126, S130-R69, S130-R70, S130-R71, S130-R72, S130-R73, S130-R37, S130-C131, S130-R29, S130-R59 | ambiguity | Look-ahead: S130's winsorisation causality is unstated, Exhibit 5's rescale to 15% is unexplained, CPD causality is deferred to [9], hyperparameters and early stopping use validation Sharpe with no deflation, there is no embargo between validation and test, seeds are unstated, and back-adjusted history is recalculated at each roll. |
| K1429 | S131-C007, S131-C103, S131-C104, S131-C105, S131-C106, S131-C107, S131-I10, S131-C028 | contradiction | S131 says factor data start in 1968 while rows start Jan-65, and Iron Ore starts Apr-13 against "1973-2008". |
| K1430 | S131-C165, S131-C065 | contradiction | S131's 14-country list omits BRL, COP and CLP, which appear in tables. |
| K1431 | S131-C015, S131-C126 | ambiguity | S131 says "kurtosis" while the column is "Excess Kurtosis" 1.38. |
| K1432 | S131-F07, S131-R45, S131-R67, S131-F04, S131-C120, S131-D06, S131-R20 | undefined | S131's alpha regression has one regressor while the text mentions "other known factors", and the "All Assets and Factors" weighting, annualisation, Table 1 SD estimator, zero past return, leverage cap, portfolio target, risk-free rate, r̄ weights, warm-up and costs are undefined. |
| K1433 | S131-F02, S131-F03, S131-F06, S131-F08, S131-R24, S131-R34, S131-C158, S131-R60 | ambiguity | Look-ahead: S131 states no lag between estimate, signal and trade, chose the 12-month horizon from turnover and prior literature with a sample overlapping MOP to 2009, and Figure 3 rescales to 10% ex post with an in-sample smile fit. |
| K1434 | S131-C014, S131-F03 | contradiction | S131 says δ = 0.98 gives a 60-day centre of mass, but δ/(1 − δ) = 49 days at δ = 0.98; a 60-day centre needs δ = 60/61 ≈ 0.9836. |
| K1435 | S131-R06, S131-R45, S131-R50, S131-R51, S131-R39, S126-R46 | contradiction | S131 disputes S126 (2018 SSRN version) using alpha over an equal-volatility passive portfolio and time-clustered pooled t-statistics, while S126 argues pooled t-statistics are biased and uses bootstrap. |
| K1436 | S132-C10, S132-C13, S132-C19 | contradiction | S132 Figure 1 gives 0.8/5.9/5.0, while Table 1 n = 5 gives 0.78/5.7/5.0 (equal to Table 2 Commodities). |
| K1437 | S132-C57 | contradiction | S132 Table 8 currencies differ from Table 2 with no pre-1973 extension. |
| K1438 | S132-C09, S132-C54, S132-R57, S132-D23, S132-I11, S132-I12, S132-D22 | ambiguity | S132 says "above 2.1 / 1.6 / 10" against printed 2.1 / 1.6 / 10.5, "since 1970" while the axis starts in 1960, includes pre-1800 data in Tables 5-6 despite an 1800 start, and calls Figure 7 both "10-year cumulated" and "average P&L". |
| K1439 | S132-D10, S132-C61, S132-C66 | ambiguity | S132 uses a daily drift μ for a monthly strategy, and the Figure 5 normalisation and "3-day trend" are undefined. |
| K1440 | S132-R41, S132-R42, S132-D11, S132-F02, S132-F04 | undefined | S132 says cost of carry "can only improve" results without support, and leaves β for T*, annualisation, weighting, capital and the volatility target undefined. |
| K1441 | S132-F01, S132-F02, S132-D07, S132-C04 | ambiguity | Look-ahead: S132 does not say whether p(t′) is the price at the beginning of month t′, leaves sign(0), σ_n(t−1) inclusion and warm-up undefined, and chose n = 5 on the full sample while n = 3 prints higher SR and t since 1960. |
| K1442 | S133-C35, S133-R57, S133-R67 | contradiction | S133 says "18 months after" in one place and "one year" in another, against the dates. |
| K1443 | S133-C36, S133-C38, S133-C39, S133-C40, S133-C31, S133-C34, S133-C37 | contradiction | S133 trains for 19 months in one place while Jan 2014 - May 2015 is 17 months, and Table 2's 19-month training overlaps the Jun-Jul 2015 test window. |
| K1444 | S133-R05, S133-R17, S133-R49 | ambiguity | S133 gives different lists of normalised variables. |
| K1445 | S133-C01, S133-C17, S133-C42, S133-R65 | ambiguity | S133 counts stocks as 1000, 2 × 500, and 489/500/25/50/1,000. |
| K1446 | S133-F07, S133-F05, S133-I04, S133-C29, S133-R53, S133-R50, S133-C23, S133-C24, S133-C20, S133-C21 | undefined | S133 leaves ΔP_t, A-D in eq.(3.−1), τ_0, Figure 2 indices, N's unit, small/large tick, whether accuracy is in points or relative, the decision rule, zero changes and the significance test undefined. |
| K1447 | S133-R48, S133-I14, S133-I15 | ambiguity | Plot reading, unverified: S133 says the universal model "consistently outperforms", while some axis ranges are negative. |
| K1448 | S133-F05, S133-R64 | ambiguity | S133 predicts next mid-price direction, including moves within a 1-cent tick, over sub-second to seconds horizons with no costs, spread, latency, fills or P&L; "exploitable" is untested and directional accuracy is not tradable profit. |
| K1449 | S133-C01, S133-C14, S133-C17, S133-I20 | ambiguity | Look-ahead: S133's universe "traded on the NASDAQ between January 1, 2014 and March 31, 2017" may be survivorship-selected, there is no validation set, and architecture and lag choices are compared on the Jun-Aug 2015 test window. |
| K1450 | S134-F01, S134-F02, S134-C009, S134-F04, S134-F11, S134-C097, S134-R144 | undefined | S134 leaves the commodity value log scope and averaging, currency quotation (US among 10 currencies), rank direction and ties, the c_t formula, index k and the composite bond index undefined, and the Dimson correction reference is missing. |
| K1451 | S134-C094, S134-C069, S134-C200, S134-C175, S134-C159, S134-C155, S134-C185, S134-C201 | contradiction | S134 text conflicts with tables: Sharpe 1.45 vs 1.42/1.59; 84% vs 74%; R² 0.64/18 bp vs 0.642/0.00181 vs 0.68/19 bp. |
| K1452 | S134-C152, S134-C154, S134-R120, S134-R116, S134-C208, S134-C204, S134-C206, S134-C216 | contradiction | S134 Figure 6 CAPM global vs U.S. values and FF6 0.601 vs 0.62 differ, Figure 3 dates June 2010 vs July 2011, Table VII 1992-2010 vs 2011, and 0.99 vs 0.77. |
| K1453 | S134-R125, S134-C128, S134-C130, S134-R121, S134-C134 | contradiction | S134 calls value and momentum "immune to funding shocks" while TED and swap coefficients are significant, and says Acharya-Pedersen liquidity is "negatively related" while the coefficient is +0.0010. |
| K1454 | S134-R094, S134-R173 | contradiction | S134 calls the portfolios "market neutral" in one place and says they "need not have zero beta" in another. |
| K1455 | S134-D020, S134-R110, S134-R114, S134-D024, S134-R183 | ambiguity | S134 does not fix the AR(2) order of operations or whether PC weights are full-sample or recursive, and defines the liquidity split inconsistently. |
| K1456 | S134-R065, S134-R067, S134-R072, S134-R076, S134-R171, S134-C203, S134-R073, S134-X05 | ambiguity | Look-ahead: S134 weights markets and asset classes by inverse full-sample volatility in every Global row, Figure 2 and VAL/MOMeverywhere; the ex-ante version is only "similar", and X05 says a real portfolio "would need to" use ex-ante volatility. |
| K1457 | S134-D010, S134-F02, S134-D015, S134-D016, S134-F05 | ambiguity | Look-ahead: S134 uses country BE/ME, CPI and inflation forecasts with no publication lag, an ex-post NBER dummy, and does not state r_it timing against the signal date. |
| K1458 | S134-X04, S134-R164, S134-R071 | ambiguity | S134 reports gross returns only, so it gives no support for net-return claims. |
| K1459 | S135-X08, S135-R065, S135-R066, S135-F28, S135-R108, S135-X09 | ambiguity | Look-ahead: S135 recommends fitting and valuing on the same paths "to minimize computational time" (Table 2: "only 5% ... larger than two standard errors"), while Proposition 1's proof assumes cash flows i.i.d. across paths, not shown with θ fitted on the same paths. |
| K1460 | S135-R031, S135-R034, S135-F09, S135-R108 | ambiguity | S135 states the exercise rule as "≥" in one place and as "positive and ≥" in another. |
| K1461 | S135-F02 | ambiguity | S135 uses K for exercise dates and strike, V for option value and a variance term, N for paths and bucket index, S for stock and swap value, and σ three ways. |
| K1462 | S135-C033 | ambiguity | S135 does not derive .94176, and §6 strike, initial price and path count are unstated. |
| K1463 | S135-F02, S135-C185 | contradiction | S135 eq.(8) writes P_T, eq.(17) has exp(2r) without T, F02 column order differs, and the C185 bucket boundary is inconsistent. |
| K1464 | S135-R052, S135-X07, S97-R69 | ambiguity | S97 says continuation-value errors "do not impact" the exercise boundary, while S135 says its lower-bound property is "not shared by algorithms that simply discount back functions based on the estimated continuation value". |
| K1465 | S136-F60, S136-F63, S136-C016, S136-R072 | ambiguity | Look-ahead: S136's RV_{t,t+30} is realised over the next 30 days, an ex-post target, never a same-day feature; overlapping daily windows use NW 30 lags in-sample, the variance beta and cross-sectional regression are full-sample, and names are chosen on quote availability over the whole sample. |
| K1466 | S136-D009, S136-F38, S136-F39, S136-F42, S136-I01 | contradiction | S136 assigns calls and puts inconsistently, describes RP in words against RV − SW, uses ln(RV/SW) in eq.(33) but ln(SW/RV) in eqs.(60)-(61) and Table 9, and Figure 1's LRP sign differs from Table 5. |
| K1467 | S136-F60 | ambiguity | S136 annualises with 365/30 calendar days and does not say how non-trading days enter the 30-day sum. |
| K1468 | S137-F16, S137-X02, S137-C10 | ambiguity | S137 normalises kernels as an infinite discrete sum in one place, "normalized over 4 years" in another and with a continuous constant (3.10) in a third, while truncating at 1,000 days. |
| K1469 | S137-F09, S137-F12 | undefined | S137 plots R_1 unitless while VIX, RV and Σ are in % and RMSE in decimals; the RV formula and annualisation are unstated. |
| K1470 | S137-F16, S137-X03, S137-C04, S137-C12, S137-C16, S137-C29, S137-X05 | contradiction | S137 Table 3 gives α_1 = 1.00 (VIX9D) and 0.78 (Nikkei 225 VI) while (3.9) requires α > 1 (X03 needs only α_1 > 1/2), and δ_1 values range from 0.008 to 0.063; the β sign limits of (3.7)/(3.13) conflict with the unconstrained fit. |
| K1471 | S137-R084, S137-C02 | ambiguity | Look-ahead: S137's features at t include day t's return and the implied-volatility target is observed at t, so VIX "prediction" is a same-close nowcast; only RV targets at t+1, n = 3, 5 are forecasts. All parameters are fitted in-sample 2000-2018, and refitting per Appendix C window is unstated. |
| K1472 | S138-R086 | ambiguity | S138 does not say whether m(2, Δ) is computed on log σ or log σ², which changes ν² by a factor of 4. |
| K1473 | S138-F34 | ambiguity | S138 does not define "HAR(3)", sums i = 0..5 and 0..20, and does not restate the Table 5.2 P formula. |
| K1474 | S138-C001, S138-C012, S138-C061, S138-C008, S138-C063, S138-X04 | contradiction | S138 gives H as "of order 0.1", 0.08-0.2, 0.06-0.20 and 0.06 < H < 0.2 against Table B.2's 0.059 and 0.206, and gives S&P H as 0.142, 0.124 and 0.14. |
| K1475 | S138-C004, S138-C024, S138-C023, S138-R069, S138-R058, S138-F05, S138-R098, S138-F40 | contradiction | S138 counts 3,540 days in one place and "3,500 days" in another, "five years" vs "over a decade", skew ~1/√τ vs a fitted τ^{−0.4}, and "only one parameter - H!" while ν² and c are also needed. |
| K1476 | S138-F15, S138-F53, S138-F20, S138-F21 | ambiguity | S138 eq.(3.3) writes dW^H_t, (C.1) drops α²/δ², and Var[log σ] is α^{2H} in one place and 2α^{2H} in another. |
| K1477 | S138-R083, S138-R084, S138-R086, S138-F35, S138-C028, S138-R080, S138-R077 | ambiguity | Look-ahead: S138 computes H per asset on the whole period, ν² on an unstated (likely in-sample) sample, and the P denominator with the whole-period mean of log-variance; the HAR window, Riemann step, lower-limit cut-off and history length are unstated. |
| K1478 | S139-F04, S139-C004 | ambiguity | Look-ahead: S139 eq.(2) as printed sums f_{t+d} for d = 1/22..1, dates after t, while the text says "previous month" and captions write c/RV²_{t−1} applied to f_t; there is no division by the day count. |
| K1479 | S139-F09, S139-R045 | ambiguity | Look-ahead: S139's MVE weights b are in-sample maximum-Sharpe, and its expected-variance model is fitted in-sample. |
| K1480 | S139-F02 | ambiguity | S139 writes weights differently across tables (1/RV²_t without c in Tables 4-5, c/E_{t−1}[RV²_t] in Table 8), and the expected-variance model is AR(1) of log variance in one place and three lags in another. |
| K1481 | S139-C077, S139-C078, S139-C083, S139-C084, S139-C007, S139-C082, S139-C132 | contradiction | S139 Table 4 gives α 3.85% for w = 1/RV_t and 3.30% for expected variance, while Table 5 gives 3.30 for realised volatility and 3.85 for expected variance; it prints √12 × (12.5/50) as 0.875 (it computes 0.866); and it describes a BAB-controlled result as "identical" while Table 9 gives 3.83 against 4.86 in Table 5. |
| K1482 | S139-C014, S139-C079, S139-C080 | undefined | S139 does not say whether costs apply to one-way or round-trip /Δw/, and No Leverage and 50% Leverage show the same /Δw/ 0.16. |
| K1483 | S140-R005, S140-X14, S140-R174, S140-I07 | contradiction | S140 ends the sample "until the end of 2007", in "the first 11 months of 2007", "through August and September", and Figure 2 "to December 31, 2007". |
| K1484 | S140-R097, S140-R186 | contradiction | S140 says the MA coefficients "sum to zero" in one place and "sum to one" in another. |
| K1485 | S140-F10, S140-F28 | ambiguity | Look-ahead: S140 eq.(4) sums l = 1..q while A.1 sums l = 0..q−1, which decides whether R_{i,t} at the signal date is held. |
| K1486 | S140-F19 | ambiguity | S140 eq.(12) drops the (N−1)/N² term. |
| K1487 | S140-I16, S140-R130, S140-R131 | contradiction | S140 starts intraday positions at 9:30am + m in one place and + 2m or 9:40am in another. |
| K1488 | S140-F09, S140-R058, S140-R059, S140-F04 | ambiguity | Look-ahead: S140 does not state the daily contrarian execution price (same-close is stated only for monthly factor portfolios), places intraday trades at the signal's last trade with no skip, uses S&P 1500 2007 membership fixed on Jan 3, 2007 (survivorship), and chose the Figure 5 σ ratio of 50 "arbitrarily" with hindsight. |
| K1489 | S141-F11, S141-F23 | contradiction | S141 Theorem 4.3 takes the expectation over s ~ π_{D,t}, while proof A.2 uses s ~ π_t. |
| K1490 | S141-F06, S141-F11, S141-F18, S141-F23, S141-F27, S141-F07, S141-R036, S141-I02, S141-D09, S141-F34, S141-F37, S141-F38, S141-F42 | ambiguity | S141 defines ε_m on p(s′, r / s, a) but uses p(s′ / s, a) in the theorems, defines ε_π as max TV but measures KL, and uses KL in lemmas stated for TV. |
| K1491 | S141-F38, S141-F13, S141-F16, S141-F06, S141-C14, S141-C01, S141-D06 | undefined | S141 leaves r_max, R, λ_π, V^π, π_{D,t}, the Table 1 architecture target and numeric γ undefined, and D06 says "the model p" while p is the true dynamics. |
| K1492 | S141-R038, S141-R037 | ambiguity | S141 compares η̂ and η inconsistently. |
| K1493 | S141-R078, S141-I13, S141-C15, S141-C02 | contradiction | S141 says the "No model" ablation uses G = 10, 20, 30, "the same range as MBPO", while Table 1 gives Hopper G = 20, HalfCheetah 40, and §5 says "between 20 and 40". |
| K1494 | S141-C07, S141-C16, S141-R079, S141-R078, S141-R095, S141-R098, S141-F10, S141-F12, S141-R093 | ambiguity | S141 reports no seeds, CIs or tests, selects k schedules on the reported benchmark, runs ablations on Hopper only, claims results "across the board" without data, and rests k > 0 on an empirically estimated slope. |
| K1495 | S142-F25, S142-F26, S142-D12 | contradiction | S142's formulas imply a positive impact is less favourable, while the text (and the exhibits) treat it as more favourable. |
| K1496 | S142-R086, S142-C44, S142-C45 | contradiction | S142 says the diversification multiplier is "not materially different", while values are 3.5X and 4.1X. |
| K1497 | S142-X04, S142-C40 | ambiguity | S142 calls 2010-2018 (9 years) the "current decade" under a same-length rule while N_T = 10. |
| K1498 | S142-R067, S142-F21, S142-F15, S142-R110, S142-F02, S142-F13, S142-F04, S142-F19, S142-R025, S142-C07 | ambiguity | S142 puts hats on α/β in one place and not another, fn16 says "full-sample" while σ_{Trend,T} is used, indexes i vs j, and does not say whether signals are averaged or strategies combined, or whether volatility scaling is applied before or after combining. |
| K1499 | S142-C04, S142-C16, S142-C05, S142-C07, S142-R009, S142-I02, S142-C26, S142-C38 | contradiction | S142 counts 12 currency pairs against 10 currencies ("EUR NOD"), dates the start 1877, 1880 and "late 1800s", and Table A1 covers 2003-2018 vs "2003 - Present". |
| K1500 | S142-R030, S142-C26, S142-R115, S142-R119, S142-F07, S142-R051 | undefined | S142 cites Jones (2002) without a reference, leaves k, N_decades, the rolling step, ε and M undefined, and does not say whether Exhibits 1-6 are net or gross. |
| K1501 | S142-C10, S142-C12, S142-F03, S142-F07, S142-F15, S142-R075, S142-R028 | ambiguity | Look-ahead: S142 does not state the signal/volatility/trade lag or whether 3-year windows include the current month, divides a year's Sharpe by the same year's realised volatility, uses full-sample regression weights and averages including 2010-2018, and gives no out-of-sample decomposition. |
| K1502 | S142-R083, S142-R098, S126-C004 | ambiguity | S142 assumes trend efficacy is unchanged and does not engage S126's finding that TSMOM returns come from volatility scaling and static bets. |
| K1503 | S143-F04, S143-F15, S143-F16 | contradiction | S143 eq.(4) writes the changepoint prior with hazard H(r_{t−1}+1), while Algorithm 1 steps 4 and 5 use H(r_{t−1}). |
| K1504 | S143-R15, S143-F03, S143-F14, S143-F19, S143-F22 | ambiguity | Look-ahead: S143 §2 writes the predictive distribution as P(x_{t} \| r_{t−1}, x_{1:t}), conditioning on x_{t} itself, and eq.(3) conditions on x_{t}^{(r)}, while Algorithm 1 evaluates P(x_{t} \| ν_{t}^{(r)}, χ_{t}^{(r)}) before step 8 adds u(x_{t}); eq.(13) sums over t′ ∈ r_{t} without saying whether t is included. |
| K1505 | S143-F06, S143-C03, S143-C05, S143-C08 | contradiction | S143 §2.1 calls λ the timescale of the geometric gap distribution with constant hazard H(τ) = 1/λ, while §3 calls λ_{gap} (250, 250, 1000) the "rate" of the exponential gap prior. |
| K1506 | S143-C03, S143-C05, S143-C08, S143-C06 | undefined | S143 sets λ_{gap} = 250 (well-log), 250 (Dow Jones) and 1000 (coal) with no stated selection procedure and no train/test split, and the three Dow Jones events are marked on the plot after the fact. |
| K1507 | S143-F07, S143-F09, S143-F11, S143-F13, S143-F19 | undefined | S143 does not define Z beyond "an appropriate normalizing constant", h(x), U(x), h̃, Ã, S̃(r), ν_{prior} or χ_{prior}, and prints the sufficient statistic as capital U in eqs.(8)-(9) and lowercase u in Algorithm 1. |
| K1508 | S143-X01, S143-R25, S111-F12, S111-C038 | undefined | S143 outputs the run-length distribution P(r_{t} \| x_{1:t}) and the predictive distribution and gives no rule or threshold for declaring a changepoint; S111 instead outputs a changepoint severity ν_{t}^{(i)} ∈ (0, 1) and shades regimes at ν ≥ 0.9995 or ν ≥ 0.995. |
| K1509 | S111-R12, S111-D49, S143-R08, S111-X02, S111-F11, S143-F03 | ambiguity | S111 says Bayesian online changepoint detection was "First introduced by [25]" (Adams and MacKay, S143), while S143 cites earlier exceptions [16, 20]; S111's own CPD uses a GP changepoint kernel over a prespecified lookback window assumed to contain a single changepoint, not the S143 run-length recursion. |
| K1510 | S145-R30, S145-F03, S145-D10, S145-R59 | ambiguity | Look-ahead: S145 normalises the mood series to z-scores over a centred window [t−k, t+k] that includes days after t, with k not stated, and scales SOFNN inputs to [0,1] over an unstated sample. |
| K1511 | S145-R20, S145-I01, S145-X06, S24-C013, S24-R008 | undefined | S145 groups tweets by submission date with GMT+0 timestamps and states no cutoff against the DJIA close and no treatment of weekend and holiday tweets (the DJIA series has no weekend values and is not filled), whereas S24 classifies news by a 9 a.m. cutoff and enters at the next open. |
| K1512 | S145-C16, S145-C27, S145-R47, S145-R63, S145-C30, S145-R67, S145-R69, S145-C33 | ambiguity | S145 chooses Calm and the lag n = 3 from Granger tests over February 28 to November 3, 2008, inside the SOFNN training period February 28 to November 28, 2008, reports the best input set by test-set accuracy, and tests on 15 trading days (December 1-19, 2008) chosen for their stability. |
| K1513 | S145-C01, S145-R70, S145-C33, S145-C32, S145-R67 | contradiction | S145 states a direction accuracy of 87.6% in the Abstract and §II.E ¶12, while Table III and §II.E ¶11 give 86.7% (13 of 15 trials). |
| K1514 | S145-R47, S145-C25, S145-R76 | contradiction | S145 says Calm Granger-causes the DJIA for lags 2 to 6 days at p < 0.05, while Table II prints 0.065 at 6 days and the conclusion says shifts occur 3 to 4 days later. |
| K1515 | S145-C05, S145-C16, S145-C18, S145-C30 | contradiction | S145's Figure 1 caption gives the Granger period as August to December 2008, the text gives February 28 to November 3, 2008, a footnote calls the series 64 days, and the SOFNN training period is February 28 to November 28, 2008. |
| K1516 | S145-R65, S145-C32 | contradiction | S145 says it investigates "seven permutations" of SOFNN inputs, while Table III reports eight input sets. |
| K1517 | S145-C14 | contradiction | S145 Table I prints Happy with p = 1.30e-05 and two stars, below the legend's 0.001 threshold for three stars. |
| K1518 | S148-F005, S148-F006, S148-C01, S148-C03, S148-C08, S148-C10, S148-C13, S148-R76, S148-R77 | ambiguity | Look-ahead: S148 estimates the OU parameters and picks β* as the best of the B/A grid 0.001, 0.002, ..., 1 by the same average log-likelihood on August 2011 to May 2012 (n = 200), uses those estimates for its optimal thresholds and simulated paths, and reports no out-of-sample test or re-estimation schedule. |
| K1519 | S148-C09, S148-R39, S148-X02, S148-X04 | undefined | S148 sets the example stop-loss L "2 standard deviations below the long-run mean θ" without saying which standard deviation, and models transaction costs as constants c, ĉ ∈ ℝ per trade with no units, not as a proportion of value. |
| K1520 | S148-R22, S86-R50, S86-C05, S86-R26 | contradiction | S148 says Gatev et al. (2006) set entry/exit levels at ±1 standard deviation from the long-run mean, while S86 (Gatev, Goetzmann and Rouwenhorst) opens positions when prices diverge by two historical standard deviations. |
| K1521 | S148-F001, S148-F005, S148-X02, S113-F21, S113-F42, S113-C067, S113-C004 | ambiguity | S148 and S113 write the OU process with different symbols (S148: µ = speed, θ = long-run mean; S113: κ = speed, m = mean), estimate it differently (exact OU likelihood vs AR(1) on 60-day cumulative residuals), and set entries differently (optimal-stopping thresholds with a constant cost c vs a fixed s-score cutoff 1.25 with 5 bp per trade). |
| K1522 | S148-F068, S148-R66, S148-F094, S148-R90, S148-F106 | ambiguity | S148's proofs print b^{*} without subscript L, H″(z) for H″(z_{L}), G(x)/G′(x) for G(L^{*})/G′(L^{*}), and a closed bracket [ψ̂(b^{*}_{L}) that Lemma 5.4 prints differently. |
| K1523 | S148-F059, S148-F001 | contradiction | S148 Remark 4.7 sets µ = 0 in (2.1) to get a Brownian motion, while (2.1) requires µ > 0. |
| K1524 | S144-C011, S144-C012, S144-C114, S144-C115 | contradiction | S144 Table 1 gives Huck (2009) as S&P 100 1992-2006 and Huck (2010) as 1993-2006, while Table 6 gives Huck 2010 as 1992-2006 and Huck 2009 as 1993-2006. |
| K1525 | S144-C006, S144-C059 | contradiction | S144 gives the Caldeira and Moura (2013) sample as Brazil 2005-2010 in Table 1 and Brazil 2005-2012 in Table 3. |
| K1526 | S144-C009, S144-C100 | contradiction | S144 gives the Jurek and Yang (2007) sample as 1962-2004 in Table 1 and 1962-2006 in Table 5. |
| K1527 | S144-C023, S144-R069 | contradiction | S144 gives the Andrade et al. (2005) Taiwan sample as 1994-2002 in Table 2 and 1994-2004 in the text. |
| K1528 | S144-R038, S144-D094 | contradiction | S144 cites "Huck (2015) table 3, p. 606" while its reference entry for Huck (2015) gives "pages 1–18". |
| K1529 | S144-F05, S144-F06, S144-F07, S144-F20 | ambiguity | S144 eqs.(4) and (5) print both square-root factors with the same security (√V(R_it)√V(R_it), √V(P_it)√V(P_it)), eq.(6) replaces 2P_it P_jt by 2r(P_it, P_jt) inside the sum, and eq.(19) prints the noise as ω_t in the text and ω_k in the equation. |
| K1530 | S144-F02, S144-F07, S144-F24, S144-F27, S144-F28, S144-F39, S144-F21, S144-R025 | undefined | S144 does not define T in eqs.(1) and (6), κ, σ, W_t in eq.(22), E(.) and VAR(.) in eqs.(24)-(25), I_jt in eq.(34), or how to set Elliott et al.'s c, and does not say over which window or series GGR's "two historical standard deviations σ" is estimated. |
| K1531 | S144-R111, S144-R112, S144-R222, S144-X08, S144-R209, S144-X06 | ambiguity | Look-ahead: S144 reports that Vidyamurthy's threshold optimisation over the empirical distribution loses time ordering, that the copula method compares new returns with confidence levels from all formation-period returns, and that Huck did not remove survivorship bias (an unbiased system uses only stocks in the S&P 100 before the trading week). |
| K1532 | S144-R156, S144-R157, S144-R158, S144-R047, S144-R227, S144-R140, S144-C086, S144-X04, S144-R238 | ambiguity | S144 reports data snooping in reviewed studies (Galenko et al. lag and frequency sweeps, Do and Faff's 29 selection combinations, Avellaneda and Lee's threshold sweeps, top-20 pairs ranked by in-sample Sharpe) and estimates 61 false-positive cointegrated pairs out of 1225 at 5%, with multiple comparisons rarely controlled. |
| K1533 | S144-C001, S144-R068, S144-C003, S86-R01, S86-R03, S86-R10 | ambiguity | S144 describes Gatev et al. (2006) as CRSP 1962-2002 with excess returns "up to 11 percent", while S86 (the NBER version of the same study) covers 1962-1997 with "up to 12 percent". |
| K1534 | S144-R005, S86-R27, S86-R30 | contradiction | S144 says Gatev et al. test their algorithm "while rigorously controlling for data snooping bias", while S86 calls data-snooping "a serious concern" and says it has "explicitly 'snooped' the data". |
| K1535 | S144-C130, S113-R03, S113-R04 | ambiguity | S144 reports Avellaneda and Lee's Sharpe ratios of 1.44 (PCA) and 1.1 (ETF) for 1997-2007 without S113's qualifiers that these are after transaction costs and that performance degraded after 2002-2003. |
| K1536 | S146-X14, S146-D037, S146-F12, S146-F14, S146-F15, S146-C47, S146-D043, S146-D044, S146-F16, S146-F27 | ambiguity | Look-ahead: S146's benchmarks BCRP and Best Stock are hindsight strategies computed from the complete market sequence, and universality (average regret against BCRP tending to 0) and Follow-the-Leader are defined relative to BCRP. |
| K1537 | S146-X10, S146-X11, S146-X12, S146-R025, S146-R026, S146-R027, S146-X18 | ambiguity | S146's base model assumes no transaction costs, unlimited liquidity at closing prices and no market impact, while it calls Algorithm 1 "a general procedure to backtest any online portfolio selection algorithm" and calls transaction costs "the most important and unavoidable issue". |
| K1538 | S146-C42, S146-R294 | undefined | S146 cites average annual yields above 30% for pattern-matching strategies on NYSE 1962-2006 with no cost statement, and notes that published backtests choose blue-chip stocks. |
| K1539 | S146-D028, S146-C29 | contradiction | S146 defines the transaction cost factor c_{t−1} ∈ (0, 1), open at 1, and later gives the range (1−γ_s)/(1+γ_b) ≤ c_{t−1} ≤ 1. |
| K1540 | S146-R033, S146-F59 | ambiguity | S146 writes the cost factor as c(b_t, b_{t−1}, x_{t−1}) in §2.1 and as c(b_t, b, x_t) in the GV-type utility, whose summand is printed with x instead of x_i. |
| K1541 | S146-R156, S146-R165 | contradiction | S146 says a uniform portfolio is adopted when the similarity set is empty, and later allows either the uniform or the previous portfolio. |
| K1542 | S146-R179, S146-R189 | contradiction | S146 says pattern-matching portfolios are aggregated by exponential weighting, and later says all pattern-matching approaches used BAH to combine their experts. |
| K1543 | S146-C14, S146-R167, S146-F52 | contradiction | S146 Table I attributes the nonparametric histogram log-optimal strategy to Györfi et al. [2006], while §3.4.3 attributes B^{H} to Györfi and Schäfer [2003]. |
| K1544 | S146-C46, S146-F59 | contradiction | S146 Table III names the GV-type utility U_R, while §3.4.2 names it U_T. |
| K1545 | S146-F35 | ambiguity | S146's AA portfolio update takes the product over i = 1 to t − 1 of a factor written (b · x_t)^η. |
| K1546 | S146-F14, S146-F62 | contradiction | S146 calls the BCRP log-wealth argmax problem "convex", while §4.1 calls the same kind of expected-log objective "concave in b". |
| K1547 | S149-D11, S149-C06, S149-X03, S149-R28, S149-F059, S149-R27, S149-F118 | ambiguity | Look-ahead: S149 marks Alpha#42, #48, #53 and #54 as delay-0 (same-day close, and vwap in #42) traded "at or as close as possible to the close", calls only Alpha#101 delay-1, and does not state the delay of the other alphas or the sampling time of close and vwap for delay-0. |
| K1548 | S149-R54, S149-F089 | ambiguity | S149 prints the rule "non-integer number of days d is converted to floor(d)" only on the ts_ operator line, while non-integer windows also appear in correlation, sum, delta and decay_linear (e.g. Alpha#72). |
| K1549 | S149-I07, S149-R55 | undefined | S149 uses IndClass in 18 alphas as a placeholder for GICS, BICS, NAICS, SIC etc., supplies no classification, and allows different classifications within one alpha. |
| K1550 | S149-D33, S149-D34 | contradiction | S149 defines min(x, d) = ts_min(x, d) and max(x, d) = ts_max(x, d) with a day count, while Alpha#71, 73, 76, 77, 82, 87, 88, 92 and 96 call min or max with two expressions. |
| K1551 | S149-D17, S149-D24, S149-D18, S149-D30, S149-D37 | undefined | S149 does not define "^" outside signedpower(x, a) = x^a (which as printed has no sign term), the range and ties of rank(x), the day-counting convention of ts_argmax, the stddev estimator or the base of log. |
| K1552 | S149-I03, S149-I06 | ambiguity | S149 defines adv{d} as average daily dollar volume, while volume has "standard definitions" (shares), and Alpha#7, 17, 21, 39, 43, 47 and 100 compare or divide volume with adv20 directly. |
| K1553 | S149-R56, S10-X01, S10-D014, S10-C003 | undefined | S149 reports alpha performance exclusive of costs and price impact, with no multiple-testing adjustment or out-of-sample test, while S10 says mined factors need out-of-sample validation or a multiple-testing framework and a t-ratio above 3.0. |
| K1554 | S150-C20, S150-I15, S150-I17, S150-C07 | undefined | S150 chooses the combination size from {10, 20, 50, 100} without stating on which split or which size per row, does not say on which split the Table 2 and Table 3 IC values are measured, and does not say what the 2019 validation set is used for. |
| K1555 | S150-F13, S150-C06, S150-C07, S150-C08, S150-C05, S150-C23, S150-C26, S150-I14 | ambiguity | Look-ahead: S150's target is the 20-day forward return Ref(close, −20)/close − 1 with no gap between the 2009-2018, 2019 and 2020-2021 splits, prices are forward-adjusted to the factors of 2023-01-15 (after the test period) while some mined alphas depend on the price level, and point-in-time CSI 300/500 membership is not stated. |
| K1556 | S150-R081, S150-C35, S150-I18 | undefined | S150's top-k/drop-n backtest (k = 50, n = 5) states no cost rate, execution price or return statistic, and Figure 5's caption says "net worth" while its axis says "Cumulative Return". |
| K1557 | S150-F10, S150-R042, S150-X02 | contradiction | S150 Algorithm 1 always removes the alpha with the smallest absolute weight, while §3.1 removes it only when the pool exceeds a threshold, whose value is not given. |
| K1558 | S150-F04, S150-F08, S150-F09, S150-R033, S150-F06 | ambiguity | S150 defines the optimal combination as argmax of mean IC (eq.(3)) but trains it by minimising MSE (eqs.(6)-(7)), and says alpha values are normalised by "average and standard deviation" while eq.(4) scales to mean 0 and unit length. |
| K1559 | S150-R020, S150-F01 | contradiction | S150 expands IC as "mutual information coefficient" in §1 and defines it as Pearson's correlation coefficient in eq.(1). |
| K1560 | S150-C01, S150-C02, S150-C23, S150-C26, S150-C27, S150-C31 | contradiction | S150 Table 1 lists the token constants (−30 to 30) and time deltas (10d to 50d), while the Table 3 alphas use constants 100, 12, 10^{−4} and 0.05 that are not in the vocabulary. |
| K1561 | S147-R41, S147-F104, S147-F106, S147-F219, S147-X01 | undefined | S147 is the exercise-solutions book and defers the ERC existence result, the L2 program, the Jacobi algorithm and the long-short scaling result to TR-RPB page references that are not in this source. |
| K1562 | S147-C705, S147-R87, S147-R88, S147-R89 | undefined | S147's §3.8 fund tables and §3.10 backtests state no data source, estimation window, rebalancing frequency or costs. |
| K1563 | S147-F080, S85-D03, S32-F43 | contradiction | S147 prints VaR(α) = inf{ℓ : Pr{L ≥ ℓ} ≥ α}, while S85 defines β-VaR as the lowest amount α such that with probability β the loss does not exceed α, and S32 defines VaR_γ(X) := inf{m ∈ ℝ : P(X < −m) ≤ γ}. |
| K1564 | S147-C372, S147-X01, S147-R81, S147-F218, S147-R77, S147-F220 | ambiguity | S147 shows that long-short ERC portfolios are not unique (any y = αx is a solution unless RC_1 = c is imposed) and that risk-budgeting problems with duplicated assets or meta-bonds have infinitely many solutions, without fixing a selection rule. |
| K1565 | S147-F242, S147-C756 | undefined | S147 uses a dynamic risk-budget formula with parameters α, β, γ, δ but prints only its special cases α = β = γ = δ = 0 and α = β = γ = δ = 2. |
| K1566 | S147-F211, S147-F106 | ambiguity | S147 prints the credit covariance as Σ_{i,j} = ρ_{i,j}σ_i^𝔠σ_i^𝔠 (σ_i twice) and the Jacobi update left-hand side as x^{(k+1)} without the asset index i. |
| K1567 | S151-C04, S151-R54, S151-R58, S151-I04, S151-C10, S151-I12, S151-C24, S151-R72, S151-I14 | ambiguity | Look-ahead: S151 states no training-data cutoff for Llama3 70B, BGE-M3 or the GPT-4 judge and simulated user, gives no date range or split for the §5.1-5.3 data, plots S&P 500 weekly data for 2020-2023, and only the IQC 2024 result is stated to have been run in real time. |
| K1568 | S151-C01, S151-C17 | contradiction | S151's Abstract says "over 41000 teams", while §5.4 says "more than 41,000 participants". |
| K1569 | S151-C23, S151-R73, S151-I14 | undefined | S151 reports 81 "Qualified Alphas Generated" but not how many were tried, and claims "top 10 worldwide and top 3 regionally" while Table 2 prints no rank and names no region. |
| K1570 | S151-C03, S151-I06 | contradiction | S151 says it uses "19 basic operators", while Table 1 lists many more operator names (28 entries in the time-series row alone). |
| K1571 | S151-C09, S151-C11, S151-C27 | contradiction | S151 Table 4 uses 10 rounds of search enhancement, while §5.3, Figure 4 and the Figure 5 gp config use 20. |
| K1572 | S151-C25, S151-C27 | contradiction | S151 Figure 5 prints prob_crossover 0.4 in the user search directions and 0.6 in the gp config. |
| K1573 | S151-F04, S151-I21 | contradiction | S151 Figure 5 describes expressions as changes in the EMA of volume while the formulas use close. |
| K1574 | S151-F05, S151-F14, S151-F02, S151-F03, S151-F06, S151-I18 | ambiguity | S151 prints expressions with unbalanced parentheses and inconsistent arities (ts_rank with three arguments, cwise_mul with three, div with one) and uses operators not in Table 1 (ts_zscore, zscore, ts_rank_diff, rank). |
| K1575 | S151-D13, S151-C10 | undefined | S151 names the Information Coefficient without a formula, correlation type or return horizon, and Table 4 gives IC in percent without saying whether it is in-sample or out-of-sample. |
| K1576 | S151-F01, S149-F118, S149-R27 | contradiction | S151 cites Kakushadze (2016) for the alpha −(close−open)/((high−low)+0.001), while S149's Alpha#101 is (close − open)/((high − low) + .001) without the minus sign and is described as a delay-1 momentum alpha. |
| K1577 | S151-I17, S149-F018 | ambiguity | S151's memory entry "alpha001" is a negated price-volume correlation, while S149's Alpha#1 is a rank of Ts_ArgMax of SignedPower; the same name denotes different expressions. |
| K1578 | S155-R46, S155-F02, S119-F01, S119-F03, S119-F09 | ambiguity | S155 says that at N = 1 the DSR threshold collapses to the benchmark and DSR equals PSR, while its eq.(2) then contains Φ^{−1}(1 − 1/N) = Φ^{−1}(0) and the variance V of a single trial's Sharpe ratio, and S119 derives the same expected-maximum expression for N ≫ 1 independent trials. |
| K1579 | S155-R89, S119-F03, S119-F15 | ambiguity | S155 counts duplicated, heterogeneous candidates at face value as N in the DSR, while S119 defines N as the number of independent trials and estimates it as N̂ = ρ̂ + (1 − ρ̂)M from the average trial correlation. |
| K1580 | S155-F03, S124-F04, S124-F05 | ambiguity | S155 takes the logit λ = ln(ω/(1 − ω)) of the IS-best candidate's out-of-sample rank ω, while S124 takes it of the relative rank ω̄_{c} := r̄^{c}_{n*}/(N + 1) ∈ (0, 1). |
| K1581 | S155-I14, S155-C02, S155-F03 | contradiction | S155 Figure 3 says "16 CSCV splits", while §4.2 partitions the window into S = 16 blocks and forms (S choose S/2) block combinations. |
| K1582 | S155-F01, S155-F02, S155-I16, S155-I19, S155-R43 | ambiguity | S155 defines PSR and DSR on the per-observation Sharpe ratio, while Figures 4 and 5 and the evaluation bootstrap report annualized Sharpe ratios, and the annualisation factor is not printed. |
| K1583 | S155-C50, S155-F05, S10-C003, S10-X01 | ambiguity | S155 treats a Sharpe t-statistic of about 2 as certification "at conventional levels", while S10 says a newly discovered factor needs a t-ratio greater than 3.0 and that the usual t > 2.0 criterion makes no sense after extensive data mining. |
| K1584 | S155-I11, S155-C15, S155-R65, S155-D28, S65-R11 | ambiguity | Look-ahead: S155 runs gpt-4.1 and claude-sonnet-5 on design and evaluation windows within 2007-2025 with no stated training cutoffs and no gap between windows, and cites Li et al. (2025, FINSABER) as independent evidence, while S65 says FinSABER's two-decade backtests cover years the models have read about. |
| K1585 | S155-D52, S150-D01 | contradiction | S155 lists the AlphaGen authors as "Yu, S., Xue, H., Ao, X., Chen, F., He, Q., et al.", while S150's title block names Shuo Yu, Hongyan Xue, Xiang Ao, Feiyang Pan, Jia He and Dandan Tu. |
| K1586 | S155-D11, S124-D01 | contradiction | S155 cites "The probability of backtest overfitting" as 2014, Journal of Computational Finance 20, 39-69, while S124's cover sheet cites The Journal of Computational Finance, 20(4), 2017. |
| K1587 | S155-C16 | undefined | S155 charges square-root market impact against trailing 21-day dollar volume without printing the impact coefficient or formula. |
| K1588 | S152-I45, S152-I46, S152-R049, S152-R096, S152-C12, S152-C13, S152-C14, S152-C24 | ambiguity | Look-ahead: S152's low-level reflection prompt describes a Kline chart from past days to "next $$long_term_next_date_range$$ days" and asks for past and future price changes, and Figure 2 feeds prices for Day t + s, t + m and t + l; the source does not say whether these are withheld during the 2023-06-01 to 2024-01-01 test. |
| K1589 | S152-I18, S152-C24, S152-C19 | undefined | S152 names its models only as GPT-4 and GPT-4V, with no snapshot, version date or training cutoff, while training on 2022-06-01 to 2023-06-01 and testing on 2023-06-01 to 2024-01-01. |
| K1590 | S152-I35, S152-I36, S152-X12, S152-I28, S152-R045 | undefined | S152 separates "latest" (today's) from "past" (before today) market intelligence and checks cash against "the current Adj Close Price", but does not state the decision time, the news cutoff or the fill price, and its memory retrieval by vector similarity has no date filter, K or embedding model. |
| K1591 | S152-C01, S152-C02, S152-R061, S152-R065, S152-R078, S152-R079 | contradiction | S152 says FinAgent beats 12 baselines (Abstract, §1), compares with 4 rule-based plus 8 advanced methods in §5.3, with "9 baseline methods" in §6 and App.C, and with 4 rule-based plus 5 advanced methods in App.D. |
| K1592 | S152-C40, S152-C39, S152-C71 | contradiction | S152 gives the TSLA Sharpe improvement as 118% in §6, 93.27 in Table 4 and 92.3217 in Table 7, and Tables 4 and 7 give different improvements for other cells (e.g. AAPL ARR% 28.39 vs 35.8464). |
| K1593 | S152-R069, S152-D011, S152-X12, S152-C97 | contradiction | S152 says FinAgent took "a short position" on TSLA, while its action space is buy, sell or hold, SELL is not allowed without an existing position, and buying means all in and selling all out. |
| K1594 | S152-D133, S152-C01, S152-C19 | contradiction | S152 App.B lists five stocks, a foreign exchange pair and Ethereum, while the experiments use 6 datasets (five stocks and ETHUSD). |
| K1595 | S152-R073, S152-C24 | undefined | S152 §7.3 reports results "on the validation set", while the dataset split defines only training and test periods. |
| K1596 | S152-X13, S152-R111 | contradiction | S152's decision prompt allows only BUY, HOLD or SELL in one line and asks for "an exact BUY or SELL decision result" in the next. |
| K1597 | S152-C25, S152-C19 | ambiguity | S152 annualises ARR with 252 trading days for all assets including ETHUSD and prints one count of 398 trading days for all six assets, including ETHUSD. |
| K1598 | S152-D012, S152-X14 | undefined | S152's reward includes a commission fee but no commission rate or fee model is given, and the source reports that decisions vary with prompt changes and API randomness without reporting run-to-run variance. |
| K1599 | S154-C19, S154-C20, S154-C21, S154-C22, S154-C23, S154-C24, S154-C08, S154-I07 | contradiction | S154 says only commissions are explicitly modeled by all five systems and that 35 of 40 system × friction cells are unmodeled, while Figure 4 marks commission as modeled only for FinAgent (as does the Figure 3 caption) and prints 36 ✗ cells. |
| K1600 | S154-C47, S154-I03, S154-R65 | contradiction | S154 Table 4 says QuantAgent "Reports headline Sharpe 1.76–2.02 on HFT instruments", while the Figure 2 caption and App. A omit QuantAgent because it reports directional accuracy rather than daily-frequency Sharpe. |
| K1601 | S154-R65, S154-I07 | contradiction | S154's App. A heading says "Three LLM Trading Systems", while its text and the Figure 3 caption say four, and Figure 3 has a QuantAgent panel although the text says QuantAgent is omitted. |
| K1602 | S154-X02, S154-X11, S154-X12, S154-X13, S154-X14, S154-X15, S154-X16 | contradiction | S154's Abstract lists six tests including "numerical execution" and no dynamic-universe test, while Table 1's protocols P1-P6 include "Dynamic universe" and no numerical-execution protocol. |
| K1603 | S154-I05, S154-X21, S154-X22 | contradiction | S154 Table 2 says each row inherits the protocols of the row above, while row 2 (P1 + P2 + P5) omits P3, which row 1 requires. |
| K1604 | S154-R47, S154-C25, S154-X12 | contradiction | S154 says its reproduction harness covers P2 (dynamic universe), while the reproduction uses a fixed equal-weight five-ticker portfolio (TSLA/NVDA/KO/XOM/MSTR). |
| K1605 | S154-R47, S154-C25, S154-C09, S154-X11 | undefined | S154's reproduction of TradingAgents and QuantAgent (2025-01 to 2026-01) does not state the LLM backbones, versions, knowledge cutoffs or the commission, spread and impact rates, so whether it meets its own P1 post-cutoff requirement is not shown. |
| K1606 | S154-F01, S83-F11 | ambiguity | S154 writes temporary impact cost as κ·\|Δw_{t}\|^{β} with "β ≈ 1 under the standard Almgren and Chriss setup", while S83's temporary impact is linear in trading rate, h(n_k/τ) = ϵ sgn(n_k) + (η/τ) n_k, which makes the η cost term quadratic in trade size. |
| K1607 | S154-C09, S154-C25, S128-C15, S128-C02 | ambiguity | S128 reports TradingAgents Sharpe ratios of 8.21, 6.39 and 5.60 on AAPL, GOOGL and AMZN for January to March 2024, while S154's 2025-01 to 2026-01 reproduction on TSLA/NVDA/KO/XOM/MSTR gives portfolio Sharpe 0.43 gross and 0.22 net; windows, tickers and settings differ. |
| K1608 | S156-I07, S156-D117, S156-C11, S156-D126, S66-R60, S66-D50, S154-C47, S154-D34 | ambiguity | "QuantAgent" names two works: S156 uses "QuantAgent [69]" for Wang et al. 2024 and "QuantAgent-P [78]" for Xiong et al. 2025, while S66 and S154 call the Xiong et al. 2025 HFT system "QuantAgent". |
| K1609 | S156-I08, S156-D087, S156-R091 | contradiction | S156 Figure 1 labels reference [39] "FactFin", while the reference list, §4 and Table 2 name it "Profit Mirage". |
| K1610 | S156-I10, S65-R12 | ambiguity | S156 files BlindTrade under portfolio optimization agents, while S65 cites BlindTrade for hiding tickers as a contamination control in evaluation. |
| K1611 | S156-C15, S128-R72, S128-R75 | undefined | S156 codes TradingAgents' adaptation as "Reflection", while S128 mentions a "reflective agent" without defining it. |
| K1612 | S156-C21, S156-R115 | contradiction | S156 §5 says all 20 systems in Table 1 treat signal discovery as core, while §7 calls it "nearly universal". |
| K1613 | S156-I40 | undefined | S156 lists metrics such as CRbnh and WR in Table 2 without definitions, horizons, annualisation or cost assumptions. |
| K1614 | S153-C14, S153-X09, S153-R92, S153-C10, S153-C12, S153-R91, S153-X14, S153-X08 | ambiguity | Look-ahead: S153 states no training cutoff for GPT 5.3 Codex, Claude Opus 4.6 or Gemini 3.1 Pro yet asserts the 2026-03-02 to 2026-06-12 live window falls "strictly outside" every cutoff; its 2024-01-02 to 2026-02-27 backtest may overlap pretraining, and anonymisation covers stock identifiers only. |
| K1615 | S153-R16, S153-F04, S153-I12, S153-I03, S153-F34 | undefined | S153's Validate loop runs over t = 1 to T − h without stating which dates or split it covers, the CallBacktestTool window is not stated, the Figure 1 "Temporal Filter" (past-only visibility) appears in no algorithm, and the eq.(23) volatility proxy uses 5th and 95th percentiles from the full sample. |
| K1616 | S153-R18, S153-C08, S153-C16, S153-C05, S153-C09 | ambiguity | S153 does not report how many candidate factors the LLM generated, keeps the best of up to N = 3 backtests per Trader cycle, averages headline metrics over the interquartile trials of 10, and gives screening thresholds (\|η − 0.5\| > 0.1, κ > 0.9, τ < 0.4) and the feasible region (r > 8%, SR > 0.6, MDD > −8%) without a selection procedure. |
| K1617 | S153-C56, S153-C57, S153-C58, S153-I10, S153-R31 | contradiction | S153 App. B.3 fixes β = 0.8 and γ per market (1 for CSI 300, 0.5 for S&P 500), while Algorithm 3 samples θ_n from Θ = {β, γ, N_long, N_short} conditioned on the market regime. |
| K1618 | S153-C09, S153-C28, S153-C33, S153-C38 | ambiguity | S153's Trader feasible region requires MDD > −8%, while Table 2 reports AlphaCrafter MDDs from −8.48% to −9.27% on CSI 300 backtesting and down to −9.53% in live trading. |
| K1619 | S153-F08, S153-F27, S153-C05 | contradiction | S153 defines the hit ratio in Algorithm 1 as the share of RankIC_h^{(t)} > 0 over T − h days and in eq.(14) as the share of an undefined ψ_t > 0 over T periods, and the acceptance rule \|η − 0.5\| > 0.1 is two-sided. |
| K1620 | S153-R03, S153-R11, S153-R62, S153-C27, S153-C28, S153-C32, S153-C33 | contradiction | S153 says AlphaCrafter "consistently achieves superior risk-adjusted returns", while Table 2 shows AlphaAgent ahead in some cells (e.g. GPT 5.3 Codex S&P 500 backtest SR 1.3123 vs 1.2531; Claude Opus 4.6 CSI 300 live AR 11.22 vs 10.70). |
| K1621 | S153-R42, S153-C39 | contradiction | S153 says AlphaCrafter has the smallest cross-trial variance, while Figure 2's GPT 5.3 Codex labels give RD-Agent a narrower range (13.8 to 5.7) than AlphaCrafter (16.9 to 8.6). |
| K1622 | S153-X13, S153-C53, S153-C55 | undefined | S153 assumes "symmetric, zero-mean slippage" while its simulators specify only proportional costs of 2 bp (CSI 300) and 1 bp (S&P 500) per trade, with no slippage size. |
| K1623 | S153-R29, S153-X11, S153-C56 | contradiction | S153 describes the reference strategy π_ref as a top-K long-short portfolio, while the CSI 300 simulator is long-only (γ = 1). |
| K1624 | S153-F21, S153-C51 | undefined | S153's Sharpe eq.(6) does not define r̄ or how the annual risk-free rates (1.25%, 3.81%) are converted to the daily r_f. |
| K1625 | S157-X01, S157-C005, S157-X06, S157-I13, S65-R49 | ambiguity | Look-ahead: S157 calls 2024 a "sealed" out-of-sample year and never returns its data to the agent, but runs nine 2026-era models with no stated training cutoffs or contamination check, while S65 scores periods that a model may have read about apart from post-cutoff periods. |
| K1626 | S157-X12, S157-R085, S155-X20, S119-F03 | ambiguity | S157 lets each run evaluate up to five candidates on the research period and applies no multiple-testing deflation to the committed strategy, while S155 and S119 deflate the Sharpe ratio by the true number of trials. |
| K1627 | S157-D05, S157-C093, S157-R038, S157-F14 | undefined | S157 does not publish the method of Kepler-1 (the proprietary leaderboard strategy) or the combination rule of S_out, which carries weight 0.7 in S = 0.3 S_in + 0.7 S_out. |
| K1628 | S157-R004, S157-R025, S157-C011, S157-C096, S157-C023 | contradiction | S157's Abstract and §1 say no model beats the equal-weight market in 2024, while §3.2, §5 and Table 2 report GPT-6 Sol at medium effort at 18.4% ARR against the 17.1% market. |
| K1629 | S157-C011, S157-C030 | contradiction | S157 says thirteen of 38 configurations earn positive ARR, while Table 2 prints twelve positive values and one 0.0 (GPT-5.6 Terra, high). |
| K1630 | S157-C055, S157-R063 | contradiction | S157 Figure 3 gives GPT-6 Astra 56 invested days, while the Figure 6 caption says 61. |
| K1631 | S157-I08, S157-D09, S157-F03, S157-D10 | ambiguity | S157 Figure 2 lists "ICIR", while §2.4 defines an annualised information ratio A = mean/std of daily RankIC × √N_ann with N_ann not given, and defines daily RankIC against "next-period" returns. |
| K1632 | S157-I07, S157-C006, S157-C102 | contradiction | S157 Figure 2 shows a "Portfolio optimizer" box in the evaluator, while §2.4 and Table 4 build an equal-weight top-75 long portfolio. |
| K1633 | S157-F04, S157-F10 | contradiction | S157 says each metric is mapped to (0, 1), while s_TO = 1/(1 + Turnover) equals 1 at zero turnover. |
| K1634 | S157-C095, S157-C020 | contradiction | S157 compares Kepler-1's Sharpe 2.98 with "1.89 for the best model", while the highest-scoring model, GPT-6 Astra at xhigh, has Sharpe 0.86 and 1.89 belongs to GPT-6 Sol at xhigh. |
| K1635 | S157-R082 | undefined | S157 names KTD-Fin with no citation or reference entry. |
| K1636 | S161-R033, S161-R034, S161-R122, S161-R123 | ambiguity | S161 says the CRB database "mostly contains" contracts that survived or existed for extended periods and that the direction of the survivorship bias is unclear, while App. 1 says the CRB covers all futures in existence today and omits discontinued contracts, and argues this survivor bias differs from that in stocks and funds. |
| K1637 | S161-R124, S161-R035, S161-C052, S161-X04 | ambiguity | Look-ahead: S161 sets the expiration date of contracts expiring before 2005 to the last date with a price, picks one exchange per commodity by liquidity without dating the choice, rescales all Live Hogs prices by 0.74 from the 1996 contract specification, and dates business cycles after the fact. |
| K1638 | S161-C001, S161-R117 | contradiction | S161's Abstract ends the sample in March 2004, while §12, the tables and figures end it in December 2004. |
| K1639 | S161-F01, S161-F10 | contradiction | S161 §2 says collateral interest is "calculated daily", while App. 1 marks to market and earns interest on a monthly basis from 30-day T-bill returns. |
| K1640 | S161-R129, S161-C053, S161-C061 | contradiction | S161 App. 1 says the first seven commodity futures entered the index on 07/01/59, while the introduction-date table lists nine commodities with inclusion date 07/01/59. |
| K1641 | S161-R057, S161-C007, S161-C010 | contradiction | S161 gives average inflation as 4.15% in the text and 4.14 (arithmetic) and 4.13 (geometric) in Table 1. |
| K1642 | S161-C027, S161-I13 | contradiction | S161 §6 gives the average commodity futures return in the worst 1% of equity months as 2.36%, while Figure 5 prints 2.38%. |
| K1643 | S161-C020, S161-C089 | contradiction | S161 gives the commodity futures index kurtosis as 4.53 in Table 3 and 4.54 in App. 3, and does not say whether it is raw or excess. |
| K1644 | S161-C065, S161-C130 | contradiction | S161 gives the Live Cattle start as 11/30/64 in App. 1 and 12/31/64 in App. 4. |
| K1645 | S161-F17, S161-F18 | undefined | S161 does not define r in the no-arbitrage bound F_{t,T} ≤ e^{r(T−t)}[S_t + w]. |
| K1646 | S161-R036, S161-R127, S161-R128, S5-R18, S131-I01 | ambiguity | The futures roll rule differs: S161 holds the nearest contract not expiring in the current month and rolls on the last business day of the month before expiration, S5 holds the nearest contract with delivery at least two months away, and S131 uses a liquid contract, "typically the nearest or next nearest-to-delivery". |
| K1647 | S161-F10, S5-X01, S20-X12 | undefined | S161 computes collateralised index returns from futures price changes plus T-bill interest without stating any roll or transaction cost, and S5 and S20 also report performance gross of roll costs. |
| K1648 | S161-R101, S161-C045, S127-R018 | ambiguity | S161 says the basis "is therefore not a source of return in itself", while its high-minus-low basis portfolio earns 10.04% a year and S127 decomposes futures returns into spot changes and a roll yield from the shape of the curve. |
| K1649 | S161-F10, S132-R24 | ambiguity | S161 measures fully collateralised returns including T-bill interest, while S132 computes Sharpe ratios on P&L without interest and subtracts no risk-free rate. |
| K1650 | S160-F01, S160-F09, S160-F10, S160-F11, S160-F12, S160-F18, S160-R71 | ambiguity | Look-ahead: S160 does not state which price at HH:MM is compared with the Noise Area boundaries or at which price the trade fills (its slippage study measures against the Open of minute HH:MM), whether VWAP_{t,HH:MM} includes the HH:MM bar, what return ret_{t−i} in σ_{SPY,t} is, or the time zone. |
| K1651 | S160-C003, S160-C054, S160-C084, S160-C135, S160-C136, S160-C167, S160-C168 | ambiguity | S160 fixes the 14-day lookback and volatility multiplier 1 and sweeps alternatives on the same full sample with no hold-out; the only post-sample returns are the FAQ months May 2024 to January 2025, and the not-over-fitted argument rests on in-sample sweeps. |
| K1652 | S160-C084, S160-C025 | contradiction | S160's FAQ Q6 row for the 14-day lookback gives total return 2,108%, IRR 19.9%, Sharpe 1.35 and MDD 23%, while Table 3 gives 1,985%, 19.6%, 1.33 and 25% for the same strategy. |
| K1653 | S160-C143, S160-C031, S160-C032 | contradiction | S160 FAQ Q22 counts 7,964 trades for the VWAP + Current Band version, while Table 4 gives 7,668. |
| K1654 | S160-C045, S160-C048, S160-C049, S160-C043 | contradiction | S160 names Wednesday to Friday as the significant days, while Table 6 bolds Tuesday (t = 2.00) and leaves Monday (t = 1.84) unbolded although both lie outside ±1.65. |
| K1655 | S160-C007, S160-C058 | ambiguity | S160 states a commission of $0.0035 per share in the setup and captions, while §4.6 says about 20% of days used lower commission tiers. |
| K1656 | S160-C102, S160-C103, S160-C105, S160-C128 | ambiguity | S160 FAQ Q13 prints total returns that do not match the printed CAGR compounded over January 2007 to September 2024 (e.g. 1,102% with CAGR 4.2%; 140% with CAGR 7.0%), and the instruments' start dates are not given. |
| K1657 | S160-F11, S160-F12, S160-F13, S160-X09, S127-C008, S5-F05 | ambiguity | S160 targets 2% daily volatility using an equal-weight 14-day sample standard deviation with a leverage cap of 4, while S127 sizes each instrument at 40%/σ_{t−1} annualised and S5 scales the portfolio to a 10% annualised ex ante target. |
| K1658 | S160-R18, S127-R001, S127-R004 | contradiction | S160 attributes to Moskowitz et al. the finding that time-series momentum "is more pronounced at shorter horizons", while S127 (Moskowitz, Ooi and Pedersen) reports that the past 12-month return predicts returns, with persistence for 1 to 12 months before partial reversal. |
| K1659 | S160-C007, S160-C008, S160-C059, S160-C060, S160-R72, S129-R009, S129-C003 | ambiguity | S160 models costs as a flat $0.0035 per-share commission plus $0.001 per-share slippage measured on about $100,000 orders, while S129 finds price impact, which grows with trade size, dominates the full cost of trading. |
| K1660 | S160-C033, S20-R08 | ambiguity | S160 reports the intraday momentum Sharpe ratio rising with the VIX (about 1.50 above 6, 3.50 above 40), while S20 finds that volatility has no significant relationship with risk-adjusted trend-following performance. |
| K1661 | S158-X03, S158-I01, S158-R027, S9-X58 | ambiguity | Look-ahead: S158 assumes the schedule of FOMC meetings was known in advance, citing calendars on the Board's website and earlier press information sheets, and classifies meetings as scheduled by whether the Greenbook had been prepared, an archival record; S9 notes that event awareness such as going risk-off before FOMC is a second leakage surface. |
| K1662 | S158-C010, S158-X07 | contradiction | S158 says "no announcement was ever made before 2:10 pm", while it also records the March 26, 1996 statement released in the morning (excluded), and Table B.1 prints earlier times for excluded meetings. |
| K1663 | S158-D13, S158-C008, S158-X08 | ambiguity | S158's 2pm-to-2pm pre-FOMC window ends before announcements only through March 2011; from April 2011 releases on press-conference days came between 12:30 pm and 2:00 pm, inside that window. |
| K1664 | S158-C002, S158-C104, S158-I13 | ambiguity | S158 gives announcement and data-release times in "Eastern Time"/"ET" but labels Figure 3 in "EST", with no daylight-saving rule. |
| K1665 | S158-I27, S158-R107, S158-C169 | contradiction | S158 §5 reads the bracketed values in Table 12 as t-statistics, while the Table 12 caption says "Robust standard errors shown in brackets" and applies the 2pm-to-2pm dependent variable to samples starting before 1994. |
| K1666 | S158-R053, S158-C090 | ambiguity | S158's data-snooping reality check draws the largest absolute t-statistic among only ten announcement dummies (FOMC and nine other news releases). |
| K1667 | S158-X13 | contradiction | S158 fn.14 excludes "four days" with discount rate decisions and then reports the average return "on those five days". |
| K1668 | S158-C065, S158-C154, S158-C066, S158-C206 | contradiction | S158 gives the 1980-2011 average pre-FOMC excess return as 36 bp in §3.2, 37 bp in §4.2, 0.355 in Table 4 and .366 in Table B.2. |
| K1669 | S158-C183, S158-C186, S158-C090, S158-C187 | contradiction | S158 says the bootstrap probability of a mean above 48.8 bp is zero while Figure A.1 prints a p-value of 1e−05, and says the snooping probability is below 0.02% while Figure A.2 prints "p−value of max(abs(t−stat)) > 4.86: 1". |
| K1670 | S158-D18, S158-R041 | contradiction | S158 Table 2 defines column (3) as the ex-dividend log return from 2pm to 4pm, while §3.1 calls it the excess SPX return. |
| K1671 | S158-R040, S158-F02 | undefined | S158's pre-FOMC strategy (buy at 2 pm the day before, sell fifteen minutes before the announcement) annualises Sharpe as √8 × the per-meeting Sharpe and states no transaction costs or traded instrument. |
| K1672 | S162-R047, S162-R056 | ambiguity | Look-ahead: S162 §1.1 sorts currencies at the end of period t on forward discounts "observed at the end of period t", while the Table 1 notes sort at time t on the forward discount "at the end of period t − 1". |
| K1673 | S162-R066, S162-I10 | ambiguity | Look-ahead: S162's first-step Fama-MacBeth and GMM betas are estimated over the full sample period, with no other window stated, and Figure 2 plots full-sample OLS betas × mean factor. |
| K1674 | S162-R146, S162-C158 | contradiction | S162 fn9 says the crisis-window numbers must be multiplied by 12 to annualise, while §4.2 converts 30 basis points "over 6 months" into 60 basis points per annum. |
| K1675 | S162-C107, S162-C109 | contradiction | S162 §4.1 says portfolio forward discounts explain between 1.8 and 6.4 percent of monthly excess-return variation, and later that the one-month R² varies between 1.61 and 5.98 percent. |
| K1676 | S162-C108 | contradiction | S162's text gives the portfolio-4 slope κ_f as 357 basis points, while Table 7 prints 3.47. |
| K1677 | S162-C089 | contradiction | S162's text says post-formation betas vary from −.31 to .38, while Table 6 prints −0.31 to 0.28 (Panel I) and ends at 0.30 (Panel II). |
| K1678 | S162-C159 | contradiction | S162's text gives the 1998 market beta of HML_FX as 1.14, while Table 11 prints 1.11 for HML_FX and 1.14 for portfolio 6. |
| K1679 | S162-C017 | contradiction | S162's text gives the developed-country long-short Sharpe ratio as 0.39, while Table 1 Panel II prints 0.40. |
| K1680 | S162-C169, S162-C170, S162-C171 | contradiction | S162's §5.1 text gives the simulated real-rate autocorrelation as 0.7, the conditional maximum Sharpe ratio as mean 0.32 (sd 0.04) and loadings "within 40 percent" of the home loading, while Table 12 prints .66, a mean SDF volatility of .35 and δ^i on [0.5δ, 1.5δ]. |
| K1681 | S162-C192, S162-R153 | contradiction | S162 §5.2 builds simulated portfolios "in the same way as for the actual data" (one-month forward discount), while the Table 13 notes sort on the one-year forward discount. |
| K1682 | S162-I21 | contradiction | S162's Figure 4 caption covers July 2007 to March 2008, while its plot title says July 2007 to October 2008. |
| K1683 | S162-F41, S162-I22 | contradiction | S162 §4.2 computes the correlation spread over the previous 12 months [τ − 12, τ], while the Figure 5 caption writes the window as [τ − 253, τ]. |
| K1684 | S162-C075 | ambiguity | S162's carry principal-component weights w^c for portfolios 1-6 sum to −0.104 as printed. |
| K1685 | S162-F21, S162-F24, S162-R100, S162-F29 | ambiguity | S162 prints λ, γ, τ without superscript i in fn4, prints the beta prefactor as δ^i where the preceding display uses √δ^i, and describes interest rates as decreasing "when global risk decreases" although under its Condition 0 < τ < (1/2)δ^i the z^w_t coefficient (τ − (1/2)δ^i) is negative. |
| K1686 | S163-X09, S163-X10, S163-X08 | ambiguity | Look-ahead: S163 lags accounting data "to the end of June of the following year" without tying it to fiscal year end, elsewhere describes the data as "lagged at least six months from fiscal year end", and lags market equity six months without stating from which date. |
| K1687 | S163-X05, S163-I01 | contradiction | S163 says the annual data cover 1962 to 2009, while the Table 1 caption says 1963 to 2009. |
| K1688 | S163-C169, S163-C168 | contradiction | S163's text gives the gross-margin H-L three-factor alpha as 0.42 [4.77], while Table 13 Panel B prints 0.38 [4.38]. |
| K1689 | S163-C205, S163-C214 | contradiction | S163's text gives the momentum strategy's UMD* loading as 2.30, while Table 16 Panel D prints 2.26 [45.9]. |
| K1690 | S163-C173, S163-C183 | contradiction | S163 §6 states the industry-adjusted PMU return "per year", while other §6 returns are per month and Table 14 Panel C prints 0.26 [4.13] per month. |
| K1691 | S163-R091, S163-I18 | contradiction | S163 §7.2 rebalances all earnings strategies annually except SUE (monthly) and excludes financials from asset turnover, gross margin, the conditional value and profitability strategies and SUE, while the Table 17 caption also rebalances earnings-to-price monthly and names only asset turnover and gross margin as excluding financials. |
| K1692 | S163-R059 | contradiction | S163 fn7 lists Intel among both the highest and the lowest combined profitability and value ranks. |
| K1693 | S163-I04 | contradiction | S163 Table 4's Panel B title says "market-to-book" while the caption says "book-to-market". |
| K1694 | S163-I20 | ambiguity | S163's figures end in December 2008 while its §7 tables end in June 2009. |
| K1695 | S163-D15, S163-C138 | ambiguity | S163 uses two PMU factors: the Table 14 PMU includes financial firms, while the Table 11 PMU excludes them. |
| K1696 | S163-D17, S166-R17, S166-I28 | ambiguity | "Fama-French five-factor model" names different models: S163 uses it for MKT, SMB, UMD, HML\|GP and PMU\|BM, while S166 uses the Fama and French (2015) five-factor model. |
| K1697 | S163-X08, S134-X02 | ambiguity | S163 lags market equity six months in book-to-market, while S134 lags book values six months and uses the most recent market values. |
| K1698 | S163-C043, S163-C058, S10-C003 | ambiguity | S163 presents the gross-profitability H-L excess return (t = 2.63) and the large-stock profitability spread (t = 2.05) as evidence of a premium, below S10's t > 3.0 hurdle for new factors. |
| K1699 | S164-D14, S164-I08, S164-F25, S164-C56, S164-X08, S164-I05, S164-F19 | ambiguity | Look-ahead: S164 estimates the GARCH σ_M and ARMA σ_M(RV) models over the full 1998-2010 sample, computes κ from full-sample averages and evaluates Figure 4 at full-sample VIX percentiles; its only out-of-sample check is Figure 2 (regressions estimated to June 2007) without a test, and the window of the market-hedge regression eq.(18) is not stated. |
| K1700 | S164-D16, S164-I09 | contradiction | S164 §3.3 measures idiosyncratic volatility as the cross-sectional standard deviation "during the prior month", while the Table 5 caption measures predictors "at the end of day t − 5". |
| K1701 | S164-C56, S164-I10 | contradiction | S164's text pairs the 5th VIX percentile with circles and the 95th with crosses, while the Figure 4 legend pairs "Low VIX" with crosses and "High VIX" with circles. |
| K1702 | S164-I05 | contradiction | S164 Figure 2's caption says the left-hand panels are in-sample, while left-hand panel (e) is titled "out−of−sample fit". |
| K1703 | S164-C45, S164-C82 | ambiguity | S164 Table 4 prints standard errors equal to the coefficients in columns (1), (5) and (9), and Table A.5 alone prints Adj. R² in parentheses. |
| K1704 | S164-I14, S164-F41, S164-F14 | contradiction | S164's Table A.3 caption writes the autocovariance weights as w_it = −(1/N)(R_{it−1} − R_{mt−1}) × 100, while eq.(13) and App. C omit the factor 100. |
| K1705 | S164-R60, S164-I08, S164-I09, S164-F19 | undefined | S164 says hedged returns are the focus of the empirical work but does not state for Tables 2-5 whether the dependent variable is the raw or hedged reversal return, and does not define sgn or ε_t in eq.(18). |
| K1706 | S164-R20, S164-R64, S164-R62, S164-C08 | undefined | S164 reports reversal profits before trading costs with no net-of-cost figure, while noting that transaction-price returns (0.30% per day) are about twice quote-midpoint returns (0.18%). |
| K1707 | S164-D04, S164-D54, S144-R006, S144-D108 | contradiction | S164 cites "Lehman (1990)" while S144 cites the same paper as Lehmann (1990), "Fads, martingales, and market efficiency". |
| K1708 | S159-F329, S159-D0110, S159-F330, S159-C025, S159-F378 | ambiguity | Look-ahead: S159 compares the current price P at t = 0 with moving averages over t = 1..T and sets stop-losses against P without stating when within the day P is observed or the trade executes, and in §4.1.1 P is "the price at the time of the transaction". |
| K1709 | S159-D0275, S159-X038, S159-X039, S159-R318, S159-R319 | ambiguity | S159 allows "borderline in-sample" delay-0 backtests (positions set some time after the open on the close-to-open return) while forbidding backtests that use today's close to trade at today's open, and its code builds open1 with close[, 1] as the first column. |
| K1710 | S159-F501, S159-F509, S127-C008 | ambiguity | S159 sizes time-series momentum as w_i = γ η_i/σ_i with σ_i over "the period T or some other period" and γ set by normalisation, while S127 sizes each instrument at 40%/σ_{t−1} with an ex ante annualised volatility estimate. |
| K1711 | S159-F290, S159-R115, S144-R025, S113-C067, S148-R76 | ambiguity | Pairs trading entry rules differ: S159 trades demeaned returns (long cheap, short rich) with no divergence threshold, S144 describes GGR opening at two historical standard deviations, S113 opens at s-score 1.25, and S148 uses optimal-stopping levels. |
| K1712 | S159-C066, S127-C004 | ambiguity | S159's backtest code annualises with 252 days, while S127 scales variance to annual with 261. |
| K1713 | S159-D0174, S159-C042, S159-R212, S159-F551, S159-C057, S159-R287 | ambiguity | S159 gives two volatility-targeting variants: w = σ*/σ with σ "usually" implied volatility, a leverage cap L and a rebalance threshold κ (§6.5), and HMD scaled by σ_target/σ̂ with σ_target 10-15% and σ̂ realised over the prior year (§15.3.1). |
| K1714 | S159-D0271, S159-R306, S158-D13, S158-R040, S158-R041 | ambiguity | S159's announcement strategy buys stocks on FOMC announcement days and holds risk-free assets otherwise, while S158 locates the drift in the 2pm-to-2pm window before the announcement and finds returns at or after the announcement average zero. |
| K1715 | S166-C006, S166-C011, S166-F17, S166-D88, S166-D89, S166-D90, S166-R76, S166-I09, S166-R36 | ambiguity | Look-ahead: S166 includes every factor from July 1963 (January 1968 for liquidity) regardless of its publication date, uses μ and σ of unstated sample in eq.(11), defines crash and boom months by percentiles of UMD's full distribution and sentiment regimes by the sample median, and levers Figure 2's strategies to the full-sample volatility of the equal-weighted portfolio. |
| K1716 | S166-C001, S166-C002, S166-C034, S166-C035 | contradiction | S166 gives the average factor's return after losing and winning years as 1 and 53 bp in the Abstract, 2 and 52 bp in §1, and 1 and 52 bp in §3.1 and Table 2. |
| K1717 | S166-C008, S166-C017 | contradiction | S166's text says the U.S. betting-against-beta factor earns 10.0% a year, while Table 1 prints 10.1%. |
| K1718 | S166-C082, S166-I11 | contradiction | S166's text calls the time-series strategy's 4.9% premium "monthly", while Table 4 labels it "Annualized Premium (%)" (4.88). |
| K1719 | S166-R37, S166-C237 | contradiction | S166 refers to Panel A of Table 3 and panels of Table A6, while neither table has panels as printed. |
| K1720 | S166-R55 | contradiction | S166's Table 6 note says "all six individual stock momentum factors" and lists five, while §4.3 and the caption say five. |
| K1721 | S166-C072 | contradiction | S166 says SMB earns 27 bp per month "(see Table 2)", while Table 2 prints no unconditional mean and Table 1 gives U.S. Size 3.1% a year. |
| K1722 | S166-C144 | contradiction | S166's text says the UMD-HML correlation is 0.22 after a positive HML year in the U.S., while Table 7 prints 0.23. |
| K1723 | S166-F15, S166-F16 | ambiguity | S166 eq.(10) treats ρ^{f}_{auto} as an average of autocorrelations, while fn12 calls it "the summation of the autocorrelations from lags 1 to 12". |
| K1724 | S166-R33, S166-C063, S166-F07, S166-D08 | ambiguity | S166's time-series factor momentum takes long or short positions by the sign of the prior one-year return (on average long 11.0 and short 5.8 factors) without stating how the legs are scaled, while its decomposition eq.(5) weights each factor by its prior return w^{f}_{t} = r^{f}_{−t}. |
| K1725 | S166-R33, S166-D08, S127-C008 | ambiguity | S166 applies time-series momentum to long-short factors with unscaled sign positions, while S127 scales each instrument to 40% annualised volatility. |
| K1726 | S166-C034, S166-C035, S49-D50, S49-C105, S49-C106 | ambiguity | S166 reports in-sample predictability of factor returns from their prior-year returns (slope 0.52, t = 4.67), while S49 finds that factor momentum, following Ehsani and Linnainmaa, does not predict returns out of sample (R² −0.49% and −0.08%). |
| K1727 | S165-X04, S165-I25, S165-F08, S165-C018 | ambiguity | Look-ahead: S165 enters stocks "in the month after the public release" of a report without defining public release (EDGAR filing date, acceptance time or availability) or an after-close rule, and does not state the sample over which c_max in Sim_Simple and the 1st/99th percentile winsorisation are computed. |
| K1728 | S165-R40, S165-I08 | contradiction | S165 §III.A computes quintiles on "the prior month's distribution" of similarity scores, while the Table II and other captions use "the prior year's distribution". |
| K1729 | S165-X05, S165-C287 | contradiction | S165 says firms are held for 3 months "in all of our tests", while Table A-13 Panels B1 and B2 hold them for 9 months. |
| K1730 | S165-R35, S165-X03 | contradiction | S165 §II describes "quarter-on-quarter similarities", while §III.A compares each report with the prior-year report for the same calendar quarter. |
| K1731 | S165-D12, S165-D50, S165-D59 | contradiction | S165 defines SUE as Compustat-based seasonal-random-walk earnings surprise in §III.C and Table XI, and as actual EPS minus the average analyst forecast over the forecast standard deviation in Table IV and the variable list. |
| K1732 | S165-R48 | contradiction | S165's text defines the momentum control as Ret(−12, −2), from month t − 12 to t − 2, while the Table IV caption and variable list define it as Ret(−12, −1). |
| K1733 | S165-C009, S165-C029 | contradiction | S165's Introduction says the long-short portfolio earns 34-58 basis points per month, while §V says 30-50 basis points. |
| K1734 | S165-C002, S165-C024, S165-C112 | contradiction | S165 reports the Risk Factors section effect as "188 basis points per month (t=2.76)", while Table VII prints the cell as 0.02*** under "Portfolio returns are multiplied by 100" and Figure 10 plots it near .015. |
| K1735 | S165-C027, S165-C281, S165-C282 | contradiction | S165 fn23 gives the high- and low-distraction spreads as 47 bp (t = 2.75) and 30 bp (t = 1.43), while Table A-10 prints 0.56 (2.85) and 0.34 (1.83), and fn23 dates Hirshleifer, Lim and Teoh 2006 while the reference list gives 2009. |
| K1736 | S165-C015, S165-C030 | contradiction | S165's text gives the average 10-K as 44,430 words and the 10-Q as 15,724 "characters", while Table I prints mean document sizes of 44,508.81 and 15,805.9 words. |
| K1737 | S165-C019 | contradiction | S165's text says Sim_Simple correlates 0.19 with Sim_Cosine, while Table I Panel C prints 0.2076. |
| K1738 | S165-C032 | contradiction | S165 Table I prints the mean Sentiment of Change (.07736) above its 99th percentile (.003503). |
| K1739 | S165-F10, S165-R56, S165-I15, S165-I16 | contradiction | S165's text calls the real-effects table Table X and the comparative-statements table Table IX, while the printed Table IX is "Real Effects" and Table X is "Explicitly Comparative Statements". |
| K1740 | S165-C266, S165-C023 | contradiction | S165 Table A-6 takes estimates from Table V columns (1)-(12) and §IV.A calls Table V a Fama-MacBeth set-up, while Table V has five columns and is a panel regression with fixed effects; Table IV is the Fama-MacBeth table with columns (1)-(12). |
| K1741 | S165-C014, S165-I26 | contradiction | S165 says every 10-K contains 15 schedules, while Figure 8 lists 18 Form 10-K items. |
| K1742 | S165-C253 | contradiction | S165 Table A-5 Panel A's Sim_Simple 5-factor alpha row prints t-statistics identical to Table A-4's and leaves Q4 (2.77) and Q5 (2.84) without significance marks. |
| K1743 | S165-R62 | contradiction | S165 measures life-cycle variables over 1994 to 2014 against its 1995-2014 filing sample, and cites Spence (1979), Kotler (1980) and Anthony and Ramesh (1992), which are not in the reference list. |
| K1744 | S165-X04, S155-X07, S155-X08 | ambiguity | S165 enters positions in the month after a filing's public release with no timestamp rule, while S155 requires external event signals to respect a publication delay and holds a signal computed at day t from t + 1. |
| K1745 | S167-X04, S167-X05, S167-X06, S167-X19, S167-I13 | ambiguity | Look-ahead: S167 trains SESTM by matching articles from 4pm of day t − 1 to 4pm of day t with returns from the close of day t − 2 (printed as "from t − 1") to the close of day t + 1, which include post-publication returns; it restricts this timing to training and calls Day −1 and Day 0 returns not implementable. |
| K1746 | S167-X04, S167-I08, S167-X14, S167-X18 | ambiguity | S167 states the 4pm training cutoff without a time zone, while the trading timeline excludes news from 9:00 to 9:30 am EST and trades at the open. |
| K1747 | S167-X02, S167-X12, S167-X07 | ambiguity | S167 applies the CRSP three-day-return filter only to articles dated 1989-2012 for training and validation, while its rolling 10-year training, 5-year validation and 1-year test windows run out-of-sample tests to July 2017. |
| K1748 | S167-X13 | undefined | S167's validation loss is the ℓ¹ distance between article scores and "standardized return ranks", without stating which return is ranked or over which sample the ranks are taken. |
| K1749 | S167-C012, S167-R111, S167-C001 | ambiguity | S167 tunes α_{+}, α_{−} so each side holds 25, 50 or 100 words and λ over (1, 5, 10), while it reports a 100-200 word dictionary in the data and uses λ = 0.5, outside the grid, in its simulation. |
| K1750 | S167-D09, S167-R041, S167-F06, S167-F22 | contradiction | S167 §2.2 defines sentiment words with strict thresholds (f_{j} > 1/2 + α_{+}, f_{j} < 1/2 − α_{−}, k_{j} > κ), while eq.(7) and Algorithm 1 use ≥ and ≤, and Algorithm 1 prints the union without brackets. |
| K1751 | S167-F02, S167-F40, S167-F67 | contradiction | S167 defines sgn as 1 if x > 0 and 0 otherwise in eq.(2), as taking values ±1 in App. D.1, and as taking values in {0, ±1} in App. D.4, whose Spearman formula (D.42) also lacks the factor 6. |
| K1752 | S167-F05, S167-F21, S167-F27 | ambiguity | S167 defines f_{j} as the share of articles containing word j that have positive returns in eq.(5) and Algorithm 1, and as the share of word-j occurrences in positive-return articles in App. C (eq.(C.5)). |
| K1753 | S167-C009, S167-X02, S167-I06, S167-I07, S167-R127 | contradiction | S167 starts its news data on January 1, 1989 in §3.1 and Table 1, in January 1987 in the Figure 3 note (the Figure 2 note gives both 1989 and 1987), and in 1984 in App. E. |
| K1754 | S167-R015, S167-R084 | contradiction | S167's Introduction says the response to fresh news is 70% larger than to stale news, while §3.5.2 reports 39 versus 23 basis points, "nearly doubling". |
| K1755 | S167-R016, S167-R086 | contradiction | S167's Introduction says price responses are roughly four times as large for small stocks, while §3.6 says "nearly five times larger". |
| K1756 | S167-C034, S167-C035, S167-C013, S167-C016 | contradiction | S167 Table 4 gives SESTM turnover as 94.7% (EW) and 91.6% (VW), while Table 2 gives 94.6% and 91.4%. |
| K1757 | S167-I10, S167-I23 | contradiction | S167's Table 2 note calls the measures "annualized expected returns" while the tables give average returns in basis points per day, and the Table 4 note describes long and short legs that Table 4 does not contain. |
| K1758 | S167-I16, S167-X20 | contradiction | S167's Figure 8 note says positions are "held for one day", while §3.5.1 holds the +15 and +30 minute positions "until the next day's open". |
| K1759 | S167-F14 | contradiction | S167 fn18 prints the conditional idiosyncratic variance with left side σ_{t} rather than σ_{t}^{2}. |
| K1760 | S167-R090, S167-C009 | contradiction | S167 §3.7 says RavenPack draws on four Dow Jones sources, while §3.1 names only the Dow Jones Newswires database as the same source. |
| K1761 | S167-F13, S167-C033 | undefined | S167's novelty measure (1 − max cosine similarity to the firm's articles of the prior five days, fresh above 0.75) does not define d_{i,t} or d_{j}, whether they are full or sentiment-only word counts, or whether earlier articles on day t are included. |
| K1762 | S168-F14, S168-X07, S168-R43, S168-C005 | ambiguity | Look-ahead: S168's kernel smoother for a pattern completed on day t + l − 1 uses prices through t + l + d − 1 (d = 3 days after completion), while the text says no forward information is used in computing conditional returns. |
| K1763 | S168-R42, S168-F13, S168-F23 | contradiction | S168 says post-pattern returns start "one day after the pattern has completed", while completion is on day t + l − 1, the returns are Z_1 = Y_{t+l+d+1}/Y_{t+l+d} and log(1 + R_{t+l+d+1}) with d = 3, and the table captions say "three days following the conclusion". |
| K1764 | S168-F24, S168-F25, S168-R62 | ambiguity | Look-ahead: S168 standardises returns by the mean and standard deviation of each stock over the whole subperiod, and classifies volume trend by average turnover in the first and second halves of the subperiod (first and final thirds for Nasdaq), not up to the pattern date. |
| K1765 | S168-R56, S168-C006 | contradiction | S168's text requires at least 75 percent non-missing prices per subperiod, while the captions of Tables I, II, V and VI say at least 80%. |
| K1766 | S168-D15, S168-R38, S168-C004, S168-F12 | contradiction | S168 prints the DBOT separation condition with t*_a (the top date) instead of t*_b, writes "> 22" where the text says "at least ... 22 trading days", and the text's "highest local maximum" E_a is defined as the supremum over all later extrema. |
| K1767 | S168-R44 | ambiguity | S168 identifies a smoothed extremum at time τ and then searches the original prices in the range [t − 1, t + 1], printed with t, not τ. |
| K1768 | S168-R34 | contradiction | S168 §II.A abbreviates the patterns as BT, BB, TT, TB, RT, RB, DT and DB, while the definitions and tables use BTOP, BBOT, TTOP, TBOT, RTOP, RBOT, DTOP and DBOT. |
| K1769 | S168-R76, S168-C236 | contradiction | S168 says the insignificant NYSE/AMEX p-values range up to 0.393 for DBOT, while Table VII prints 0.393 under TTOP and 0.215 under DBOT. |
| K1770 | S168-R81 | contradiction | S168 refers to the asymptotic percentiles column as "γ", while Tables IX and X head it "Δ". |
| K1771 | S168-I18, S168-I20 | undefined | S168 Table VIII prints "−99.00" with p-value 0.000 in several cells without explanation, and the first page of Table X is missing from the file. |
| K1772 | S168-R76, S168-C236, S10-D014 | ambiguity | S168 reports Kolmogorov-Smirnov tests for ten patterns across subperiods, size quintiles and volume conditions without a multiple-testing adjustment, while S10 requires out-of-sample validation or a multiple-testing framework. |
| K1773 | S169-R086, S169-F15, S169-R144, S169-R145, S169-R259, S169-C236, S169-C244, S169-R268 | ambiguity | Look-ahead: S169 reports a GGR liquidity filter applied "during the sample period", price standardisation by a sample mean and standard deviation over an unstated window, Vidyamurthy's threshold k chosen to maximise historical profit, Hurst selection over an unstated window, and positions opened at the market open on signals that use daily closes. |
| K1774 | S169-C234, S169-R244, S169-C242, S169-C066, S169-C067, S169-C073, S169-C075 | undefined | S169 reports formation and trading windows that are incomplete or inconsistent: Krauss and Stübinger's 60-month formation window is described as 12 months plus 1 month with the trading length not stated, copula windows are not stated, and Fernández-Pérez et al.'s 250-day formation has no stated trading length, against GGR's 12-month formation and 6-month trading. |
| K1775 | S169-C132 | contradiction | S169 concludes that cointegration is "generally outperforming", while the net annualised returns it cites are 3.3% for cointegration and 3.8% for distance. |
| K1776 | S169-C072, S169-C129, S169-C208, S169-R198, S169-R292, S169-X08, S169-X12 | ambiguity | S169 reports costs in incompatible units (a 0.5% round trip for GGR, USD 100 per round turn for Ardia et al.) and gross-to-net drops such as 35.5% to 18.4%, while several reviewed models assume frictionless trading and the survey asks for cost-aware design. |
| K1777 | S169-F22, S169-R246, S169-R247 | contradiction | S169 accumulates FlagX and FlagY from absolute values \|MI − 0.5\|, which cannot go negative, while the entry rule triggers when a flag falls to −D. |
| K1778 | S169-C017, S169-C026, S169-C032 | contradiction | S169 Table 2 counts 21 articles for 2016 against a reference range of 13 (the counts sum to 131 against 123 references), and §3 says 16 studies use other methods while Table 3 lists 20. |
