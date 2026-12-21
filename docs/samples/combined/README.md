# Four Zuse features in one dashboard workload

A dashboard receives pre-split endpoint names and two-decimal values. It needs owned totals by endpoint, p50/p95/p99 and the indices of the ten largest values in stable order. This benchmark includes parsing, allocation, aggregation, selection and dropping the results. It excludes input generation, field splitting, I/O and display. It tests one synthetic application on Apple Silicon using Rust 1.100.1 in release mode.

[Runnable example](../../../examples/combined.rs) · [Seed 6389](6389.csv) · [Seed 9511](9511.csv) · [Analysis](report.py)

## Results

Each cell shows the range across two seeds of the median paired control time divided by the combined time. Above 1 means combined was faster. These measurements are preliminary and workload-specific.

| Rows | Distinct keys | vs straightforward Rust | vs existing Zuse APIs | vs tuned Rust |
|---:|---:|---:|---:|---:|
| 32 | 8 | 1.288–1.354× | 1.420–1.421× | 0.907× |
| 32 | 32 | 1.199–1.241× | 1.191–1.225× | 0.939–0.951× |
| 64 | 16 | 1.412–1.445× | 1.454–1.455× | 0.930–0.932× |
| 512 | 16 | 1.872–1.927× | 1.766–1.773× | 0.953–0.961× |
| 513 | 16 | 1.862–1.925× | 1.772–1.794× | 0.939–0.950× |
| 513 | 513 | 1.354–1.439× | 1.315–1.390× | 1.057–1.063× |
| 24,576 | 64 | 2.586–2.588× | 1.979–1.993× | 1.011–1.018× |
| 24,576 | 24,576 | 1.118–1.148× | 0.989–1.022× | 1.095–1.118× |

Keep the tuned implementation on small repeated-key batches. At 24,576 rows with 64 keys the difference against tuned Rust falls below the 3% adoption threshold. All-unique large batches show no reliable improvement over existing Zuse. Confirm any adoption on independent production-shaped inputs.

## Methods

- Straightforward Rust splits the decimal, checks digits, parses the two parts, allocates an owned key on entry and fully sorts stable indices once for all ranks and top results.
- Existing Zuse uses the same parsing and map, then calls the unchanged `stats::nth_many_u32` and `sort::page_by` APIs. All methods run in the same binary.
- Combined uses `ztext::parse_fixed::<2>`, `zmap::sum_by_key`, `zstats::percentiles` and `zsort::page_by`. Aggregation starts with borrowed probes, observes the first 32 keys and reconsiders after each 512-key block.
- Tuned Rust uses the split decimal parser, borrowed key probes, in-place selection on disposable values and a partitioned index vector with index tie breaks. Both tuned and combined reserve at most 512 map entries up front.

The fixture cycles through keys in a deterministic permutation. The seeds change amounts, not key order. Values span 0.00–40.95. Outputs are checked for exact equality before 24 rotated rounds. The 32-row case averages 512 calls per round. Each other case times one call per method per round. No unrelated benchmark ratios enter the table.

## Reproduce

Run from the repository root on an idle machine. Use fresh seeds to test generalization.

```sh
cargo build --release --locked --example combined --features zmap,ztext,zstats,zsort
target/release/examples/combined 6389 > /tmp/zuse-6389.csv
target/release/examples/combined 9511 > /tmp/zuse-9511.csv
python3 docs/samples/combined/report.py
```

The analysis script reads the checked-in CSVs. For a fresh run, copy the script beside the new CSVs in a separate directory and run it there.
