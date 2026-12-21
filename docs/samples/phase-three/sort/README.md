# Ascending byte rows

The API appends a sorted copy of each immutable row into a reusable destination. Equal bytes have no associated record. There is no inter-row sort. The candidate uses a short-row scatter in which each little-endian word computes eight cumulative counts by multiplication. At 255 bytes or fewer the entire sum fits in a byte. Above that it uses four independent u16 histograms up to 65,535 bytes and a native-width histogram beyond. It checks for a sorted prefix and verifies the remaining order on larger rows. A run compressor for rows of up to 1,024 bytes checks each run, packs each value and length, and falls back above 16 runs. Reverse ordering is checked explicitly on long rows. At 256 bytes the final value is inserted after scattering 255. A bounded fill may temporarily overwrite the next bucket within the destination, then rewrites every remaining byte.

## Source review

- Rust 1.100.1 [unstable sort](https://github.com/rust-lang/rust/blob/1.100.1/library/core/src/slice/sort/unstable/mod.rs), MIT or Apache-2.0. The insertion-sort cutoff and natural-run detection motivate the small-slice fallback and explicit sorted case.
- [voracious_radix_sort 2.1.12](https://docs.rs/crate/voracious_radix_sort/2.1.12/source/src/v2/engines/bytes.rs), MIT. The place and count_fill paths separate short rows and use multiple histogram lanes.
- [blazing-radix 0.1.0](https://docs.rs/crate/blazing-radix/0.1.0/source/src/engine.rs), MIT. byte_scatter and byte_kernel separate scatter from grouped counting and reduce repeated-key dependencies.
- [turbosort 0.2.2](https://docs.rs/crate/turbosort/0.2.2/source/src/radix/mod.rs), MIT or Apache-2.0. counting_sort and mark_runs illustrate the cost of rewriting sparse digit runs.
- [tessera-order 0.2.0](https://docs.rs/crate/tessera-order/0.2.0/source/src/engine/order.rs), BSD-2-Clause. confirm_ascending groups comparisons before deciding to exit. Its transitive fearless_simd is locked to 1.3.0 to match discovery.

These are independently implemented techniques. The comparison crates are benchmark-only dependencies. Zuse uses no unsafe code here.

## Reproduce

Run in this directory. The two seeds reproduce the discovery workloads. Choose a different nonzero seed for confirmation.

```sh
cargo test --locked --release
cargo build --locked --release
target/release/phase-three-sort 16392129808733766783 > A.csv
target/release/phase-three-sort 13056237469218048385 > B.csv
```

For each case every method's complete output must match the standard sort before timing. Each of 28 rounds rotates seven methods, reversing each cycle. Each observation covers four complete batches, including copying or direct output generation. Speedup is the median within-round control nanoseconds divided by Zuse nanoseconds. Report each case against the strongest measured method. Tiny, descending, 256-byte, broken cluster and large inputs intentionally stress the strategy switches. The 48-byte cluster shape informed the first design. The second generation adds widths 39, 79, 257 and 3,073 plus clusters of 7, 11, 19 and 9 with incomplete tails. Confirm independently on real data before deployment.
