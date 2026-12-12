# Improved Bounds for Domination Games on Sierpinski Graphs

Timur Bakhodirkhodzhaev · [ORCID](https://orcid.org/0009-0009-0068-8582)

[DOI: 10.5281/zenodo.25116634](https://doi.org/10.5281/zenodo.25116634)

We study ordinary and total domination games, with either starting player, on the standard Sierpinski word graphs S_p^n. For all p ≥ 3, the four level-two values are respectively 2p−2, 2p−2, 2p−1, 2p−1. On the entire range p ≥ 3, n ≥ 3 we improve the known lower bounds for both ordinary and both total games. The proof uses useful intermodule transfers, their chronological order, and arrival-robust strategies combined with a recursive matching. A movable reserve gives a common total-game upper bound. We also give exact level-three values for the ternary games and the quaternary ordinary games and stronger bounds obtained from finite boundary games. The all-parameter exact values remain open.

## Files

- [Article (PDF)](Article.en.pdf)
- [LaTeX source](Article.en.tex)
- Computational proof material: Proof-Material.zip (archive); source tree: proof-material/

The archive contains its own reproduction instructions and SHA-256 checksums. The article distinguishes exact values, proved bounds and open cases. No end-to-end formal machine verification of this article is claimed.

This work was carried out with substantial assistance from GPT-6.2.

## Reproduction and tests

Run the three Python scripts in proof-material/pivot/ from any directory. Other exact finite computations and certificate replays are described in proof-material/README.md. Python 3.10+ and stable Rust (edition 2021) are used; large guard replays can be resource intensive.

15 Rust sources passed compile/type checks; the three small Python pivot consumers verified four existing witnesses (values 7, 7, 11, 8; 502 nodes, 996 child obligations). Larger guard, contextual and finite-minimax results reuse the existing checked computations; they were not all rerun for this edition. No new formal verification or human peer review is claimed.

The Zenodo attachment Proof-Material.zip contains the complete certificate material and its own README. The source repository exposes the same member bytes under proof-material/. The archive checksum file covers the full proof-material tree.

## Citation and rights

See CITATION.cff (preferred paper citation and supporting software metadata) and citation.bib. The article and original scientific material are CC BY 4.0; original supporting code is Apache-2.0, to the extent rights are held. See LICENSING.md and the full license texts in the proof archive.

Copyright © 2026 by Timur Bakhodirkhodzhaev. The copyright notice applies only to original contributions in which the named author holds copyright. Third-party materials retain their own rights and licenses.
