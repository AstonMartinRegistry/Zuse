# Measuring automatic selection with packaged zsystem

The private six-program suite at dd940a5 ran on an Intel Xeon Platinum 8488C (EC2 c7i.4xlarge) with Rust 1.100.1. Zuse [2715a6f](https://github.com/bleuclid/zuse/commit/2715a6f) supplies the selector and the library. We kept the [previous build and timing protocol](../selected-six-b41b11c/METHODS.md) and changed the allocation candidate and selection policy.

## Compared builds

| Label | Configuration |
|---|---|
| stock | Archived System allocator release, checked against the original executable hashes |
| static | Existing Zuse integration before the four new alternatives |
| forced | Previous direct-mode configuration in the runtime routing binary |
| direct | Same four alternatives compiled directly, including fused ASCII conversion |
| reuse | Direct alternatives with packaged zsystem for allocation |
| selected | Binaries chosen automatically before final timing |

The allocation candidate uses `RecordBuffers::new(4096)`, `zuse::itoa::push` and `zuse::zsystem::increment`. The time for building strings, transforming records and counting words is included alongside tree construction, allocation churn and messages across threads. Both alternative string paths matched the original on 128 seeds at seven sizes each.

Four programs have alternatives. Classic Rust compares top-100 selection with partitioning an index vector. Huffman compares one histogram with four interleaved tables. HTTP compares in-place percentile selection with zstats for large inputs. Ray queries and generics require every layout and key type, so their Zuse configurations repeat the same binaries. Timing differences on those two programs illustrate measurement variation.

## Selection before final timing

The published cargo-zuse source was compiled offline using a standalone manifest with serde_json 1.0.157. A feature-gated launcher executes each separately optimized binary to preserve BOLT training. Timing for selection includes that launch. Each choice uses ten alternating pairs on the training input against static Zuse. The fastest qualifying candidate must qualify again on the smaller instruction-counting input. That input differs from training but can overlap the full evaluation data, especially for HTTP.

The paired-v2 rule accepts a median gain of 3% with at least eight wins in ten pairs. It also accepts a gain of 0.5% with at least nine wins and at least a 0.25% gain in three of five pairs in each execution order. The baseline stays in place when confirmation fails. No final measurements enter selection.

## Final run

The original workload driver invokes the chosen binaries directly. Each program runs a warmup per configuration and 12 measured rounds with rotated and reversed orders on three fixed CPU pairs. HTTP uses 500 warmups and 2,000 timed requests per run at concurrency one. Server setup falls outside that request window.

Each score is the geometric mean of six ratios of medians. The paired bootstrap resamples rounds 5,000 times within each program. Intervals describe timing variability on these inputs and binaries, excluding build and hardware variation. The original private benchmark is needed to rebuild the applications. Run `python3 report.py` here to check the saved decisions, hashes, checksums, timing order and results.
