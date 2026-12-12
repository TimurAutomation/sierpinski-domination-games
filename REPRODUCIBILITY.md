# Reproduction and verification

Run the three Python scripts in proof-material/pivot/ from any directory. Other exact finite computations and certificate replays are described in proof-material/README.md. Python 3.10+ and stable Rust (edition 2021) are used; large guard replays can be resource intensive.

15 Rust sources passed compile/type checks; the three small Python pivot consumers verified four existing witnesses (values 7, 7, 11, 8; 502 nodes, 996 child obligations). Larger guard, contextual and finite-minimax results reuse the existing checked computations; they were not all rerun for this edition. No new formal verification or human peer review is claimed.

## Quick checks

From the root of the source repository, run:

```sh
python proof-material/pivot/verify-full-and-port-only.py
python proof-material/pivot/verify-four-row.py
python proof-material/pivot/verify-partial-triple.py
```

The expected witness roots are 7, 7, 11 and 8 (502 proof nodes and 996 child obligations in total). The other commands in the proof-material README may generate files; copy their relevant source/data to a scratch directory before running a generator.

Full instructions are in the proof archive README. When using the ZIP instead of the Git source tree, extract it and run the same scripts relative to its root, without the proof-material/ prefix.
