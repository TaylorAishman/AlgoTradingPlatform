# Portfolio construction, sizing and the risk gate

Each line: item ID [locator] text, verbatim from sources/<ID>.md.
Open conflict: K12 (no values for any risk threshold; S2-D03 leaves risk limits open).

## Literature

S1-D72 [§Portfolio construction L83] Sizing and risk control usually matter more to realized results than the signal.
S1-D79 [§Portfolio construction L83] The arc runs from Markowitz's optimizer, through decades of evidence that naive optimization is fragile, to modern convex formulations that handle costs and constraints directly.
S1-D17 [§Portfolio construction table L87] Markowitz (1952), "Portfolio Selection", Journal of Finance 7(1): portfolio choice as a trade-off between expected return and variance; use: the base formulation everything else modifies.
S1-D18 [§Portfolio construction table L88] Kelly (1956), "A New Interpretation of Information Rate", Bell System Technical Journal 35(4): bet size that maximizes long-run growth; use: upper bound on leverage; most practitioners run a fraction of it.
S1-R12 [§Portfolio construction table L89] Ledoit and Wolf (2004), "Honey, I Shrunk the Sample Covariance Matrix", Journal of Portfolio Management 30(4): shrinkage makes covariance estimates usable; use: default covariance estimator.
S1-R13 [§Portfolio construction table L90] DeMiguel, Garlappi and Uppal (2009), "Optimal Versus Naive Diversification", Review of Financial Studies 22(5): equal weighting is hard to beat out of sample; use: the benchmark any optimizer must clear.
S2-D11 [§3 table row 6, l.61] DeMiguel, Garlappi and Uppal (2009), Review of Financial Studies 22(5): equal weighting is hard to beat out of sample.
S2-C43 [§8 Methodology row 7, l.184] DeMiguel, Garlappi, Uppal (2009), Optimal Versus Naive Diversification: Review of Financial Studies 22(5); MEMORY.
S1-D19 [§Portfolio construction table L91] Lopez de Prado (2016), Journal of Portfolio Management: Hierarchical Risk Parity: allocate down a correlation tree, no matrix inversion; use: robust allocation across strategies or assets.
S1-D20 [§Portfolio construction table L92] Boyd et al. (2017), "Multi-Period Trading via Convex Optimization" (https://arxiv.org/abs/1705.00109): one framework for return, risk, transaction cost and holding cost, single and multi-period; use: the best open blueprint for a portfolio and simulation layer.
S1-D21 [§Portfolio construction table L93] Boyd et al. (2024), "Markowitz Portfolio Construction at Seventy" (https://arxiv.org/abs/2401.05080): extends Markowitz with practical constraints and robustness to forecast error, still convex; use: current reference design, code at https://github.com/cvxgrp/markowitz-reference.
S1-I32 [§Data, engines and frameworks table L299] cvxgrp markowitz-reference: reference implementation of the modern Markowitz problem; drop-in portfolio construction layer.

## Risk controls

S1-R14 [§Portfolio construction L95] Four controls cover most of the risk layer for a first system: a portfolio volatility target, per-position and gross exposure caps, fractional Kelly sizing, and a drawdown limit that halts trading.
S1-X4 [§Portfolio construction L95] Put the risk controls in code that sits between the strategy and the order manager, so no strategy can bypass them.
S1-R35 [§Technical implementation: architecture L214] Risk gate: enforces exposure caps, order-size limits and the drawdown halt before any order leaves.
S1-I22 [§Rust-first stack layout L261] `trader/crates/portfolio/`: sizing, clarabel optimizer, volatility target.
S1-I23 [§Rust-first stack layout L262] `trader/crates/risk/`: pre-trade checks, exposure caps, drawdown halt.
S1-R66 [§Build roadmap L345] Phase 3 Sizing and risk: add volatility targeting, exposure caps and the drawdown halt; read Moreira and Muir (2017), Lopez de Prado (2016) and Boyd et al. (2024); exit check: the risk gate blocks a deliberately oversized test order.
S1-R15 [§Quantitative finance table L114] Artzner, Delbaen, Eber and Heath (1999), "Coherent Measures of Risk", Mathematical Finance 9(3): axioms a risk measure should satisfy; Value-at-Risk fails subadditivity; use: reason to prefer expected shortfall for limits.
S1-D30 [§Quantitative finance table L115] Risk: Rockafellar and Uryasev (2000), Journal of Risk: Conditional Value-at-Risk can be minimized by linear programming; use: tail-risk objective or constraint in the portfolio optimizer.

## Volatility target inputs

S1-R16 [§Quantitative finance L120] For a first system, implement HAR on realized volatility and use it in the volatility target.
S2-C05 [§2 table row 2, l.38] Position size targets 40% annualized volatility per instrument; the authors say the choice of 40% does not matter for most reported statistics.
S2-D08 [§2 table row 7, l.43] Volatility-managed portfolios (Moreira and Muir (2017), Journal of Finance 72(4)): scaling exposure down when recent variance is high raises Sharpe ratios.
S1-I11 [§Rust-first stack crates table L244] Portfolio optimizer: clarabel; Rust-native conic solver for LP, QP and SOCP, Apache-2.0; the same solver CVXPY uses by default, so Boyd's formulations port directly.
S1-I12 [§Rust-first stack crates table L245] Linear algebra and statistics: faer, nalgebra, ndarray, statrs; covariance shrinkage, HAR regressions, HRP.
