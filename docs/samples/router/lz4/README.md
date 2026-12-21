# Decoding warm LZ4 blocks

**Historical local controls.** The [released decoder comparison](../lz4-paired/) favors the native lz4 bindings on the tested blocks.

Try `lz4_flex::block::decompress_into` when decoding valid raw blocks into reusable output slices. With lz4_flex 0.11.7 it was fastest in 287 of 288 rounds. Both alternatives were small Rust implementations for this experiment. We did not compare another released decoder or the C implementation.

[Source](src/main.rs) · [Paired timings](rounds.csv) · [Analysis](report.py)

| Block size | Speedup vs byte-by-byte forward copies | Speedup vs bulk copies |
|---|---:|---:|
| 128 bytes | 1.62–2.08× | 1.98–3.03× |
| 4 KiB | 2.98–4.55× | 3.83–5.44× |

Each range covers eight medians of paired control time divided by lz4_flex time. The two builds reused the same [10,814 bytes of paths](../globs/paths.txt) and [33,419 bytes of CSV](../valid/confirm.csv). Each file was treated as opaque bytes and compressed in independent chunks using lz4_flex. The last chunk may be shorter. The destination slice exposed either the exact output length or 64 extra writable bytes. The bulk control fills runs at distance one and otherwise extends the available match using copy_within. The forward control copies match bytes in ascending order.

**Limits.** These repeated, warm inputs were measured on ARM64 macOS with rustc 1.100.1, safe encoding and decoding, checked decoding and one release codegen unit. Framing, dictionaries, allocation, encoding and I/O are excluded. Test another released decoder on held-out traffic before deciding. Extra output room coincided with faster 128-byte decoding but slower 4 KiB CSV decoding. Slice sizes ran in fixed order, so avoid inferring a general benefit from padding. Treat bytes past the returned length as scratch space.

## Verify and reproduce

From this directory with Rust, Python 3 and POSIX cksum, check the recorded results and independently verify the decoder outputs.

```sh
python3 -B report.py
cargo run --locked --release -j 1 -- check
```

The checks compare decoded lengths and bytes, test short destinations, and include hand-encoded examples and periodic inputs at boundary sizes. They do not establish malformed-input behavior. The two controls are benchmark code only.

To collect fresh timings, build twice and start at different points in the six permutations of the three methods.

```sh
cargo run --locked --release -j 1 --target-dir target/screen -- measure 18 1000 0 > screen.csv
cargo run --locked --release -j 1 --target-dir target/confirm -- measure 18 1000 3 > confirm.csv
python3 -B report.py screen.csv confirm.csv
```

Each configuration warms up each method for ten whole-file passes before 18 paired rounds. Each timing in nanoseconds covers 1,000 whole-file passes, checking output lengths and exposing the written prefix to black_box. The bundled table stores all three times in one row per round and preserves execution order. Fresh output has one row per method. The analysis checks fixture checksums, block metadata, counts and order before computing the same ratios.
