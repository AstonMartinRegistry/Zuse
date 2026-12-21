# Intelligent routing

Use the [Crate Map](ROUTER.md) to choose comparisons and the [Rust router](../src/route.rs) to select a path on your machine. These are separate decisions. A recorded win sets a testing priority. Only local measurements can switch the Rust route.

## Find a comparison

From a checkout with Python 3.11 or later, run the following commands.

```sh
python3 scripts/router.py --project /path/to/rust-project --json
python3 scripts/router.py --profiles
python3 scripts/router.py --route sort/clustered83x11
python3 scripts/router.py --route utf8/variable_languages --json
python3 scripts/router.py --route search/forward/16
```

The first command reads Rust source and the root lockfile locally. It returns candidate locations, implementation steps, required checks and matching profiles. Verify the operation with a profiler. A source match cannot establish input distribution or semantics.

The four specialized entries in [optimizations.json](../optimizations.json) include 92 measured profiles. Each profile records the direct candidate, Rust dispatch API, compatible controls, speedup range and how many of six measurements met both thresholds. Choose a profile only if the actual operation and data match the linked benchmark. For other workloads, follow the catalog's controls and use a custom route when appropriate.

| Result | Next action |
|:--|:--|
| `benchmark_candidate` | Compare the specialized implementation with the current code and the strongest compatible control. All six recorded comparisons cleared the screening thresholds. |
| `prefer_control` | Start with the listed alternatives. A control can be a specific Rust technique or a released library. |
| `keep_original` | No known profile. Preserve behavior and collect evidence on the real workload. |

## Run an adaptive batch

The generic `zuse::route::Route` is available in the root crate. Enable the existing `phase3` feature for [four ready-made routes](../src/routing.rs). Existing application calls stay unchanged until you use a route. Each constructor accepts the current operation and calibration batches. The search constructor also takes the dictionary first.

```rust
use zuse::routing::{self, Rows};

fn current(rows: &Rows) -> Vec<bool> {
    rows.iter().map(|s| std::str::from_utf8(s).is_ok()).collect()
}

let first = vec![b"GET /index".to_vec(); 512];
let second = vec![b"GET /search".to_vec(); 512];
let plan = routing::utf8(current, &[&first, &second]);
let incoming = vec![b"GET /products".to_vec(); 512];
assert_eq!(plan.run(&incoming), current(&incoming));
assert!(!plan.uses_candidate(&[vec![0xff]]));
```

For real calibration, use representative independent batches. Include difficult inputs in the same class. The toy example demonstrates the API. The [runnable comparison](samples/routing/) uses released controls and held-out data.

| Function | Input and output | Eligibility check |
|:--|:--|:--|
| `routing::sort` | Independent byte rows to one concatenated sorted buffer | At least 16 rows. Sampled widths agree at 24–256 bytes and the first four bytes in each sample repeat. |
| `routing::utf8` | Independent fields to boolean flags | At least 16 fields. Sampled fields are ASCII and 8–32 bytes long. |
| `routing::decimal` | u32 slice to a String with LF after each value | At least eight numbers. Sampled values are below 1,000. |
| `routing::search` | Byte rows to boolean flags for any matching literal | Prebuilt set of 12–255 patterns of 2–128 bytes. At least 16 records. The sampled maximum record length must stay in the same power-of-two bucket. |

Batch sizes are grouped by powers of two. At most 16 positions are sampled, including both ends. An unsupported class uses the supplied baseline. Sampling can miss distribution changes. Every implementation must be correct on every input the API accepts. Recalibrate after changing the CPU, compiler, implementation or data distribution. Build the plan outside the request loop. The plan retains closures and measurements in memory and never edits the project.

## Calibrate another operation

Use `zuse::route::Route::calibrate(classify, baseline, candidate, inputs)` for deterministic, side-effect-free operations. The classifier returns `Some(key)` for a workload class or `None` for unsupported inputs. Both implementations return the same type with exact equality. Their outputs must include all observable results. Never benchmark writes to external systems or rely on the router to catch panics.

The first two inputs must differ. Every sample must be eligible with the same key and match baseline output before timing that sample. Each sample has 12 alternating paired rounds after warmup. Timing includes the classification check and output destruction. Every sample must reach a median speedup of 1.03× and win at least nine rounds. A failed check, short timer interval or inconclusive result retains the baseline. Use `decision()`, `measurements()` and `uses_candidate(batch)` to inspect the result. The router compares the two supplied implementations. Benchmark other compatible alternatives separately.

Check a fresh held-out batch and end-to-end costs before deploying. The router cannot prove independence, equivalence on unseen inputs or continued speedups. Preserve the original implementation on any material regression.
