![Crates](../art/crates.svg)

# zstd · Zstandard compression

**Third-party** · Zuse benchmarks this independently maintained dependency. [Attribution](../NOTICE.md)

**Third-party crate**　 /　 [Rust bindings](https://crates.io/crates/zstd)　 /　 [Zstandard](https://github.com/facebook/zstd)

**3.46–3.50×** for full-frame decoding with [zstd 0.14.5](https://crates.io/crates/zstd/0.14.5) against [ruzstd 0.9.1](https://crates.io/crates/ruzstd/0.9.1) on Apple Silicon. Both are third-party crates. Zuse supplies the benchmark and routing guidance.

**When to use it**

Test zstd when decoding many small Zstandard frames and native dependencies are acceptable. Keep ruzstd when pure Rust is required.

## Matched comparison

We compressed each file once at level 3 and gave both decoders the same bytes. Both reconstructed the original contents. The benchmark includes creating a fresh streaming decoder for each frame, reading into a reusable output buffer and checking for end of frame. Compression, file I/O, output allocation and byte comparisons are outside the timer.

| Input | Forward | Reverse |
|---|---:|---:|
| Cargo lockfile | 3.76× | 3.71× |
| Rust source | 3.33× | 3.30× |
| CSV | 3.20× | 3.16× |
| JSON Lines | 3.84× | 3.82× |
| SVG | 3.44× | 3.37× |
| Geometric mean | **3.50×** | **3.46×** |

Each cell is the median of 24 paired ratios of ruzstd time divided by zstd time after two warmups. The second run reversed file order and which decoder went first. zstd won all 240 pairs on this machine. Inputs ranged from 6,987 to 115,479 uncompressed bytes. Large streams, reused decoder contexts, dictionaries and compression speed were outside this test.

## Reproduce

[Source](../docs/samples/router/zstd/src/main.rs) · [Forward timings](../docs/samples/router/zstd/forward.csv) · [Reverse timings](../docs/samples/router/zstd/reverse.csv)

Run from the repository root with Rust and a native C toolchain. The recorded run used Rust 1.100.1 and zstd-sys 2.2.0 with Zstandard 1.6.0. The following commands preserve the checked-in samples.

```sh
cd docs/samples/router/zstd
python3 report.py
cargo run --release --locked
cargo run --release --locked -- reverse
```
