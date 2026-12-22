# Intelligent routing

Use the [Crate Map](ROUTER.md) to shortlist compatible alternatives. For a stable workload, measure them before deployment. The [runtime router](../src/route.rs) remains available when the workload changes enough to justify dispatch.

## Build-time selection

1. Profile a representative release job on the deployment hardware. Use a sampling profiler or focused timings to identify expensive operations. Record input sizes, distributions, output semantics and memory limits. The scanner below suggests candidates. The agent must confirm the bottleneck.
2. Put each compatible alternative behind a local Cargo feature. Use mutually exclusive `#[cfg]` implementations so the original remains the default and the selected call is direct. Test each configuration, including outliers, errors and any supported fallback. Check feature unification and the default feature set with Cargo. See the [runnable example](samples/build-select/).
3. [Install the tuner](USAGE.md#try-the-tuner). From a trusted target with a current lockfile, use a new output directory and two independent, deterministic read-only jobs.

```sh
cargo zuse select --bin format-records --out ../select-run \
  --candidate buffer --candidate direct --pairs 10 \
  --confirm-arg holdout -- train
```

`--features` supplies common features. Each repeated `--candidate` adds a separate feature set to that baseline. To evaluate two compatible changes together, add a third option such as `--candidate fast_sort,fast_parse`. Combinations are explicit. Use `--package` for a workspace. Repeat `--confirm-arg` for each held-out argument. Different arguments are required. Verify they exercise genuinely different data.

Each arm builds once with Cargo release and a separate target directory. The selector warms each executable and compares whole-process elapsed times in alternating pairs, including startup. The selector defaults to ten pairs per input. A candidate qualifies with a median paired gain of at least 3% and at least 75% wins. It can also qualify with a gain of at least 0.5% over ten or more pairs if it wins at least 90% and gains at least 0.25% in a strict majority of each execution order. The fastest qualifying candidate must qualify again against baseline on the held-out job. These rules apply to `cargo zuse select`. Compiler tuning and runtime calibration retain their own thresholds. A failed confirmation keeps baseline. Build errors, timeouts or inconsistent stdout abort selection. The [tuner limits](USAGE.md#try-the-tuner) on stdout, subprocesses and side effects apply. This measures the tested choices only. Close results between alternatives require further testing.

Read `results.json` in the output directory. `selected` indexes `builds` with zero for baseline. `executable` is relative to that directory and points to the exact measured binary. `features` lists explicit Cargo features, with null for defaults alone. Raw pairs are baseline and candidate nanoseconds. The selector leaves the source and manifest alone. No production startup code is needed.

Run the application's release checks on the selected configuration. Preserve common features and compiler settings when incorporating the winning flags into CI. Verify the final packaged binary again and repeat selection if the target machine, data or dependencies change. Never distribute benchmark inputs or build directories.

## Optimization checklist

From Zuse, run the first command once before changing the application. Choose a fresh output file. Fill it in during the run, then run the second command.

```sh
python3 scripts/router.py --project ../my-rust-project --checklist > ZUSE-CHECKLIST.json
python3 scripts/router.py --validate-checklist ZUSE-CHECKLIST.json
```

Generation reads the project without executing it. It includes every matched comparison, including controls and potentially irrelevant dependency matches. It rejects filters that would narrow coverage. Consult `--operation ID --json` for detailed checks. Record the actual chosen profile when using a profiled route. Profiles describe different input distributions. Test those matching the project.

The file preserves the initial scan so validation still works after code changes. Use the same Zuse revision for both commands. To independently check the scan, append `--project PATH` to validation **only with the original baseline checkout**. The hashes detect accidental edits or stale tooling. They do not authenticate results.

Keep one result per named candidate. Put new trials under `additional` using unique descriptive names. All result fields are strings. Use empty strings for fields with no evidence, such as confirmation after a failed correctness test. The following illustrative entry shows the expected detail.

```json
{
  "status": "kept",
  "reason": "Reused the output allocation across batches. Capacity remained bounded.",
  "tests": "cargo test --locked --release passed. Output matched byte for byte.",
  "training": "cargo run --release --locked -- train, median 12.0 to 10.0 ms, 10/10 pairs",
  "confirmation": "Same binary on holdout, median 15.0 to 13.0 ms, 9/10 pairs"
}
```

| Status | Evidence in addition to a specific reason |
|---|---|
| `kept` | Passing tests plus training and independent confirmation on distinct inputs |
| `rejected` | Failed correctness check or measured result explaining rejection |
| `control` | Actual baseline or comparison timings in `training` |
| `inapplicable` | The missing workload, incompatible contract or other concrete mismatch |
| `blocked`, `deferred` | Constraint and what remains to be done. Both leave the run incomplete. |

For each timing, include the command or shared command reference, metric, units, before and after values, pair count and wins. Describe the complete workload and hardware in `context`. If no independent input exists, explain that limitation there and defer unconfirmed changes. Report the final combined comparison separately. Do not add speedups.

Validation prints a JSON summary. Exit 0 means all required entries have been accounted for, 1 means incomplete, and 2 means an invalid file, checkout mismatch or invalid invocation. Review the underlying tests and timing data separately. Keep the report local and check paths, dependency names and free text before forwarding it.

### Resource checks

Fill these fields in `ZUSE-CHECKLIST.json` for every run, including when the fastest build stays unchanged.

- `fast_reference` identifies the fastest correct build within project limits, its features and its measured workload times.
- `resources.peak_memory` and `resources.clean_build_time` each have a `trial` and `measurements`. Set `trial` to the exact name of a tested entry under `candidates` or `additional`. Record all further attempts there too. A control or an inapplicable route cannot substitute for a trial. Mark a blocked or deferred trial explicitly and explain the constraint.
- In `measurements`, give the method, units, repeats and results for the starting build, fast reference, trial and final build. Include the reason when a measurement is unavailable.
- In `runtime_comparison`, record paired timings and wins for the final build against the fast reference on training and independent inputs, or explain why the final build is identical to the reference. Keep the original-to-final comparison in `final_checks`.
- For a retained resource change, fill both `runtime_ratios.training` and `runtime_ratios.confirmation` with workload names mapped to unrounded numeric speedups of the final build over the fast reference. Divide reference median time by final median time for equal work, or final throughput by reference throughput. Each must be at least 1. Leave the maps empty when the fast reference itself is delivered unchanged and no resource change is retained. Keep rejected trial results in their candidate entries.
- Set `recommendation.verdict` to `keep`, `conditional`, `revert` or `insufficient_evidence`. In `recommendation.reason`, explain why the measured costs are acceptable or excessive for this user. Include the verdict and reasoning in the final response.

The validator checks candidate references and required evidence fields. Review the measured values against the [resource criteria](../OPTIMIZE.md#reduce-peak-memory-and-build-time) before making the decision.

## Find a comparison

From a checkout with Python 3.11 or later, run the following commands.

```sh
python3 scripts/router.py --project /path/to/rust-project --summary
python3 scripts/router.py --project /path/to/rust-project --operation record-reuse --json
python3 scripts/router.py --profiles
python3 scripts/router.py --route sort/clustered83x11
python3 scripts/router.py --route utf8/variable_languages --json
python3 scripts/router.py --route search/forward/16
```

The first command reads Rust source and the root lockfile locally. The summary groups comparisons by operation. Add `--json` for structured output. Replace `--summary` with `--operation ID --json` for implementation steps, checks and matching profiles. Verify the operation with a profiler. A source match cannot establish input distribution or semantics.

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
