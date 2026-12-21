# Phase two measurements

Run one query when a dashboard needs both percentiles and top rows from the same u32 batch. The packaged path is experimental. These numbers are for Apple Silicon, rustc 1.100.1, release settings and a local development build. They are throughput ratios for specific operations. Do not extrapolate to whole applications.

## Dashboard

[Source](../../../examples/combined.rs) · [Seed 16421](16421.csv) · [Seed 86413](86413.csv)

Inputs are pre-split endpoint names and two-decimal amounts. Every method returns owned totals, exact nearest-rank p50/p95/p99 and the original indices of the top ten values, preserving ties. The [original experiment](../combined/) describes the baseline algorithms. All methods run in one binary. Stock uses owned entries and full stable sorting. Tuned Rust uses borrowed probes, partitioned indices and in-place suffix selection. Phase one and phase two share decimal parsing and aggregation. Only phase two calls `zstats::percentiles_with_top`. The phase-one comparison isolates the cost of combining the two queries.

Each number is the range of two medians, one per seed, of control time divided by phase two time. Above 1 favors phase two. All outputs were matched before timing. Each dataset has 24 rounds with rotated and reversed ordering. Include allocations and destruction. Exclude data generation, field splitting, display and I/O. The seeds vary amounts. Ordered cases are deterministic.

| Rows | Keys and values | vs stock | vs phase one | vs tuned Rust |
|---:|---|---:|---:|---:|
| 32 | 8 recurring | 1.655–1.661× | 1.251–1.268× | 1.138–1.168× |
| 32 | Unique | 1.332–1.348× | 1.097–1.153× | 1.049–1.067× |
| 64 | 16 recurring | 1.655–1.736× | 1.087–1.112× | 1.074–1.085× |
| 512 | 16 recurring | 2.016–2.034× | 1.021–1.047× | 1.014–1.018× |
| 513 | 16 recurring | 2.014–2.081× | 1.056–1.064× | 1.028–1.034× |
| 513 | Unique | 1.414–1.439× | 1.020–1.031× | 1.078–1.079× |
| 24,576 | 64 recurring | 2.755–2.840× | 1.098–1.099× | 1.117–1.118× |
| 24,576 | Unique | 1.155–1.181× | 1.013–1.015× | 1.115–1.143× |
| 24,576 | 64, four values | 2.211–2.253× | 1.023–1.090× | 1.117–1.201× |
| 24,576 | 64, full u32 range | 2.336–2.353× | 1.045–1.049× | 0.974–1.001× |
| 24,576 | 64, ascending | 2.113–2.182× | 1.055–1.090× | 1.130–1.137× |
| 24,576 | 64, descending | 2.062–2.114× | 1.005–1.012× | 1.144–1.151× |
| 24,576 | 64, skewed keys | 2.857–2.907× | 1.098–1.120× | 1.154–1.171× |
| 24,576 | 64, one extreme outlier | 2.648–2.672× | 1.275–1.281× | 1.063–1.078× |

Keep tuned Rust for the wide-range case and when gains are within noise. The 24,576-row recurring-key case beat tuned Rust in 46 of 48 paired rounds. The unique-key comparison with phase one is below the 3% adoption threshold.

Small batches use a fixed 64-entry array. Sorted data can be indexed directly. Compact inputs share up to 65,536 heap counters. For wide ranges, up to four ordered percentile requests and up to 16 top rows use a copy of the values and a small ordered list of indices. Other inputs can fall back to the separate APIs. Test actual data, including changing key distributions, before adopting.

## Paths and JPEG

[Controls](src/main.rs) · [First run](control-16421.csv) · [Second run](control-86413.csv)

The path runs replay 400 repository paths and 91 separate paths from the [original comparison](../router/globs/). Both runs use the same paths, with patterns compiled outside timing. Every path's result or ordered list of matching rule IDs must agree. No directory walking is measured.

- Runtime `*.rs` matched 20.34–30.17× as fast as glob 0.3.4. A hard-coded `ends_with` was much faster still. Zuse reached only 0.139–0.152× its throughput. Prefer the standard method for known literals.
- For `*src/*`, Zuse reached 16.95–27.27× vs glob and 0.420–0.491× vs literal `contains`. For `src/*`, it reached 0.928–1.135× vs glob. The general fallback reached 0.935–1.014×. No general speedup.
- For eight compatible rules, globset 0.4.22 through the Zuse re-export reached 10.31–14.24× vs checking each glob individually. This is upstream performance. Unicode wildcards and braces have different semantics. Windows uses glob for single patterns and was not tested.

JPEG tests compare owned, byte-identical RGBA8 pixels and dimensions against image 0.25.10. Both paths use zune-jpeg. Input generation is outside timing. Direct output with strict decoding and size limits reached 1.097–1.105× on 256×193 tiles, 1.174–1.182× on 257×193 grayscale and 1.892–1.895× on 8×8 RGB. The 257×193 noise case reached 0.984–1.044×. Tiles repeat across runs. The generated colors vary by seed for the other cases. No guarantee extends to malformed streams, every subsampling mode or metadata. The output limit does not bound decoder scratch memory.

## Reproduce

Run from the root. Use an idle machine. The controls are a separate Cargo project so the reference image library stays outside the Zuse package dependency graph.

```sh
cargo build --locked --release --example combined --features zmap,ztext,zstats,zsort
cargo build --locked --release --manifest-path docs/samples/phase-two/Cargo.toml
for seed in 16421 86413; do
  target/release/examples/combined "$seed" --phase2 > "/tmp/$seed.csv"
  docs/samples/phase-two/target/release/phase-two-controls "$seed" > "/tmp/control-$seed.csv"
done
python3 docs/samples/phase-two/report.py /tmp/{16421,86413,control-16421,control-86413}.csv
```

With no arguments the report reads the recorded CSVs and prints median ratios and win counts. Use different seeds and a fresh build for confirmation.
