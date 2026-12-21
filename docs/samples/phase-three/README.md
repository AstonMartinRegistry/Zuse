# Phase three · source studies and benchmarks

Four experimental Rust implementations combine techniques found in earlier crate screens. Each exposes one narrow operation under [the optional phase3 feature](../../USAGE.md#phase-three-research). The [routing layer](../../ROUTING.md) uses these measurements to prioritize comparisons and selects implementations after local calibration. All four have losing workloads.

## What held up

Each range spans the three recorded runs on one ARM64 Mac with Rust 1.100.1. The comparison uses the fastest eligible control measured for that input in that run. A value below 1 means Zuse took longer.

| Operation | Input | Paired speedup | Fastest control | What limits it |
|---|---|---:|---|---|
| [Sort bytes](sort/) | 83-byte rows with runs of 11 equal bytes | **3.30–3.48×** | voracious_radix_sort 2.1.12 | Synthetic. With 277-byte rows and runs of nine it fell to 0.69–0.71×. Twelve-byte random rows reached only 0.23–0.24× against blazing-radix. |
| [Sort bytes](sort/) | 197-byte rows with runs of 19 | **3.20–3.40×** | blazing-radix 0.1.0 | Above 16 runs the compression attempt can add overhead. Uniform random 4 KiB rows were 0.91–0.92× against voracious_radix_sort. |
| [Validate UTF-8](utf8/) | Printable ASCII fields of 8–32 bytes | **1.92–2.01×** | smoothutf8 0.2.3 | Multilingual fields at those lengths reached 0.88–0.94×. Boolean result only. Already valid Rust strings need no validation. |
| [Search literal sets](search/) | 16 patterns on the forward and reverse timing traces | **1.18–1.20×** | daachorse 5.1.0 | Reused dictionary, first hit only. Excludes setup and up to 64 KiB of table storage plus entries. The collision case was near parity with Aho-Corasick. |
| [Append decimal lines](decimal/) | Small round IDs from the timing traces | **1.255–1.258×** | itoap 1.0.1 | Requires LF and a reused String. The time column reached 0.91–0.93× and full-width u32 values 0.77–0.78×. |

The [complete results](results.csv) include every loss and the control selected in each run. A total of 33 of 92 cases met both screening criteria in each of three runs, at least 1.03× median paired speedup and at least 75% strict wins. Seven were sort cases, seven search, sixteen validation and three formatting. Related input sizes and both trace orders count separately. This is a workload screen on one machine. It cannot predict whole-program performance or establish a universal fastest crate.

## How the team iterated

The discovery queue stayed closed. Three agents and a supervisor grouped earlier findings by operation, read implementation sites, wrote independent candidates and reviewed gaps. Parallel source work was separated from serial timings. The first sorter lost badly on broken runs and descending rows. The revised sorter verifies the run structure and detects reverse order. Variable-length decimal copies lost to itoap, so the next version used fixed-width copies including LF. Longer loops reduced timer sensitivity on early UTF-8 rejection. An adversarial dictionary exposed a search slowdown, leading to a collision fallback and another test around the packed-search cutoff.

The [archive inventory](sources.csv) covers 415 queue records with 411 distinct pinned packages and 5,293 Rust files. It includes losing and untimed entries. Registry archive checksums were verified. Automated scans recorded source signals such as word operations, allocation, byte searches and lookup tables. They skipped build scripts and conventional test, example, benchmark and fuzz paths. Signals are leads. The detailed reviews cover selected winning techniques and competing implementations. Queue versions may differ from comparison versions. Use each benchmark's Cargo.lock for the actual controls.

- [Text, paths, search and parsing](text-review.md)
- [Data structures, numeric kernels and concurrency](data-review.md)
- [Codecs, image processing and sorting](codec-review.md)
- [Numbers, dates and records](numeric-review.md)

## Reproduce

Run the following from this directory. The report reads the checked-in raw observations. The second command builds the four isolated projects and writes new measurements to a fresh directory.

```sh
python3 -B report.py | cmp - results.csv
bash rerun.sh
```

Each harness checks output against a reference before recording results or checks every timed batch afterward. It varies method order and reuses storage where described. For each case and seed, select the independent control with the lowest median elapsed time. Divide its elapsed time by the candidate time in each matched round and take the median of those ratios. Count a win only when the candidate used less time. The diagnostic raw pair index is excluded. The UTF-8 control set includes the same fallback without the short ASCII path. The timing programs compile the candidate files directly, so application inlining, dependency features and allocation costs can change the outcome.

The confirmation seeds were 6178739 for sort, 527 for UTF-8, 76201 for search and 46227 for decimal. The confirmation used a separate build tree. Synthetic seeds vary generated data. The path lists and timing traces come from existing files and repeat. Test independent application inputs, malformed data and cold setup before deployment.

## Full rerun

A [second pass](repeat/results.csv) ran the same three seeds from the rerun script. **32 of 92** cases met both criteria on all six measurements. The 16-byte fixed ASCII case fell to 14 wins in 20 rounds once. Treat this as a repeatability check on the same data. Across both passes the 83-byte clustered sort measured 3.30–3.48×, variable ASCII 1.89–2.01×, 16-pattern trace search 1.18–1.20× and round ID formatting 1.249–1.258×. Recompute the second pass with `python3 -B report.py repeat | cmp - repeat/results.csv`.
