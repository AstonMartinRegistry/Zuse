# LZ4 block decoding with two released crates

**Third-party comparison** · On Apple Silicon the Rust lz4 1.28.1 bindings to liblz4 1.10.0 reached **1.13–1.30×** the throughput of lz4_flex 0.11.7 on identical raw blocks. Both use reusable output slices. Zuse provides the benchmark. Its optional zlz4 feature re-exports lz4_flex only.

| Input | Chunk bytes | Forward | Reverse |
|---|---:|---:|---:|
| CSV | 128 | 1.302× | 1.291× |
| CSV | 4096 | 1.127× | 1.144× |
| Paths | 128 | 1.245× | 1.247× |
| Paths | 4096 | 1.232× | 1.238× |

[Source](src/main.rs) · [Forward](forward.csv) · [Reverse](reverse.csv)

Rust 1.100.1 in release mode. The benchmark encodes the [paths](../globs/paths.txt) and [CSV](../valid/confirm.csv) with lz4_flex. Before timing each arm it checks decoded length and bytes. Each process discards two warmups and alternates order over 24 measured pairs per case. The second process reverses the input and starting decoder order. Each result is the median of paired lz4_flex time divided by lz4 time.

Use the native bindings only when native dependencies are appropriate. This trial covers valid warm blocks with known output sizes. It excludes file I/O, allocation, frames, dictionaries and malformed data. Results apply to these pinned versions.

From the repository root run

```sh
python3 scripts/public_baselines.py
cd docs/samples/router/lz4-paired
cargo run --locked --release
cargo run --locked --release -- reverse
```
