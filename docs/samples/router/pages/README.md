# Stable page selection on read-only u64 keys

Rust 1.100.1, Mac ARM64, release defaults. The local dependency points to the repository root. Tested at 8625107d02a58bf1d4f348d763c80fb5f7424ea0. The src/sort.rs SHA256 was f90587aa8229d0574e94604f1760ca3427a796bf349d65017eed66ebdb820876.

```sh
cargo build --release --locked
target/release/router-pages 4138 > first-new.csv
target/release/router-pages 90371 > repeat-new.csv
target/release/router-pages 4138 --nearest > tail-new.csv
target/release/router-pages 90371 --nearest > tail-repeat-new.csv
python3 report.py first-new.csv repeat-new.csv tail-new.csv tail-repeat-new.csv
```

results.csv and repeat.csv are the original forward comparison before adding the optional nearest mode. nearest.csv and nearest-repeat.csv are the follow-up, with the same seeds respectively. Compare within a run. Each row times four methods once on identical fresh 50,000-element input. A full stable key sort establishes exact expected indices before timing. All comparisons include original index as the tie-breaker. Each output vector is checked for exact equality outside the timer. Temporary allocations, conversions and scratch destruction are timed, result destruction excluded.

* zsort calls Zuse page_by directly.
* itertools 0.14.0 uses k_smallest_relaxed(offset + limit) on (key, index) then skips offset.
* prefix uses Rust select_nth_unstable and sorts the prefix of (key, index) before slicing.
* window uses a second selection where needed and sorts only the requested page of (key, index).
* --nearest changes only the deep itertools and window cases. It selects the largest 5,000 pairs in reverse order and reverses output for itertools. Rust partitions the lower boundary first then selects the upper boundary on the suffix. Prefix remains the original forward baseline.

Wide keys use xorshift64 and tied keys use its low four bits. Each case has 4 warmups then 24 measurements, rotating a balanced four-order sequence. Data generation and verification are untimed. Report shows median microseconds and median paired ratios of Zuse time divided by competitor time, followed by competitor wins. Higher than one favors that competitor. Synthetic distributions and local machine noise limit generalization. No conclusion about sorted inputs, arbitrary comparators or allocation peaks.
