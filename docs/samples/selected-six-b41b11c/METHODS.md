# How the six programs were compared

The [previous comparison](../routed-six-b511b27/) measured 1.47612× for forced alternatives. This run rebuilds that configuration alongside the new one. The same-run ratio is the primary comparison because stock timing varies from run to run.

## Configurations

| Record | Description |
|---|---|
| stock | Original archived stock Rust release with System |
| static | Zuse integration before adding the four new alternatives |
| forced | Previous 1.476× recipe with the direct mode enabled in the routing binary |
| direct | Same alternative algorithms compiled directly into each program without the mode switch or calibration |
| reuse | Direct paths plus a new allocation implementation that reuses string buffers, appends numbers with Zuse itoa and avoids allocating keys already in the count map |
| selected | Independently measured runs of the exact binaries chosen before final timing |

Allocation compares the original split, uppercase and join with a fused ASCII path and the additional reuse variant. Classic Rust compares top-100 page selection with index partitioning and sorting. Huffman compares single and interleaved frequency counts. HTTP compares in-place percentile selection with zstats on large batches. Ray queries and generics have no alternate here. All Zuse columns use the same binaries for those two programs and preserve all eight layouts and 40 key types. Reuse and direct share binaries outside allocation.

## Procedure

The private Linux suite at dd940a5 ran on an EC2 c7i.4xlarge with Intel Xeon Platinum 8488C and Rust 1.100.1. The optimized builds use the [previous benchmark settings](../refresh-b511b27/#original-suite) and Zuse b41b11c. The worker lacked some unrelated optional packages in its offline index. A standalone Cargo manifest built the unmodified cargo-zuse source with serde_json 1.0.157.

The suite trains and rewrites its own binaries with BOLT. To preserve those builds, each feature of a small Cargo launcher selects a prebuilt executable at compile time and replaces the launcher process with it. The selector compares the entire launch including startup, using the suite's own training mode for screening and its smaller instruction-counting mode for confirmation. The latter uses evaluation-like data and can overlap final inputs, particularly the HTTP request mix. It is distinct from training. The full run uses the suite's original default inputs and no launcher.

The selector compares each candidate to static in ten alternating pairs and checks exact stdout. It requires a median paired speed ratio of at least 1.03 and eight wins out of ten. Only the fastest passing option proceeds to confirmation under the same rule. Otherwise the original static implementation stays in place. No final timings feed back into selection.

Three workers use fixed CPU pairs. After a warmup for each configuration, 12 rounds per program rotate all six configurations and reverse ordering in the second half. HTTP measures 2,000 requests after 500 warmups at concurrency one. The final HTTP measurement excludes server startup. Each suite result is a geometric mean of six ratios of per-program medians. The 95% intervals resample paired rounds within each program 5,000 times. They cover timing variability on these binaries and inputs only.

Run `python3 report.py` to validate checksums against the earlier records, verify selection decisions and executable hashes, and reproduce the results. The original private programs are required to rerun the benchmark.
