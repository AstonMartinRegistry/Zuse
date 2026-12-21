![Algorithms](../art/algorithms.svg)

# zstats · Rank queries

**Library**　 /　 [Index](../docs/INDEX.md)　 /　 [Verification](../docs/VERIFY.md)

**7.73–7.84× · 128 ranks in a narrow range** · Baseline — Rust sort_unstable for multiple ranks.

**Real-world example**

A monitoring dashboard requests 128 percentiles from one batch of tightly clustered latency readings.

One rank copies and selects. For multiple ranks the algorithm checks the actual span, uses heap counters for compact ranges and avoids repeatedly selecting from one crowded bucket. It keeps duplicate ranks in request order. The clustered entry point shares this logic.

The old cross-boundary case took 15 times longer than sorting. With 300,001 values across a 4,096-value range the revised code reached 7.80× and 7.84× on the two old seeds, then 7.73× on a new one. A different data distribution can favor ordinary selection. In a web handler computing two percentiles, the margin over median-first Rust selection was only 0.6–1.5%.

### Application measurements

On two sets of 16,384 recorded loopback request times in nanoseconds, p50, p95 and p99 ran **1.089–1.131×** as fast as copying and selecting p50 first, then p95 and p99 from the right partitions. The selector won 47 of 48 paired rounds and used about 34 KB of heap against 66 KB. This is offline analysis of two related traces. For 101 ranks, voracious_radix_sort 1.2.2 was faster. For compact microsecond values, direct counting usually won. [First pass](../docs/samples/latency-C.txt) · [Reverse order](../docs/samples/latency-D.txt).

### Validation

Optimized Linux checks included 113,809 calls per build on 32–256 KiB stacks with and without extra assertions. A further 150,000 randomized arrays matched sorted answers. A separate 100,000 randomized integration cases checked rank selection alongside page selection, integer formatting and owned map keys. A compact histogram can use 2 MiB of heap on 64-bit targets. The bounded API uses adaptive selection after validating values if the bound exceeds the input length or 2²⁰. Large inputs and rank lists can still require proportional space.

[Source](../src/stats.rs) · [Regression tests](../tests/rank_regression.rs) · [Measurements](../docs/BASELINES.md)

```text
░░▒▒▓▓██    ZSTATS
```

### Separate experiment with 101 percentiles

On two new 12,288-sample traces, an experimental selector that groups values in one buffer achieved 2.18–2.55× the speed of voracious_radix_sort 1.2.2 for 101 exact percentiles. This is a research result. It used more memory than the current selector on the larger traces and lost on some synthetic inputs with extreme values. The library still uses the adaptive algorithm described above.
