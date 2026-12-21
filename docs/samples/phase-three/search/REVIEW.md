# Independent search review

## Earlier evidence

The previous daachorse study returned a count for every overlapping decimal pattern. The crate led on nested literals and was roughly even on separate literals. Those results cannot be assigned to boolean search. The third-generation comparison uses the same released daachorse 5.1.0 (MIT OR Apache-2.0), SHA-256 `6662915a20ca97f4c293df4b589dda442f852429f50fda4f1d779f12cb7fe98f`. Its `src/bytewise.rs` defines both iterator contracts. The control checks the first result of `find_iter` and stops. A separate Shift-And implementation stops on the first accepting bit. Dictionary boundaries cannot create false positives because all head positions restart on every byte. Longer dictionaries exceed the single-word implementation and are excluded from that control.

The earlier fuzzy-regex and prefix-trie studies supported edits or tokenization. Neither supplies an equivalent exact substring query. The delimiter control is valid only for dictionaries with the same first byte. Each row is checked against a brute-force window scan before timing, including rows with no match.

## Pilot and mitigation

Independent recalculation on the two second-generation pilot CSVs selected the lowest median time among the independent controls separately per workload. Median paired speedups of the adaptive method were 0.985–1.010× at four patterns, 0.535–0.551× at five and 0.587–0.598× at eight against the packed engine. At 16 patterns it reached 1.346–1.372× on the original traces. The two trace orders are related and do not change with the seed. These pilot ratios predate the expanded controls and do not establish a final win.

A pair table can assign 255 patterns to a single slot. A frequent slot may trigger every full comparison at almost every position. The repeated-letter pilot reached only 0.041× against default Aho-Corasick. Generation three disallows chains in the adaptive pair path. Any shared key forces the automaton after construction, while small dictionaries can already use packed scanning directly. Temporary index allocation and fallback compilation remain setup costs. Collision-free but frequent anchors can still cost one full comparison per byte. The 128-byte maximum bounds each verification.

The additional correctness test covers 112 nested queries with a 17,408-byte near miss and a true match appended at the end, 255 identical queries, and collision-free binary dictionaries of 8, 9, 16 and 255 patterns including zero bytes. Unsupported lengths and counts return None. Direct pair-index timings remain diagnostic only.

## Confirmation design

Report the fresh 9- and 12-pattern cases separately. Keep the non-winning controls visible. Freeze the cutoff before replay. For a further independent check, reserve a previously unseen corpus and dictionary, vary order and early-hit frequency, include long dense anchors and test query setup separately from sustained scan time. Do not promote a win on synthetic delimiter sets to unrestricted patterns or all hardware.
