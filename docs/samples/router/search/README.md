# Repeated literal search

Use as a screening test for a fixed case-sensitive literal over many small records. The measured operation returns the first matching byte offset or None. The comparator is Rust str::find with a runtime &str. The other two methods use released memchr 2.8.4. The one-shot method calls memmem::find on each row. The batch method constructs a memmem::Finder inside the timer once per 2,048 rows. No Zuse implementation is involved.

## Reproduce

Recorded on aarch64-apple-darwin with rustc 1.100.1, Cargo release defaults, warm data, single thread. Cargo.lock pins the dependency.

```sh
cargo run --release --locked > repeat-easy.csv
cargo run --release --locked -- near > repeat-near.csv
python3 -B analyze.py repeat-easy.csv
python3 -B analyze.py repeat-near.csv
```

Use easy.csv and near.csv as the paired evidence from one executable, with corresponding easy_summary.csv and near_summary.csv. An initial pilot is excluded.

## Workloads and checks

- Each synthetic record is 32 or 512 bytes. The runtime pattern is ID or RequestTimeoutError!. The easy background consists of lowercase letters, digits and punctuation. It lacks the uppercase letters in each pattern. In near mode each complete pattern-sized chunk repeats the literal with its middle byte changed to #. Two-byte near misses thus have the same background across both seeds. Partial tails retain original bytes.
- All-hit workloads insert one match at a pseudorandom valid offset. All-miss workloads leave the background alone. Seeds 17723 and 83129 select the background and offsets. Each method is checked against every generated offset before timing. Other checks cover empty queries, oversized queries, end matches, Unicode boundaries, overlapping duplicates and NUL. Timed batches also verify sums of match offsets plus one, counting absent as zero.
- Four warmup batches per method, then twelve rounds using all six permutations twice. Seed two reverses the permutation order. Samples encompass 64 batches for 32-byte rows or 16 batches for 512-byte rows. Records and queries are prepared before timing. Raw elapsed times are nanoseconds. Summaries report median ns per row and median paired ratios per round within each seed. Values above one favor the denominator. The final column counts rounds where reuse beat Rust.
- Shared local computer, no core pinning. Only two literals and synthetic ASCII backgrounds. No files, decoding, allocations for records, streaming, cold-start overhead or application work are timed. The one-shot API is still called with the same literal in a tight loop. These runs do not establish a reuse crossover threshold or performance on other CPUs.

## Routing implication

For a repeated query, try constructing Finder once per batch. On 32-byte rows with a two-byte query and easy hits, reuse reached 2.76–2.85× Rust, while one-shot memmem::find reached 0.656–0.657×. For a 20-byte query missing in 512-byte records, reuse reached 15.07–15.38× for easy misses and only 2.96–3.45× for near misses. Test on captured traffic with realistic near-match rates before recommending a swap.

## Released files with mixed hits and misses

Run from this directory with a Zuse checkout at commit `8625107d02a58bf1d4f348d763c80fb5f7424ea0`.

```sh
cargo run --release --locked --bin real -- ../../../.. > repeat-real.csv
python3 -B analyze.py repeat-real.csv
```

The reference run is in real.csv and real_summary.csv. The inputs are docs/samples/coverage/api/{io8,order8,text8}-forward.csv and zio/src/lib.rs. Each test takes 2,048 consecutive lines without terminators, starting at the seed modulo the line count and wrapping as needed. Each row is materialized independently before timing. The smaller io8 and zio files repeat within a batch. The two offsets can overlap and are not independent data sources. A naive byte-window scan checks every implementation on every line. Each sample includes 64 batches. One Finder is constructed inside each timed batch. The same warmups, order rotation and analysis apply as above.

| File | Literal | Hits per batch | Reused Finder vs Rust | Per-row memmem::find vs Rust |
|---|---|---|---|---|
| order8 | std | 75–80 | 5.38–5.54× | 0.94–0.95× |
| text8 | append | 672 | 8.17–8.23× | 1.88–1.93× |
| io8 | zio | 726 | 5.01–5.03× | 0.80–0.81× |
| zio source | self | 330 | 4.38–4.42× | 1.16–1.24× |

Finder beat str::find in 96 of 96 paired timing rounds on these files. These are short, repetitive benchmark CSV and source lines already in memory. No production traces were used. Absolute zio times varied noticeably across the two offsets. File loading, line splitting and UTF-8 validation are excluded.
