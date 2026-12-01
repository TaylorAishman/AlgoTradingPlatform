# Portfolio construction and risk controls

Sizing, optimizers, the four risk controls and the risk gate. Each line: item ID, locator, verbatim item text from `sources/`.

## Portfolio construction

- S1-R89 (§Portfolio L83): Sizing and risk control usually matter more to realized results than the signal, and the literature here is unusually open.
- S1-D55 (§Portfolio L83): The arc runs from Markowitz's optimizer, through decades of evidence that naive optimization is fragile, to modern convex formulations that handle costs and constraints directly.
- S1-D13 (§Portfolio table L87): Markowitz (1952), "Portfolio Selection", Journal of Finance 7(1): portfolio choice as a trade-off between expected return and variance; use: the base formulation everything else modifies.
- S1-C10 (§Portfolio table L88): Kelly (1956), "A New Interpretation of Information Rate", Bell System Technical Journal 35(4): bet size that maximizes long-run growth; use: upper bound on leverage; most practitioners run a fraction of it.
- S1-R16 (§Portfolio table L89): Ledoit and Wolf (2004), "Honey, I Shrunk the Sample Covariance Matrix", Journal of Portfolio Management 30(4): shrinkage makes covariance estimates usable; use: default covariance estimator.
- S1-R17 (§Portfolio table L90): DeMiguel, Garlappi and Uppal (2009), "Optimal Versus Naive Diversification", Review of Financial Studies 22(5): equal weighting is hard to beat out of sample; use: the benchmark any optimizer must clear.
- S2-C16 (§3 table row DeMiguel, Garlappi and Uppal (2009), l.61): Equal weighting is hard to beat out of sample. Source: Review of Financial Studies 22(5).
- S1-R18 (§Portfolio table L91): Lopez de Prado (2016), Journal of Portfolio Management (https://papers.ssrn.com/abstract=2708678): Hierarchical Risk Parity: allocate down a correlation tree, no matrix inversion; use: robust allocation across strategies or assets.
- S1-R19 (§Portfolio table L92): Boyd et al. (2017), "Multi-Period Trading via Convex Optimization" (https://arxiv.org/abs/1705.00109): one framework for return, risk, transaction cost and holding cost, single and multi-period; use: the best open blueprint for a portfolio and simulation layer.
- S1-R20 (§Portfolio table L93): Boyd et al. (2024), "Markowitz Portfolio Construction at Seventy" (https://arxiv.org/abs/2401.05080): extends Markowitz with practical constraints and robustness to forecast error, still convex; use: current reference design, with code at https://github.com/cvxgrp/markowitz-reference.
- S2-I33 (§8 Methodology table, l.184): DeMiguel, Garlappi, Uppal (2009), Optimal Versus Naive Diversification: Review of Financial Studies 22(5) (MEMORY).

## Risk controls

- S1-R21 (§Portfolio L95): Four controls cover most of the risk layer for a first system: a portfolio volatility target, per-position and gross exposure caps, fractional Kelly sizing, and a drawdown limit that halts trading.
- S1-X03 (§Portfolio L95): Put the four risk controls in code that sits between the strategy and the order manager, so no strategy can bypass them.
- S1-R45 (§Architecture L214): Risk gate: enforces exposure caps, order-size limits and the drawdown halt before any order leaves.
- S1-R25 (§Quant finance table L114): Artzner, Delbaen, Eber and Heath (1999), "Coherent Measures of Risk", Mathematical Finance 9(3): axioms a risk measure should satisfy; Value-at-Risk fails subadditivity; use: reason to prefer expected shortfall for limits.
- S1-D19 (§Quant finance table L115): Rockafellar and Uryasev (2000), Journal of Risk (https://sites.math.washington.edu/~rtr/papers/rtr179-CVaR1.pdf): Conditional Value-at-Risk can be minimized by linear programming; use: tail-risk objective or constraint in the portfolio optimizer.
