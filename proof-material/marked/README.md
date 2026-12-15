# Marked level-two blocks

Run `python3 check.py` in a scratch directory with Python 3.10 or later; the script writes marked-ports.json. Compare with expected.json. The entries cover every mark cardinality and both mask conventions for alphabet sizes 3 and 4. Simultaneous relabeling identifies all mark sets of a given cardinality. The checker uses literal masks and exact integer arithmetic. See the article for the extensions to general alphabet sizes and to the connected graph. Distributed under the proof-material license; the packaged license is included.
