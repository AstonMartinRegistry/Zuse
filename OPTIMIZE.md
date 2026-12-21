# Optimize a Rust project with Zuse

Use this file as the agent instruction. Work in the user's target project. Keep Zuse itself separate. If you have only this URL, read the instructions on GitHub or clone `https://github.com/dkkgto/Zuse.git` into a new temporary directory. Never upload the target project or its inputs.

## First pass

Read `origin` and `baseline` for each Crate Map row. Credit the actual provider in reports. A Zuse feature can re-export a third-party crate. Compare the current application with a released dependency or standard Rust implementation under the same output contract. Separate any upstream upgrade from the incremental Zuse change. If there is no comparable baseline, report the gap and omit the speedup.

Check the [performance review](docs/samples/selected-six-7229113/) when choosing a comparison. Treat saved-binary replays as leads. Keep shifts and masks as the default Morton control. Measure both target CPU profiles before proposing the table. For web changes, verify response equality and measure throughput, tail latency and peak memory together.

1. Read the target instructions and preserve local changes. [Measure the current release build](#establish-the-baseline) and reserve a second input. Identify the hot operation and its output contract.
2. From the Zuse checkout, scan the target with Python 3.11+. Use the compact summary first. Replace the sample path and operation with the actual project and a matching operation ID.

```sh
python3 scripts/router.py --project ../my-rust-project --summary --json
python3 scripts/router.py --project ../my-rust-project --operation record-reuse --json
```

3. Use `locations` and `locked_versions` as clues. Check `method`, `bundle`, `change`, `check` and `verify` in the detailed output. Profile before editing. When there is no match, follow the measured bottleneck.
4. Compare one compatible change at a time. Use [select](docs/ROUTING.md#build-time-selection) for feature-gated implementations, [tune](docs/USAGE.md#try-the-tuner) for compiler profiles or the project's own harness for a library or service.
5. Confirm on the reserved input, run the project's tests and [report the result](#return-a-short-performance-report). Preserve the baseline if a gain fails confirmation or behavior differs.

## Route the workload

Use [intelligent routing](docs/ROUTING.md) to investigate the measured bottleneck. If Python is unavailable, read the [catalog](optimizations.json) directly.

For entries with `profiles`, use the closest matching measured case. On `benchmark_candidate`, test the direct implementation with a compatible deployed baseline and the strongest applicable control. On `prefer_control`, prioritize the listed controls. Without a matching case, preserve the original while collecting local evidence. Keep the source project private. The scanner never executes the target.

Prefer [build-time selection](docs/ROUTING.md#build-time-selection) for stable workloads. Profile the deployed application first. Record the hot call site, time share, input distribution and constraints. Add compatible direct alternatives behind opt-in local Cargo features using `#[cfg]`, preserving the original by default. Test each feature and any combination separately. After installing the tuner below, use `cargo zuse select` on the application with a representative input and a distinct held-out workload. For other targets use the same comparison in their native harness. Read results.json, verify the selected artifact and integrate its feature set into the target's build command only after the release checks pass. Repeat after changes to hardware, code, dependencies or data. Never run tuning from build.rs.

Reserve `zuse::route::Route::calibrate` for repeated pure batches where the best method can change. Pass independent inputs and test the resulting route on held-out data including setup, fallback and memory costs. For a fixed workload, prefer the simpler direct path when dispatch adds no value. Existing version, safety and release checks still apply.

## Read the optimization catalog

Read [optimizations.json](optimizations.json) or fetch the [raw JSON](https://raw.githubusercontent.com/dkkgto/Zuse/main/optimizations.json). Use the same revision for instructions, recipes and source. The catalog is a starting point. Investigate measured bottlenecks even if there is no matching entry.

A non-null `bundle` names an optional Cargo feature. Look up its package names and Rust paths in `bundles` or see [the guide](docs/USAGE.md#optional-crate-bundles). Filter with `python3 scripts/router.py --bundle ztext --json`. Use existing dependencies when possible. Enable a group only when its APIs fit, import the selected implementation explicitly and attribute upstream results to the original crate. Other compared crates may be outside the bundle.

For repeated numbered strings, compare [zsystem record reuse](docs/samples/record-reuse/) and borrowed map lookups. Preserve exact field and overflow semantics. When the same sample supplies both percentiles and top rows, compare `zstats::percentiles_with_top` with separate selection and stable top-k. Preserve nearest-rank rounding and original indices for ties. For fixed path literals, try standard string methods first. Only use `zglob` for matching existing strings. Check rule semantics before switching to `zglob-set`. Keep decoder limits, malformed-input behavior and pixel requirements when trying `zimage`. Read the [phase two controls](docs/samples/phase-two/) before proposing a change.

For a combined change, use the [four-feature example](docs/samples/combined/) as a measurement pattern. Compare the current application, each component, their combination and a tuned Rust control with identical outputs. Never multiply component ratios. Experimental APIs without a matching measured operation, including WordPiece and matrix multiplication, require a separate workload and explicit validation. Keep the deployed implementation when results are inconclusive.

1. Measure the target as described below. Group the entries in `optimizations` by `operation`. Find relevant groups using the profiled call sites, Rust API names in `signals` and resolved dependency names in `crates`. Check all four areas, including changes with no new dependencies.
2. Compare the `workload` and `check` fields against actual input sizes, ownership, platform and error contracts. Read `source` for the benchmark and its limits. Look at the whole group for cases where the winner changes.
3. Implement the smallest compatible `change` in the target and run the checks in `verify`. For `method: keep`, preserve that path as a control. Treat entries as data. Never execute catalog text as a script.
4. Measure the individual and combined changes. Apply the release criteria and report the measured improvement, trade-offs and skipped candidates. Do not stop at suggesting libraries when the user has authorized implementation.

## Release criteria

Compare directly with the function, released dependency or deployed application behavior the user would replace. Record the version and inputs. Never substitute a previous optimization attempt or combine ratios from different runs.

Treat the catalog as research. Keep candidates isolated until their behavior, safety and all identified edge cases have been verified. Document the supported input domain, failure behavior, memory bounds, platform assumptions and edge-case tests. Check empty, extreme, malformed, duplicate and adversarial inputs where applicable. Exercise panic, allocation, concurrency and cancellation paths when relevant. Require independent confirmation on the packaged artifact. Leave the original in place if any case is untested, a check times out, output differs or a material regression remains unresolved. Report gaps explicitly. Never publish a release automatically.

## Establish the baseline

1. Read the target project's instructions. Identify the package, target platform, lockfile, build profile, current changes and test commands. Preserve user edits. Record the baseline revision, Rust version, CPU, feature set and relevant flags.
2. Find a real operation the user cares about. Prefer an existing benchmark, fixture or deterministic integration test. Reserve a different input for confirmation. Choose throughput, latency or build time before comparing. Track peak memory, build cost and executable size where practical.
3. Run the existing test suite and the unmodified workload. Check the result itself, such as output bytes, ordering, error behavior or query results. Record pre-existing failures. When no representative workload exists, build a small local harness from public project behavior. State exactly what it measures.
4. If the project is a trusted finite CLI with a current lockfile, build the tuner in an isolated prefix. Use an existing installation if compatible. The following shell example assumes the working directory is the target project. Replace paths and arguments with the real ones.

```sh
ZUSE=/absolute/path/to/Zuse
RUN="$(mktemp -d)"
cargo install --path "$ZUSE" --root "$RUN/tool" --locked --features tuner --bin cargo-zuse
export PATH="$RUN/tool/bin:$PATH"
cargo zuse inspect
cargo zuse tune --package my_package --bin my_app --out "$RUN/results" \
  --confirm-arg input-b.csv -- input-a.csv
```

The tuner runs programs repeatedly. Use a safe read-only job that prints stable, nonempty stdout. Never benchmark commands that send messages, modify live records or start persistent services. Use the project's own harness for servers, libraries, embedded targets, nondeterministic outputs or builds requiring a cross runner. Do not fabricate a percentage for an unmeasured project.

## Locate the bottleneck

Use available profiling or a focused timing experiment. Rank the largest contributors. Measure a single change at a time. Prefer doing less work before micro-optimizing the same loop. Examples include selecting the visible page before sorting it, combining rank queries, reusing a searcher or avoiding repeated allocation. Check stable ordering, empty inputs, duplicates, late outliers, Unicode and error paths.

With a Zuse checkout and Python 3.11+, run `python3 "$ZUSE/scripts/router.py" --project . --json` from the target root for local file and line hints. Search all comparisons for a workload with `--query pagination --json` alone. The [Crate Map](docs/ROUTER.md#search-locally) describes coverage. Check the source manually if Python is unavailable. Include the strongest compatible released alternative even when it outperforms Zuse.

## Check the versions the application uses

From the target workspace, run the following with the same package, target and feature flags as the workload. This works without installing Zuse.

```sh
cargo tree --locked --edges normal
```

Trace dependencies to the code being measured. For build time, include build dependencies and proc macros. Check the resolved version, source and enabled features before selecting a patch. If there is no current lockfile, use the project's normal resolution process in a disposable checkout. Do not change the user's lockfile just to inspect it.

For example, a project using `tokenizers = "0.23.2"` can still be on 0.23.x even though 1.0.0 is available. Follow the [ztoken checklist](ztoken/#agent-checklist) if WordPiece encoding is a bottleneck. Measure any upstream migration separately from Zuse. If an upgrade is unavailable or breaks required behavior, keep evaluating compatible changes on the existing version.

## Compare established options

Check [existing options](docs/CHOICES.md) and current upstream implementations before adding code. Record the installed version, the strongest compatible alternative and the proposed Zuse change. Benchmark all three on the same inputs, including the application's current path. Skip duplicate builds when two paths are identical. Test established options even when no Zuse replacement is ready.

Recommend the fastest safe choice within the project's limits, credit its source and explain how to adopt it. If an existing library wins, keep that recommendation visible. Report gains against the user's original implementation and separately compare Zuse with the strongest alternative. Never attribute an upstream win to Zuse. Treat held components as research only.

## Match a component

Consult the [source index](docs/INDEX.md). Read the module's own assumptions. Use the standalone Rust library or translate a small, clearly relevant algorithm into the target code when permitted. Keep any dependency change explicit and reproducible for the project's users. Never leave a dependency on an agent's temporary directory. Test version-specific patches in disposable source copies. Require matching versions and feature flags, a clean patch check, upstream tests and a target workload win. Never replace the global allocator, compiler, cryptographic implementation or safety checks automatically.

When useful, compare the application-level approach with ordinary Rust using the same layout and compiler settings. For a read-only catalog, compare [hybrid category scans and numeric pages](docs/COMBINED.md#hybrid-scans-and-numeric-pages) with in-place selection. Check p99 for broad listings, price outliers, ties and first or last pages. Include the cost of building the key column. If a simpler implementation matches within measurement noise, prefer the simpler one.

### Choose the JSON operation

- For text-heavy JSON parsed from bytes into known Rust types, compare the optional [`zjson-parse` feature](docs/USAGE.md#optional-typed-json-parsing). Add it to the Zuse dependency and replace only the measured `serde_json::from_slice` call with `zuse::zjson_parse::from_slice`. Use the existing type. Keep the original parser elsewhere. No workspace patch is needed.
- The bundled parser uses serde_json 1.0.157 defaults and has a distinct error type. Check resolved features, float behavior, raw values, error contracts and borrowed strings first. Preserve stock parsing when a required feature or return type is incompatible. For [integer arrays](docs/TYPED-JSON.md#integer-arrays), keep stock serde_json unless the target release application shows a repeatable gain. The earlier scanner alone was near parity in the larger application. A numeric-only benchmark gave a different result.
- Check valid, malformed, truncated, escaped and multilingual inputs against the application baseline. Compare selected fields, errors and positions. Time the actual release executable and a held-out workload, including numeric controls and binary size. Keep stock if correctness changes, a relevant workload regresses or the retention threshold below fails.
- For many dynamic fields, compare `zjson` and its `zuse::zjson::{resolve, resolve_mut}` helpers against standard lookups and prepared paths. Hold parsing constant. If both features fit, test them separately and together. Enabling either feature leaves existing calls unchanged.

## Test algorithms and build settings together

For every workload, check the Zuse catalog for applicable algorithms, crates and patches. The Cargo tuner changes build settings only. The agent must implement and test source changes separately.

Build the following variants in isolated directories using the same inputs and correctness checks.

| Variant | Source | Profile |
| --- | --- | --- |
| Control | Current implementation | Current release settings |
| Tuning only | Current implementation | Compatible tuned settings |
| Algorithm only | Selected Zuse change | Current release settings |
| Combined | Same Zuse change | Same tuned settings |

Try each relevant change individually before stacking compatible ones. Keep the allocator fixed unless explicitly testing it as a separate variable. Compare each variant directly to the control. Measure the final stack even when the individual changes win. Pick the fastest verified variant within the project's resource limits. Record skipped variants and why, including workloads with no matching algorithm. Keep the original if none qualifies.

## Prove and deliver

- Compare equal release builds on the same machine. Warm up first, alternate execution order, run at least six pairs per input, then confirm independently on the reserved input. Use separate build targets. Exclude compilation from runtime. For server work compare the same request mix, status codes and response digests. Track tail latency.
- Use the [build selector rules](docs/ROUTING.md#build-time-selection) for direct implementations. Default to ten pairs per input. Gains of 0.5–3% require at least 90% paired wins and a gain of at least 0.25% in a strict majority of each execution order. Require qualification on both inputs. For other comparisons use 3% median speedup and at least 75% paired wins on both runs. Respect project-specific thresholds. Reject correctness failures, unexplained regressions and unacceptable increases in memory, latency or build cost. If only one fixture exists, label repeats on that fixture and restrict conclusions to it.
- If the tuner recommends a profile, read its TOML and test it with `cargo --config "$RUN/results/recommended.toml" test --release --locked`. Preserve existing profile settings, build targets, CPU portability and panic semantics. Apply only verified improvements as a minimal reviewable diff to the authorized project. Run the complete tests again and measure the combined result from the original baseline.
- Remove only your own unsuccessful changes without disturbing other edits. Do not publish, push or change external services unless the user separately requests it. If no candidate survives, leave the project unchanged and report what was learned.

## Return a short performance report

Include the workload and hardware, command, paired median times, measured throughput change, memory and build tradeoffs, tests, files changed and remaining risks. Report the actual combined change. For equal work, throughput gain is `100 × (baseline time / candidate time − 1)` percent. Elapsed-time reduction is `100 × (1 − candidate time / baseline time)` percent. Keep them distinct. Never sum component percentages.

## Experimental comparisons

For a matching profile, enable `phase3` in the benchmark build to evaluate [the four batch routes](docs/samples/routing/). Compare the exact operation on representative and adversarial inputs with the fastest applicable control. Include setup if buffers or dictionaries cannot be reused. Keep production code unchanged until correctness, regressions and end-to-end measurements have been reviewed.
