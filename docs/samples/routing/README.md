# Local routing on held-out batches

[Source](src/main.rs) · [Seed 149](149.csv) · [Seed 660](660.csv) · [Seed 723](723.csv) · [Report](report.py)

For each operation the caller supplies a released implementation. Zuse checks output equality and runs paired trials on two different batches. We then compare the resulting route against calling the same control directly on a third batch. A fallback still pays for dispatch. A route never sees the third batch during calibration.

| Batch | Control | Candidate chosen | Routed speedup | Rounds won |
|:--|:--|--:|--:|--:|
| 512 byte rows, width 83, repeated groups of 11 | voracious_radix_sort 2.1.12 | 3/3 | **3.905–3.974×** | 72/72 |
| Same route, rows of 12 bytes | voracious_radix_sort | 0/3 | 0.998–1.002× | 37/72 |
| 4,096 printable ASCII fields of 8–32 bytes | smoothutf8 0.2.3 | 3/3 | **1.221–1.234×** | 71/72 |
| Same route, repeated Chinese text | smoothutf8 | 0/3 | 1.000–1.004× | 39/72 |
| 16 literals on 4,096 short synthetic records | daachorse 5.1.0 | 3/3 | **1.165–1.171×** | 66/72 |
| 16,384 integers below 1,000 with LF | itoap 1.0.1 | 2/3 | 0.983–1.043× | 48/72 |
| Same route, full-width values | itoap | 0/3 | 0.997–1.002× | 38/72 |

The decimal result is inconclusive. Keep itoap unless your own confirmation passes. The tiny-row comparison measures the cost of keeping the supplied control. A separate [raw sort experiment](../phase-three/sort/) found blazing-radix faster for tiny rows. The router cannot choose an alternative the caller did not supply.

Each seed ran on the same ARM64 Mac with Rust 1.100.1 in release mode. The data is synthetic. The Chinese and tiny fallback inputs are fixed. Timings include classification, owned output construction and dropping the returned value. Each of 24 paired rounds alternates order and measures 32 batch calls per method. Each ratio is the median within-round baseline time divided by routed time. Ranges span three seeds. A win means strictly lower elapsed time. The table excludes calibration, fixture creation and dictionary setup. Measure those separately before adopting this for short-lived processes. Earlier [direct algorithm comparisons](../phase-three/) used different loops, output ownership and input distributions.

## Reproduce

Run from this directory. Keep new CSVs outside the evidence folder. Timing noise can change the selected route.

```sh
python3 -B report.py
cargo build --release --locked
for seed in 149 660 723; do
  target/release/zuse-routing-trial "$seed" > "/tmp/zuse-routing-$seed.csv"
done
```
