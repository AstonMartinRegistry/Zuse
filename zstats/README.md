![Algorithms](../art/algorithms.svg)

# zstats · Rank queries

**Library**　 /　 [Index](../docs/INDEX.md)　 /　 [Verification](../docs/VERIFY.md)

**Hold · 0.067× worst case** · Baseline — Rust sort_unstable for multiple ranks.

Keep standard sorting for broad rank requests. A 128-rank case took 15× as long.

Use `nth_many_u32` for repeated ranks, `nth_many_bounded` when a trustworthy small bound is known, and `nth_many_clustered_u32` for tight ranges crossing high bits.

[Implementation](../src/stats.rs) · [Standard-library comparison](../scripts/offset.rs) · [Results](../docs/BASELINES.md). When many ranks fall into a single large bucket the algorithm can repeatedly scan that bucket. The narrow histogram also needs 32 KiB of stack space.

```text
░░▒▒▓▓██    ZSTATS
```
