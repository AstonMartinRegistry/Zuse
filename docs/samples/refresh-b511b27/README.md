# Benchmark refresh · Zuse b511b27

This directory keeps the original six-program suite separate from a synthetic workload that exercises all four new routes together. The test programs use fixed inputs or seeded data. These results do not predict general Rust performance.

## Results

**1.459× stock by elapsed time** across the six applications, equivalent to 31.5% less time on a geometric-mean basis. The previous version reached 1.458× in the same run. The current advantage of 0.09% is within timing noise. A paired bootstrap interval for the current-to-previous speed ratio spans 0.9981–1.0033×. Classic Rust improved by 1.66% over the previous integration, below the usual 3% threshold.

| Workload | Tuned vs stock | Previous vs stock | Current vs stock | Current vs previous |
|:--|--:|--:|--:|--:|
| Allocation | 1.312× | 1.303× | 1.302× | 0.999× |
| Ray queries | 1.170× | 1.167× | 1.167× | 1.000× |
| Classic Rust | 1.452× | 1.433× | 1.457× | 1.017× |
| Generics | 1.143× | 1.146× | 1.144× | 0.998× |
| Huffman | 1.101× | 1.098× | 1.095× | 0.997× |
| HTTP | 2.220× | 3.498× | 3.482× | 0.996× |
| **Geometric mean, elapsed time** | **1.356×** | **1.458×** | **1.459×** | **1.001×** |
| **Geometric mean, CPU cycles** | **1.438×** | **1.564×** | **1.567×** | **1.002×** |

All three optimized builds passed 106 tests each. All 288 timed measurements matched the original checksums. The current integration reached 1.076× tuned throughput overall by elapsed time. Most of this advantage came from HTTP. [Suite scores and intervals](suite.txt) · [Raw records](ec2/)

## Original suite

The EC2 run uses the private benchmark dd940a5, Rust 1.100.1 and Intel Xeon Platinum 8488C. Stock is the archived baseline with Rust System. The other binaries were rebuilt on the same instance. Tuned uses the earlier hand-tuned Rust control. Previous reconstructs the historical numeric-page integration with the original patches. Current uses b511b27 with the original numeric-page application layout, current stable selection routines, in-place partial selection, borrowed aggregation, integer formatting through itoa, median selection, the compatible Huffman decoder changes and both JSON patches applied to serde_json 1.0.157. Its patched source matched the packaged parser source. The current build omits the retired macro patch. Both the integration and the control are benchmark builds.

Each optimized arm uses the same Linux build recipe with mimalloc, fat LTO, one codegen unit, x86-64-v3, LLVM inline threshold 1000, static relocation and separately trained BOLT layout. These binaries use research settings, including disabled PIE. They should stay isolated from production. Compiler, layout and source changes are measured together. The executable hashes and checksums are included in the timing records. The private suite has no matching batch operations for all four new runtime routes. This comparison does not establish a routing gain.

Each of three workers measured two programs on one fixed physical core and its sibling. There was one warmup per arm and 12 measured rounds per program, rotating four arms and reversing order after each cycle of four. The server used 2,000 measured requests with 500 warmups per sample. Wall time includes launcher overhead for batch jobs and the request window for the server. The suite score is the geometric mean of six ratios of per-program medians. The bootstrap interval resamples complete paired rounds within each program 5,000 times. It captures timing variation for these particular binaries and workloads only.

## Routing results

These measurements are separate from the six programs. On the regular synthetic telemetry input the adaptive path beat the tuned control in all 150 paired rounds per machine. It selected the Zuse byte sorter, UTF-8 validator and integer writer, keeping daachorse for search.

| Machine | Adaptive vs straightforward Rust | Adaptive vs tuned | Setup | Estimated break-even vs tuned |
|:--|--:|--:|--:|--:|
| Apple Silicon ARM64 | 5.324–5.396× | 2.529–2.570× | 126–146 ms | 151–178 batches |
| EC2 x86-64 | 4.618–4.679× | 1.894–2.092× | 117–119 ms | 184–220 batches |

