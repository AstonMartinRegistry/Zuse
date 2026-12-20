![Algorithms](../art/algorithms.svg)

# zstats · Rank queries

**Library**　 /　 [Index](../docs/INDEX.md)　 /　 [Verification](../docs/VERIFY.md)

**Hold · 0.067× worst case** · Baseline — Rust sort_unstable for multiple ranks.

**Real-world example**

A monitoring dashboard computes p50, p95 and p99 from one latency sample. Keep standard sorting until the rank regressions are resolved.

A 128-rank case took 15× as long as standard sorting.

For example, a counter with a known 0–999 ms range can use one bin per millisecond in a test of `nth_many_bounded`. The general and clustered implementations have triggered stack overflows on small threads. Keep them out of production.

[Implementation](../src/stats.rs) · [Standard-library comparison](../scripts/offset.rs) · [Results](../docs/BASELINES.md). When many ranks fall into a single large bucket the algorithm can repeatedly scan that bucket. The narrow histogram also needs 32 KiB of stack space.

```text
░░▒▒▓▓██    ZSTATS
```
