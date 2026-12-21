![Algorithms](../art/algorithms.svg)

# zstats · Rank queries

**Zuse** · Zuse supplies this implementation. Compare it against the named baseline on your inputs. [Attribution](../NOTICE.md)

[Latest review](../docs/samples/selected-six-7229113/#component-measurements) · **1.119–1.144× · three percentiles** · **13.45–13.77× · 128 narrow-range ranks on Mac**

**Library**　 /　 [Index](../docs/INDEX.md)　 /　 [Verification](../docs/VERIFY.md)

| Workload | Original study | Rust baseline |
|:--|--:|:--|
| [p50, p95 and p99](#application-measurements) on 16,384 recorded request times | **1.09–1.13×** | Copy and use `select_nth_unstable`, median first |
| [128 evenly spaced ranks](#when-counting-wins) on 300,001 synthetic values in a narrow range | **7.73–7.84×** | Copy and fully sort with `sort_unstable` |

The larger ratio compares counting with a full sort. The three-percentile test compares two methods that both avoid a full sort.

**When to use it**

Compute p50, p95 and p99 together when you need a few exact percentiles from the same sample.

A rank is a position in sorted order. The median (p50) is the halfway point. About 95% of recorded requests finished within the p95 time and 99% within the p99 time. Calculating all three took 33–34 microseconds with zstats and about 37 microseconds with optimized Rust. This saves a few microseconds of reporting work per batch. The requests have already finished.

One rank copies and selects. For multiple ranks the algorithm checks the actual span, uses heap counters for compact ranges and avoids repeatedly selecting from one crowded bucket. It keeps duplicate ranks in request order. The clustered entry point shares this logic.

### When counting wins

**When to use it**

Count values when you need many exact percentiles and the integers span a narrow range.

The test used 300,001 synthetic readings spanning 4,096 possible values. The selector counts occurrences of each value and walks those counts to find the requested ranks. With the same range and three random seeds it reached [7.80×](../docs/samples/rank-33437.txt), [7.84×](../docs/samples/rank-71983.txt) and [7.73×](../docs/samples/rank-349983.txt) against full sorting. A different data distribution can favor ordinary selection. In a web handler computing two percentiles, the margin over median-first Rust selection was only 0.6–1.5%.

On three fresh runs of that synthetic case, copying and sorting took 2.80–2.86 ms. The adaptive selector took 0.36–0.38 ms. Counting directly took 0.24–0.25 ms when the code first had to find the range and 0.14–0.15 ms with known bounds. When the range is small and the ranks arrive in order, benchmark simple counting first. [Timing samples](../docs/samples/counting.json).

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
