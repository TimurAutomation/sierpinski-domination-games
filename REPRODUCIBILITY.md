# Reproduction and verification

Run the three Python scripts in proof-material/pivot/ from any directory. Other exact finite computations and certificate replays are described in proof-material/README.md. Python 3.10+ and stable Rust (edition 2021) are used; large guard replays can be resource intensive.

15 Rust sources passed compile/type checks; the three small Python pivot consumers verified four existing witnesses (values 7, 7, 11, 8; 502 nodes, 996 child obligations). Larger guard, contextual and finite-minimax results reuse the existing checked computations; they were not all rerun for this edition. No new formal verification or human peer review is claimed.

Full instructions are in the proof archive README. The small checks can be run with python followed by the script name after extraction.
