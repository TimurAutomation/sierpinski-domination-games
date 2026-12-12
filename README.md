# Improved Bounds for Domination Games on Sierpinski Graphs

Timur Bakhodirkhodzhaev · [ORCID](https://orcid.org/0009-0009-0068-8582)

[DOI: 10.5281/zenodo.25116634](https://doi.org/10.5281/zenodo.25116634)

## Abstract

We study ordinary and total domination games, with either starting player, on the standard Sierpinski word graphs $S_p^n$. For all $p\ge3$, the four level-two values are respectively $2p-2,2p-2,2p-1,2p-1$. On the entire range $p\ge3,n\ge3$ we improve the known lower bounds for both ordinary and both total games. The proof uses useful intermodule transfers, their chronological order, and arrival-robust strategies combined with a recursive matching. A movable reserve gives a common total-game upper bound. We also give exact level-three values for the ternary games and the quaternary ordinary games and stronger bounds obtained from finite boundary games. The all-parameter exact values remain open.

## Main results

For $S_p^n$, words in $\{0,\ldots,p-1\}^n$ are adjacent at their first differing coordinate when the subsequent coordinates exchange the differing symbols. Dominator minimizes and Staller maximizes the number of legal moves. Write $g_D,g_S$ for ordinary (closed-neighborhood) game values and $t_D,t_S$ for total (open-neighborhood) game values, with the subscript identifying the starting player. Put $B=p^{n-2}$ and $C=p^{n-3}$ where used.

### Theorem 1 — Exact level-two values

For every $p\ge3$,


$$
g_D(S_p^2)=g_S(S_p^2)=2p-2,\qquad
t_D(S_p^2)=t_S(S_p^2)=2p-1.
$$


For every $p\ge3,n\ge2$, both total values are at most $2p^{n-1}-1$.

### Theorem 2 — General ordinary-game bounds

For $p\ge3,n\ge3$, put $B=p^{n-2}$ and $C=p^{n-3}$. Both ordinary values satisfy


$$
(2p-3)B+\left\lceil\frac{C}{p+1}\right\rceil
 \ \le\ g_D,g_S\ \le\ (2p-2)B.
$$

### Theorem 3 — General total-game bounds

For $p\ge4,n\ge3$, both total values satisfy


$$
\frac{(4p-3)B+p}{2}\ \le\ t_D,t_S\ \le\ 2pB-1.
$$


For $p=3,n=3$ both total values are 15, and for $p=3,n\ge4$, both are at least $14\cdot3^{n-3}$.

### Theorem 8 — Stronger ordinary bounds on infinite families

For both ordinary starting players, if $p\ge5,\ n\ge4$, the lower bound is
$(2p-3)p^{n-2}+p^{n-3}$.
For $p=3,\ n\ge4$, the lower bound is $32\cdot3^{n-4}+1$.

### Theorem 9 — Sharper ordinary bounds at level three

For every $p\ge5$, with $m=2p-3$,


$$
g_D(S_p^3),g_S(S_p^3)\ge mp+2.
$$


For $p\ge6$ the D-start lower bound improves to $mp+3$. For either start the upper bound remains $2p(p-1)$; the bounds are not claimed exact.

### Theorem 11 — Protected-port composition bound

A protected-port capacity $g$ is available for $g=2$ for all $p\ge4$, and for $g=p-2$ at $p=5,6,7$ (Lemma 10). For $U\subseteq V(F)$, define $W_g(\varnothing)=0$ and

$$
W_g(U)=\max\left\{\max_{v\in U}W_g(U-v),1+\min_{v,A}W_g(U\setminus(\{v\}\cup A))\right\},
$$

where $v\in U$, $A\subseteq N_F(v)\cap U$ and $|A|\le g$.

Let $p\ge4,\ n\ge3$, $B=p^{n-2}$, and let $g$ be any protected-port capacity proved in Lemma 10. For any spanning subgraph $F$ of the physical module quotient $S_p^{n-2}$ with its $p$ constant-word vertices deleted,


$$
t_D(S_p^n),t_S(S_p^n)\ge(2p-1)B-W_g(V(F)).
$$

### Theorem 12 — Contextual total-game upper bounds

For $p=4,n\ge4$, $t_D,t_S\le30C$, where $C=4^{n-3}$. For $p=4,n=3$ both total values belong to $[28,29]$. For $p=5,n\ge3$, both total values are at most $(39B-3)/4$.

Additional finite results in the manuscript: at $p=3,n=3$, $(g_D,g_S,t_D,t_S)=(12,11,15,15)$; at $p=4,n=3$, $(g_D,g_S)=(24,23)$. Both ternary ordinary values at level four lie in $[33,34]$, and both total values lie in $[43,45]$. At higher levels the manuscript establishes $g_D,g_S\le 4B-2$ for $p=3,n\ge5$ and $t_D,t_S\le46\cdot3^{n-4}$ for $p=3,n\ge5$. These intervals are not exact values.

The full proofs, supporting lemmas and detailed scope are in [Article.en.pdf](Article.en.pdf). The all-parameter classification remains open beyond the stated results.

## Files

- [Article (PDF)](Article.en.pdf)
- [LaTeX source](Article.en.tex)
- Computational proof material: Proof-Material.zip (archive); source tree: proof-material/ (in the corresponding source repository)

The archive contains its own reproduction instructions and SHA-256 checksums. The article distinguishes exact values, proved bounds and open cases. No end-to-end formal machine verification of this article is claimed.

This work was carried out with substantial assistance from GPT-6.2.

## Reproduction and tests

See [REPRODUCIBILITY.md](REPRODUCIBILITY.md) for executable commands and the distinction between checks performed and larger computations.

Run the three Python scripts in proof-material/pivot/ from any directory. Other exact finite computations and certificate replays are described in proof-material/README.md. Python 3.10+ and stable Rust (edition 2021) are used; large guard replays can be resource intensive.

15 Rust sources passed compile/type checks; the three small Python pivot consumers verified four existing witnesses (values 7, 7, 11, 8; 502 nodes, 996 child obligations). Larger guard, contextual and finite-minimax results reuse the existing checked computations; they were not all rerun for this edition. No new formal verification or human peer review is claimed.

The Zenodo attachment Proof-Material.zip contains the complete certificate material and its own README. The source repository exposes the same member bytes under proof-material/. The archive checksum file covers the full proof-material tree.

## Citation and rights

See [CITATION.cff](CITATION.cff) (preferred paper citation and supporting software metadata) and [citation.bib](citation.bib). The article and original scientific material are CC BY 4.0; original supporting code is Apache-2.0, to the extent rights are held. See [LICENSING.md](LICENSING.md) and the full license texts in the proof archive.

Copyright © 2026 by Timur Bakhodirkhodzhaev. The copyright notice applies only to original contributions in which the named author holds copyright. Third-party materials retain their own rights and licenses.
