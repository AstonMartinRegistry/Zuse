# Matching any of several literals

A fixed list of nonempty case-sensitive ASCII literals is checked against each complete line. Return true if any literal occurs as a substring anywhere. Pattern index, position and match enumeration are outside scope. memchr 2.8.4 uses a vector of borrowed Finder objects and stops at the first success. aho-corasick 1.1.5 uses default AhoCorasick::new and is_match. Mac aarch64-apple-darwin, rustc 1.100.1, release defaults, one thread, unpinned.

## Reproduce

Use a Zuse checkout at 58117df6285c8b300eaa3bf76b10f2320e0c9b05.

```sh
cargo run --release --locked -- ../../../.. flip > check-flip.csv
cargo run --release --locked -- ../../../.. > check-repeat.csv
python3 -B analyze.py check-repeat.csv
python3 -B analyze.py check-flip.csv
```

The final executable produced flip.csv and repeat.csv with corresponding summaries. An earlier pilot is excluded.

## Method

Each batch joins the lines of order8, text8 and radix8 in docs/samples/coverage/api using either all -forward.csv or all -reverse.csv files, excluding terminators. These are related benchmark traces with different ordering and timings. They are not independent production datasets. Literal sets are the first 1, 4 and 16 names in PATTERNS in src/main.rs, optionally reversed within each set. Hit counts were 576, 1,762 and 4,832 out of 7,162, respectively. Differences across sets also reflect different hit frequencies and literal lengths.

Both implementations check every row against str::contains over the pattern list before timing. Each timed count must match the expected result. Reuse compiles before timing. Setup compiles once and drops the matcher per 7,162-row batch inside timing. File reads, query selection and row preparation are excluded. Three warmups per mode precede 12 rounds of 12 batches per timed sample. A balanced four-way rotation reverses across input splits. Timing columns record elapsed ns for the 12 batches. Summaries report median µs per batch and median paired Finder time divided by Aho-Corasick time per round. Ratios above one favor Aho-Corasick.

## Findings

| Pattern count and order | AC vs Finder reuse | AC vs Finder including setup |
|---|---|---|
| 1, both | 0.496–0.501× | 0.426–0.443× |
| 4, both | 0.381–0.395× | 0.360–0.378× |
| 16, original | 1.084–1.089× | 0.953–0.969× |
| 16, flipped | 1.338–1.343× | 1.196–1.197× |

For short lists on these short lines, start with a reused Finder list. For larger sets measure both approaches, keeping likely hits early in the Finder list when possible. Avoid setting a fixed threshold based on these traces. Absolute one-literal times varied between runs. No CPU pinning, cross-platform confirmation, production workload or custom automaton settings.
