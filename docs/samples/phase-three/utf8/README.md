# UTF-8 field synthesis

Boolean validation of complete, independent byte slices. Inputs are already in memory. No error offset, normalization, streaming, string conversion or file I/O is timed. Skip validation entirely when the producer already supplies a Rust string.

## Source review

The control versions are pinned in Cargo.lock and all seven downloaded dependency archives matched their SHA-256 checksums. Reviewed the published source files below. No upstream source or lookup tables were copied.

- [smoothutf8 0.2.3](https://docs.rs/crate/smoothutf8/0.2.3/source/src/lib.rs), Apache-2.0. The default verify path (lines 173, 610 and 714) treats very short fields, wide ASCII runs and multibyte tails separately. Its slack API requires additional guarantees. This benchmark uses the ordinary safe API.
- [simdutf8 0.1.5](https://docs.rs/crate/simdutf8/0.1.5/source/src/implementation/algorithm.rs), MIT or Apache-2.0. Lines 214 and 270 show the basic block scan with deferred errors and the compatibility scan for error positions. On Apple ARM, src/implementation/aarch64/mod.rs dispatches inputs below the 64-byte block size to the scalar fallback.
- [ps-simdutf8 0.1.7](https://docs.rs/crate/ps-simdutf8/0.1.7/source/src/implementation/algorithm.rs), MIT or Apache-2.0. Lines 204, 254 and 266 distinguish full-buffer error accumulation from the compatibility path. Its prior warm-file win was against standard Rust. The independent ps alias avoids the shared library name.
- [tpt-simd-text 0.1.1](https://docs.rs/crate/tpt-simd-text/0.1.1/source/src/lib.rs), MIT or Apache-2.0. On AArch64 line 77 routes 32-byte and longer inputs into src/neon.rs. The block_errors routine uses prior bytes and nibble table lookups for continuation errors. Include short multilingual fields where this route can win.

## Second generation

In the pilot, the 8–32 byte ASCII path looked promising, but the scalar fallback lost heavily on multibyte fields. A malformed last byte in 64 KiB also overstated the value of the candidate because it alone checked the endpoint before scanning.

The [Zuse experiment](../../../../src/utf8_candidate.rs) now tests the high bits of overlapping 8-byte words only on fields of 8–32 bytes. Two loads cover 8–16 bytes and four cover 17–32 bytes. Repeated bits do not affect OR, and all loads stay within the slice. Any high bit requires validation of the entire field, including sequences that straddle the loads.

The **guarded** control uses the same backend as the candidate with the short ASCII check removed. Below 64 bytes it uses smoothutf8. From 64 bytes it rejects impossible initial or final bytes and otherwise uses simdutf8 compat to stop on invalid blocks. The **guard** control separately tests Rust’s is_ascii followed by standard validation. For long fields the candidate and guarded control share the same logic, so differences there reflect overhead and measurement variation. An endpoint rejection is no evidence of faster scanning. Dense multilingual input and unpredictable mixtures can still lose due to the added ASCII test.

## Reproduction

From this directory on an idle machine, use the pinned release build.

```sh
cargo test --release --locked
cargo build --release --locked
target/release/zuse-utf8-controls 200 > /tmp/utf8-200.csv
target/release/zuse-utf8-controls 451 > /tmp/utf8-451.csv
python3 report.py /tmp/utf8-200.csv /tmp/utf8-451.csv
```

Pass `--check` after the seed for untimed correctness checks. Unit tests cover every input up to two bytes, every valid Unicode scalar in a short field, byte values at both endpoints, offsets, malformed sequences, isolated corruptions and truncations. All methods must match standard Rust on each field before timing the case.

Each seed covers 46 cases. Even seeds use [repository paths](../../router/globs/paths.txt) and odd seeds [separate crate paths](../../router/globs/held.txt). These reuse prior screening corpora. The fixed sizes include 256 independent fields per shape. Three 64 KiB buffers isolate a single invalid byte at the start, middle or end. Four additional batches contain 4,096 fields each.

- `variable_ascii` samples printable ASCII at 8–32 bytes.
- `variable_languages` inserts a complete phrase or a prefix ending on a character boundary at varying offsets in the same fields. The seeds use disjoint phrase sets covering Thai, Japanese, Portuguese, Greek, Traditional Chinese, Russian, Tamil, Korean, Arabic, Vietnamese and emoji.
- `variable_blend` selects those multilingual fields with 20% probability, otherwise ASCII, and corrupts a random byte with 1% probability.
- `variable_boundaries` samples 30–99 bytes spanning the dispatch thresholds and replaces a random byte with a high-bit byte in about a quarter of fields. Some remain valid.

Each case uses one warmup and 20 measured rounds, rotating the ten methods forward and then in reverse order. All methods use function pointers and receive black-boxed slices. Single-buffer cases use 2,048 repetitions. The report selects the control with the lowest median elapsed time per dataset and prints the median of paired control times divided by candidate times, strict wins, and the paired ratio against guarded. A ratio above one favors Zuse. Keep controls on regressions and confirm on independent production inputs before adoption.