These are ranges of five median paired ratios. Break-even divides one-time setup by median paired time saved per batch, rounded up. The speedups depend on repeated runs of equal bytes and many batches. The tuned path was roughly competitive on mixed or random rows. On the Mac, the unguarded combination reached only 0.910–0.935× tuned throughput after a shift to small random rows and wide numbers. The application guard brought that case to 0.989–1.009×. It was too conservative for wide numbers alone. With runs still present, the unguarded version reached 2.400–2.447× tuned on the Mac and 1.849–2.002× on EC2, while the guard selected the tuned implementation. Test separate routing decisions for the dashboard and byte processing before relying on this classifier.

[Full telemetry and individual route results](trials.txt) · [Dashboard and controls](dashboard.txt)

The standalone dashboard on the Mac reached 2.771–2.805× against stock and 1.108–1.115× against tuned Rust on 24,576 rows and 64 recurring keys. Full-range values lost at 0.963–0.979× vs tuned. Individual route trials reached 3.876–3.944× on clustered byte sorting, 1.223–1.237× on short ASCII and 1.174–1.182× on the separate 16-pattern synthetic search. The small integer result was inconclusive.

## Combined telemetry trial

The [program](src/main.rs) generates 4,096 records per batch in memory. It validates labels, searches for 16 literals, sorts the reading bytes within each row, writes unsigned IDs with LF, parses two-decimal readings, sums by sensor, computes p50/p95/p99 and returns the top ten original row indices with stable ties. Input generation and I/O are excluded. Outputs include all arrays, strings, maps and indices. Every method must return the same output before timing.

| Arm | Work performed |
|:--|:--|
| Stock | Standard Rust, per-pattern byte windows, formatting, full sort and owned map entries |
| Tuned | voracious_radix_sort 2.1.12, smoothutf8 0.2.3, daachorse 5.1.0 and itoap 1.0.1 with borrowed probes and partial selection |
| Routes | The four calibrated batch routes over those controls with the tuned dashboard |
| Combined | Batch routes plus Zuse fixed decimals, zmap and zstats |
| Adaptive | An additional application-level Route compares tuned with combined on two calibration batches and selects by sampled row layout and decimal width |

Three [pilot](pilot/) runs revealed a loss after input changes. The five subsequent seeds in [final](final/) and [linux](linux/) test the application-level check. This check is example code in the benchmark. It is not a new default for other applications. Each seed has two calibration batches disjoint from the timed batch, 30 measured paired rounds and four calls per timing. The order rotates and reverses. Warm ratios exclude the one-time setup shown separately. Setup includes calibration of the four routes and the application-level check. The shared baseline search dictionary is built before setup.

Regular uses 83-byte rows with runs of 11, ASCII labels, small IDs and narrow values. Shift uses 12-byte random rows, mostly Chinese status values, full-width IDs and wide values. Mixed changes every third record. Random breaks up runs while retaining row width. Wide changes only the numeric distribution. Synthetic records favor distinct operations and hold no assumed weight in the six-program suite.

## Reproduce the public tests

From this folder use a fresh output directory and the locked release build. Compare fresh results separately from the checked-in measurements.

```sh
cargo build --release --locked
for seed in 872301 542099 280351 145939 615217; do
  target/release/zuse-telemetry-trial "$seed" > "/tmp/telemetry-$seed.csv"
done
python3 -B report.py
python3 -B analyze_suite.py
python3 -B ../phase-two/report.py dashboard/*.csv
```

The [dashboard rerun](dashboard/) used the root combined example compiled with all features and the separate phase-two controls for path matching and JPEG. The [independent routing rerun](routing/) used the original routing trial. Seeds were 43763, 91852 and 36527. These are separate tests and their ratios cannot be multiplied. The original six-program private sources are not distributed.
