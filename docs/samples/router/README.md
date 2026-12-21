# Crate map screening runs

Two local runs per experiment on an ARM64 Mac with Rust 1.100.1 and the Zuse implementation from 2c68181. These are preliminary comparisons. No production release or cross-platform ranking follows from them.

## External baselines

Run `python3 scripts/public_baselines.py` from the repository root to check the [Crate Map](../../ROUTER.md) against these measurements. The first-page control uses Rust prefix selection and sorting. The map control uses owned keys with HashMap::entry. The fixed-path controls use globset. The [LZ4 comparison](lz4-paired/) uses two released dependencies. The original Zuse comparisons below are retained for context.

## String keys

[Source](maps/src/main.rs) · [First](maps/results.csv) · [Repeat](maps/repeat.csv)

Count 65,536 shuffled 18-byte keys in owned String maps using equal capacity and the same RandomState per group. Rotate six orders, discard three warmups, record 24 rounds per group and validate every count. Timings include construction and exclude validation and drop. With 128 and 4,096 distinct keys, hashbrown 0.17.2 entry_ref beat zmap in 89 of 96 pairs. The four median paired ratios ranged from 1.196× to 1.246×. With all unique keys it won 33 of 48. Test actual cardinality, an optimized standard borrowed probe and any cost of changing the map type before adopting.

## Byte lines

[Method](readers/) · [Source](readers/src/main.rs) · [First](readers/matched.csv) · [Repeat](readers/repeat.csv)

Across 240 equally weighted rounds on five warm inputs, median competitor time divided by zio time was 1.065× for bstr 1.14.0, 1.421× for linereader 0.4.0 and 1.992× for read_until. All lines fit a 64 KiB buffer. A separate [registry experiment](../../COVERAGE.md) favored bstr at seven bytes.

## Reproduce from here

```sh
(cd maps && cargo run --release --locked > fresh.csv && python3 report.py results.csv repeat.csv fresh.csv)
(cd readers && sh run.sh > fresh.csv && python3 report.py < fresh.csv)
```
