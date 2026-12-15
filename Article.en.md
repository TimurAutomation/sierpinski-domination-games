# Improved Bounds for Domination Games on Sierpinski Graphs

Timur Bakhodirkhodzhaev · [ORCID](https://orcid.org/0009-0009-0068-8582) · 16 December 2026 · [DOI](https://doi.org/10.5281/zenodo.25259032)

## Abstract

We study ordinary and total domination games, with either starting player, on the standard Sierpinski word graphs $S_p^n$. For all $p\ge3$, the four level-two values are respectively $2p-2,2p-2,2p-1,2p-1$. On the entire range $p\ge3,n\ge3$ we improve the known lower bounds for both ordinary and both total games. The proof uses useful intermodule transfers, their chronological order, and arrival-robust strategies combined with a recursive matching. A movable reserve gives a common total-game upper bound; marked diagonal ports and a dyadic composition rule sharpen it for large levels. We also give exact level-three values for the ternary games and the quaternary ordinary games and stronger bounds obtained from finite boundary games. The all-parameter exact values remain open.

## Common definitions and level-two result

For $S_p^n$, words in $\{0,\ldots,p-1\}^n$ are adjacent at their first differing coordinate when the subsequent coordinates exchange the differing symbols. Dominator minimizes and Staller maximizes the number of legal moves. Write $g_D,g_S$ for ordinary (closed-neighborhood) game values and $t_D,t_S$ for total (open-neighborhood) game values, with the subscript identifying the starting player. Put $B=p^{n-2}$ and $C=p^{n-3}$ where used.

#### Theorem 1 — Exact level-two values

For every $p\ge3$,


$$
g_D(S_p^2)=g_S(S_p^2)=2p-2,\qquad
t_D(S_p^2)=t_S(S_p^2)=2p-1.
$$


For every $p\ge3,n\ge2$, both total values are at most $2p^{n-1}-1$.

[Theorem 1 in the article](https://github.com/TimurAutomation/sierpinski-domination-games/releases/download/v2.0.0/Article.en.pdf#page=2).

## Main results

### 1. Ordinary domination game values on Sierpinski graphs

The exact level-two ordinary values follow from [Theorem 1 in the article](https://github.com/TimurAutomation/sierpinski-domination-games/releases/download/v2.0.0/Article.en.pdf#page=2).

#### Theorem 2 — General ordinary-game bounds

For $p\ge3,n\ge3$, put $B=p^{n-2}$ and $C=p^{n-3}$. Both ordinary values satisfy


$$
(2p-3)B+\left\lceil\frac{C}{p+1}\right\rceil
 \ \le\ g_D,g_S\ \le\ (2p-2)B.
$$

[Theorem 2 in the article](https://github.com/TimurAutomation/sierpinski-domination-games/releases/download/v2.0.0/Article.en.pdf#page=2).

#### Theorem 4 — Stronger ordinary bounds on infinite families

For both ordinary starting players, if $p\ge5,\ n\ge4$, the lower bound is
$(2p-3)p^{n-2}+p^{n-3}$.
For $p=3,\ n\ge4$, the lower bound is $32\cdot3^{n-4}+1$.

[Theorem 4 in the article](https://github.com/TimurAutomation/sierpinski-domination-games/releases/download/v2.0.0/Article.en.pdf#page=4).

#### Theorem 5 — Sharper ordinary bounds at level three

For every $p\ge5$, with $m=2p-3$,


$$
g_D(S_p^3),g_S(S_p^3)\ge mp+2.
$$


For $p\ge6$ the D-start lower bound improves to $mp+3$. For either start the upper bound remains $2p(p-1)$; the bounds are not claimed exact.

[Theorem 5 in the article](https://github.com/TimurAutomation/sierpinski-domination-games/releases/download/v2.0.0/Article.en.pdf#page=6).

### 2. Total domination game values on Sierpinski graphs

The shared level-two result is [Theorem 1 in the article](https://github.com/TimurAutomation/sierpinski-domination-games/releases/download/v2.0.0/Article.en.pdf#page=2).

#### Theorem 6 — General total-game bounds

For $p\ge4,n\ge3$, both total values satisfy


$$
\frac{(4p-3)B+p}{2}\ \le\ t_D,t_S\ \le\ 2pB-1.
$$


For $p=3,n=3$ both total values are 15, and for $p=3,n\ge4$, both are at least $14\cdot3^{n-3}$.

[Theorem 6 in the article](https://github.com/TimurAutomation/sierpinski-domination-games/releases/download/v2.0.0/Article.en.pdf#page=11).

#### Theorem 10 — Protected-port composition bound

A protected-port capacity $g$ is available for $g=2$ for all $p\ge4$, and for $g=p-2$ at $p=5,6,7$ (Lemma 9). For $U\subseteq V(F)$, define $W_g(\varnothing)=0$ and

$$
W_g(U)=\max\left\{\max_{v\in U}W_g(U-v),1+\min_{v,A}W_g(U\setminus(\{v\}\cup A))\right\},
$$

where $v\in U$, $A\subseteq N_F(v)\cap U$ and $|A|\le g$.

Let $p\ge4,\ n\ge3$, $B=p^{n-2}$, and let $g$ be any protected-port capacity proved in Lemma 9. For any spanning subgraph $F$ of the physical module quotient $S_p^{n-2}$ with its $p$ constant-word vertices deleted,


$$
t_D(S_p^n),t_S(S_p^n)\ge(2p-1)B-W_g(V(F)).
$$

[Theorem 10 in the article](https://github.com/TimurAutomation/sierpinski-domination-games/releases/download/v2.0.0/Article.en.pdf#page=16).

#### Theorem 11 — Contextual total-game upper bounds

For $p=4,n\ge4$, $t_D,t_S\le30C$, where $C=4^{n-3}$. For $p=4,n=3$ both total values belong to $[28,29]$. For $p=5,n\ge3$, both total values are at most $(39B-3)/4$.

[Theorem 11 in the article](https://github.com/TimurAutomation/sierpinski-domination-games/releases/download/v2.0.0/Article.en.pdf#page=20).

## Shared finite results and proof material

Additional finite results in the manuscript: at $p=3,n=3$, $(g_D,g_S,t_D,t_S)=(12,11,15,15)$; at $p=4,n=3$, $(g_D,g_S)=(24,23)$. Both ternary ordinary values at level four lie in $[33,34]$, and both total values lie in $[43,45]$. At higher levels the manuscript establishes $g_D,g_S\le 4B-2$ for $p=3,n\ge5$ and $t_D,t_S\le46\cdot3^{n-4}$ for $p=3,n\ge5$. These intervals are not exact values.

The full proofs, supporting lemmas and detailed scope are in [Article.en.pdf](https://github.com/TimurAutomation/sierpinski-domination-games/releases/download/v2.0.0/Article.en.pdf). The all-parameter classification remains open beyond the stated results.

## References

- Dravec, Johnston and Klavzar, Domination game and total domination game played on Sierpinski graphs, Bull. Aust. Math. Soc., 2026. [arXiv](https://arxiv.org/abs/2608.21225). [DOI](https://doi.org/10.1017/S0004972726102159)
- B. Brešar, S. Klavžar and D. F. Rall, Domination game and an imagination strategy, SIAM J. Discrete Math. 24 (2010), 979–991. [DOI](https://doi.org/10.1137/100786800)
- M. A. Henning, S. Klavžar and D. F. Rall, Total version of the domination game, Graphs Combin. 31 (2015), 1453–1462. [DOI](https://doi.org/10.1007/s00373-014-1470-9)
- W. B. Kinnersley, D. B. West and R. Zamani, Extremal problems for game domination number, SIAM J. Discrete Math. 27 (2013), 2090–2107. [DOI](https://doi.org/10.1137/120884742)
- P. Dorbec, G. Košmrlj and G. Renault, The domination game played on unions of graphs, Discrete Math. 338 (2015), 71–79. [DOI](https://doi.org/10.1016/j.disc.2014.08.024)
- P. Dorbec, M. A. Henning, S. Klavžar and G. Košmrlj, Cutting lemma and union lemma for the domination game, Discrete Math. 342 (2019), 1213–1222. [arXiv](https://arxiv.org/abs/1802.07713). [DOI](https://doi.org/10.1016/j.disc.2019.01.007)
- U. Larsson, R. J. Nowakowski, J. P. Neto and C. P. Santos, Guaranteed scoring games, Electron. J. Combin. 23 (2016), P3.27. [arXiv](https://arxiv.org/abs/1505.07905). [DOI](https://doi.org/10.37236/5417)

**Keywords:** Sierpinski graph, domination game, total domination game, recursive strategy, minimax.

- T. Bakhodirkhodzhaev, Sierpinski domination games — supporting software, 2026. [GitHub](https://github.com/TimurAutomation/sierpinski-domination-games).

## Files

- [Article (PDF)](https://github.com/TimurAutomation/sierpinski-domination-games/releases/download/v2.0.0/Article.en.pdf)
- [LaTeX source](Article.en.tex)
- Computational proof material: [Proof-Material.zip](https://doi.org/10.5281/zenodo.25259032); source tree: [proof-material/](https://github.com/TimurAutomation/sierpinski-domination-games/tree/v1/proof-material) (unchanged from the first edition)

The archive contains its own reproduction instructions and SHA-256 checksums. The article distinguishes exact values, proved bounds and open cases.

This work was carried out with substantial assistance from GPT-6.2.

## Reproduction and tests

See [REPRODUCIBILITY.md](REPRODUCIBILITY.md) for executable commands and the distinction between checks performed and larger computations.

Run the three Python scripts in proof-material/pivot/ from any directory. Other exact finite computations and certificate replays are described in proof-material/README.md. Python 3.10+ and stable Rust (edition 2021) are used; large guard replays can be resource intensive.

15 Rust sources passed compile/type checks; the three small Python pivot consumers verified four existing witnesses (values 7, 7, 11, 8; 502 nodes, 996 child obligations). Larger guard, contextual and finite-minimax results reuse the existing checked computations; they were not all rerun for this edition.

The companion [Proof-Material.zip](https://doi.org/10.5281/zenodo.25259032) contains the complete certificate material and its own README. The source repository exposes the same member bytes under proof-material/. The archive checksum file covers the inherited proof-material tree; the marked-port computation is distributed separately.

## Citation and rights

See [CITATION.cff](CITATION.cff) and [citation.bib](citation.bib). This version extends the [previous edition](https://doi.org/10.5281/zenodo.25152203) with marked-port results. The [first edition](https://doi.org/10.5281/zenodo.25116634) remains available.

The article and original scientific material are CC BY 4.0; original supporting code is Apache-2.0, to the extent rights are held. See [LICENSING.md](LICENSING.md) and the full license texts in the proof archive.

Copyright © 2026 by Timur Bakhodirkhodzhaev. The copyright notice applies only to original contributions in which the named author holds copyright. Third-party materials retain their own rights and licenses.

## Marked ports and upper bounds at every level

Extra singleton masks at diagonals describe projections of exterior selectors onto a level-two block. They leave the ordinary contextual value at `2p−2` forced moves; a nonempty marked set gives total start values `2p−1` and `2p`. For `n≥3`, put `B=p^(n−2)` and `U=(2p−δ)B`, where `δ=1/2` for `p=3,4` and `δ=2^(1−p)` otherwise. The total-game upper bounds are `2 floor(U/2)+1` and `2 ceil(U/2)` for the two starts. The additive mean argument, exact parity conventions, and proof are in the PDF; the finite cases can be replayed with the marked-port checker. Existing narrower intervals are unchanged.

[Theorem 13 and proof, beginning on page 25](https://github.com/TimurAutomation/sierpinski-domination-games/releases/download/v2.0.0/Article.en.pdf#page=25) · [Finite proof and checker](proof-material/marked/).
