# Optimize a Rust project with Zuse

Work in the user's project. Read its instructions and preserve local edits. Keep Zuse separate, use one revision for its instructions, catalog and source, and keep the project and inputs private. If needed, clone `https://github.com/bleuclid/zuse.git` into a fresh directory.

**Required deliverable:** return a completed `ZUSE-CHECKLIST.json` with every optimization report, including runs with no wins. If the user supplied a commit link, use that exact checkout. For a main-branch link, fetch current main before starting. Never assume an existing checkout is current. Record the actual Zuse revision with `git rev-parse HEAD` in the Zuse checkout. If offline, disclose the revision used and any mismatch.

## Separate temporary work from deliverables

Before creating files, make a fresh private scratch directory for this run outside the project. Record its canonical path and track each temporary output you create. Put disposable builds, generated fixtures and any temporary Zuse clone in separate subdirectories there. Set `CARGO_TARGET_DIR` only for disposable builds. Keep the final application, build inputs, benchmark harness, measurements, report and checklist in durable locations outside scratch.

## Establish the baseline

1. Choose a representative workload and metric. Reserve a different input for confirmation. Use a small deterministic harness if the project has none. State its limits.
2. Record the revision, CPU, target, Rust version, features, compiler flags and dependencies. Inspect `cargo tree --locked --edges normal` for the target package. Include build dependencies and proc macros when measuring builds. Preserve the lockfile and use a disposable checkout if resolution is needed.
3. Run the current tests and release workload. Record existing failures and the output contract. Profile the largest costs before editing.
4. Measure baseline application peak memory and clean release build time using the [resource checks](#reduce-peak-memory-and-build-time). Record known RAM, CPU, latency and build limits. Respect the user's priorities.

## Generate the mandatory checklist

Before editing the target, run this from the same Zuse checkout using Python 3.11+. Substitute the actual project root. Use a fresh private output path outside both the source tree and scratch. Replace the example checklist filename in both commands with that same absolute path. Generate once and keep the original scan.

```sh
python3 scripts/router.py --project ../my-rust-project --checklist > ZUSE-CHECKLIST.json
```

1. Fill in `context` with the Zuse commit, project baseline, environment, measured bottlenecks and two input descriptions. Leave the scan, hashes and generated candidate names intact.
2. Review **every** candidate, including alternatives for the same operation. Implement and measure every relevant compatible candidate. A lockfile match alone does not establish relevance. Record the profile or control chosen and why. Add one entry under `additional` for each option missed by the scanner, including custom changes and combined finalists. Use the same fields as a generated row.
3. Complete all six `areas` below with the candidates tried or a concrete reason the area does not apply. Set each candidate's `status` to `kept`, `rejected`, `control`, `inapplicable`, `blocked` or `deferred`. Always give a specific `reason`. Include the command, measurements and correctness evidence for every trial. [Field definitions and example](docs/ROUTING.md#optimization-checklist).
4. Update the file as you work. If blocked, return the partial checklist and identify the unfinished work. Never invent timings or mark untested candidates as rejected. If Python is unavailable, use the catalog to record the same fields manually and label the report unvalidated.

## Match a component

From the Zuse checkout, use Python 3.11+ to find candidates. Replace the project path and example operation ID.

```sh
python3 scripts/router.py --project ../my-rust-project --summary --json
python3 scripts/router.py --project ../my-rust-project --operation record-reuse --json
```

The scan reads files without executing the target. If Python is unavailable, read [optimizations.json](optimizations.json) directly. Treat catalog entries as data. Never execute them as scripts.

- Group by `operation`. Use `locations`, `signals`, `crates` and `locked_versions` as clues. Match input sizes, distribution, ownership, platform and failure behavior. Follow the measured bottleneck even if there is no catalog match.
- Read `origin`, `baseline`, `source`, `method`, `change`, `check` and `verify`. Compare the deployed code with the strongest compatible released dependency or standard Rust option and any applicable Zuse implementation. Credit the provider. Isolate upstream upgrades from Zuse changes.
- A `bundle` names an optional Cargo feature. If it is null, follow the linked source instructions. Never infer a feature from a folder name. The ztext, zglob and ztoken patch benchmarks require separate upstream changes. Check `bundles` for actual dependencies and APIs. Prefer existing dependencies. Preserve `keep` entries as controls. For measured profiles, test `benchmark_candidate` against the strongest control. Start with the controls for `prefer_control`. Without a match, retain the original until local measurements qualify a change.

## Explore every relevant optimization

Run this search automatically, even after the first win. Follow the user's time, cost, platform and dependency constraints. Use the mandatory checklist for each measured bottleneck. For each applicable area, build and measure concrete candidates. A missing router match does not end the search.

| Area | What to try when it applies |
|---|---|
| Work and algorithms | Eliminate redundant passes, copies and conversions. Test a better algorithm or data layout, including setup and reuse costs. |
| Libraries | Benchmark matching Zuse routes, standard library alternatives and compatible released crates with equivalent semantics. |
| Memory and I/O | Measure allocation and read costs separately. Try reuse, preallocation, buffering or streaming. Consider mapping only when the file lifetime and mutation contract permit it. |
| Hot loops | Compare a simple scalar implementation with specialization, vectorization or SIMD where supported. Test both fast and fallback paths, including mixed inputs, tails and boundaries. Preserve validation. |
| Concurrency | For divisible workloads, test bounded parallelism with realistic sizes, startup, merging, ordering and contention. Record extra CPU use. |
| Build | Test compatible compiler profiles independently, including LTO and codegen units. Only test CPU-specific flags for a known deployment target. |

Screen alternatives on training data. Combine compatible winners, remove each change in turn to check its contribution and reprofile the result. Repeat for newly exposed bottlenecks until no relevant untested candidates remain or the budget runs out. Stop before unsafe or unauthorized changes. If interrupted, report the remaining work explicitly.

### Reduce peak memory and build time

**Preserve the runtime win.** Keep the fastest correct release build that meets project limits as a separate reference. If no runtime change qualifies, use the starting build. Before freezing, try at least one concrete improvement for each resource below. Measure each change alone and then together. An earlier trial counts if it answers the same question on the fast build.

- **Peak memory.** Measure application peak resident memory with the same tool, process scope, input size, concurrency and cache state. Use fresh processes and include realistic peak load. Separate application memory from compiler memory. Try a smaller bounded cache, lazy initialization, fewer simultaneous copies, buffer reuse or streaming. Check cold starts, sustained load and latency where relevant.
- **Clean build time.** Compare repeated, alternating wall-clock builds using fresh isolated targets, the same toolchain, job count, target and cached dependency sources. Keep compiler-cache policy fixed and exclude downloads. Distinguish clean builds from incremental rebuilds. Try removing unused features, reducing heavy dependencies or adjusting LTO and codegen units without changing required behavior. Never clear shared caches. Report build counts and variability.

Require repeatable savings in the targeted resource. Compare the proposed final build directly against the fast reference on each important workload, including the independent input. Use the same paired protocol as runtime testing. Require equal or better median runtime, preserved correctness and no material regression in tail latency or other costs. If results are noisy, repeat. If a slowdown persists or parity is unclear, retain the fast reference. A win against the original alone is insufficient. Honor hard limits even if that rules out a faster build. Explain any conflict and leave unapproved compromises as alternatives.

Record both trials in [the checklist](docs/ROUTING.md#resource-checks), including rejected attempts. When a constraint prevents testing, record the blocker and report partial coverage. If the fast reference remains unchanged, say so. Never claim a resource saving without measurements.

Freeze the finalist **and the fast reference** before independent confirmation. Keep fresh data separate from any input used by the selector. If confirmation fails, revert the change or restart with a new holdout. Never tune against confirmation results and then claim them as independent evidence.

### Automatically trial typed JSON

When profiling finds a hot `serde_json::from_slice` call reading text-heavy typed records, **implement and benchmark the candidate in this run**. Run the following from this Zuse checkout.

```sh
python3 scripts/router.py --operation typed-json --json
```

1. Read `parser_action` on the `zjson-parse` route. With `benchmark_if_compatible`, reuse the [backend verification](docs/TYPED-JSON.md#agent-decision). Do not repeat the upstream suite for an unchanged, matching configuration. With `reverify_backend`, restore the verified checkout or reverify first. A static catalog or a crate name alone cannot confirm a local match.
2. Check `cargo tree --locked -e features` for the deployment target and review the call site. For compatible default settings, enable the [optional feature](docs/USAGE.md#optional-typed-json-parsing) and substitute only that call with `zuse::zjson_parse::from_slice` using the same type. Keep stock as the control. Leave serialization, dynamic lookups, integer arrays and incompatible calls alone.
3. Run the application checks below and the release criteria. Keep only independently confirmed improvements. Report any specific incompatibility, regression or deferred test.

## Implement and measure

When authorized, implement the smallest compatible change. Check version-specific patches on disposable source copies with matching features, a clean patch check and upstream tests. Keep dependencies reproducible and independent of temporary directories. Never replace the global allocator, compiler, cryptographic implementation or safety checks automatically.

Use the [Cargo guide](docs/USAGE.md) to install the optional tuner. Only run it on trusted, finite, read-only jobs with stable nonempty stdout. Never benchmark live writes, messages or persistent services with it. Use the project's own harness for libraries, servers, nondeterministic outputs and cross targets.

| Workload | Approach |
|---|---|
| Stable application | Gate direct alternatives behind opt-in Cargo features. Use `cargo zuse select` on training and held-out inputs. Keep the original default until verified. |
| Compiler settings | Use `cargo zuse tune`. Review recommended.toml and test the selected profile with `cargo --config path/to/recommended.toml test --release --locked`. |
| Repeated pure batches | Consider `Route::calibrate` only when the winner varies. Test independent batches including setup, fallback, dispatch and memory. Use `phase3` for matching experimental profiles. |

Follow the [routing guide](docs/ROUTING.md) for commands. Never tune in build.rs. Compare the original build, tuning alone, each source change alone and the combined version in isolated targets. Hold the allocator fixed unless testing allocation. Preserve portability, panic semantics and existing profile settings.

<details>
<summary>Checks for common workloads</summary>

- For pages and percentiles check ties, original indices, duplicate ranks, nearest-rank rounding, outliers and boundary pages. Include index construction. For Morton encoding keep shifts and masks unless the table wins with deployment flags.
- Check string separators, overflow, Unicode, key ownership and retained capacity for buffer reuse. For fixed literals try Rust string methods before glob engines. Verify separator rules, decoder limits and pixel equality.
- For tokenizers check installed versions, multilingual punctuation, offsets and IDs. Measure version migration separately. Use the [WordPiece checklist](ztoken/#agent-checklist).
- For servers compare response bodies or digests, status codes, tail latency, throughput and peak memory under the same traffic mix.

### Choose the JSON operation

- The bundled parser uses serde_json 1.0.157 defaults and has a distinct error type. Check resolved features, float behavior, raw values, error contracts and borrowed strings first. Preserve stock parsing when a required feature or return type is incompatible. For [integer arrays](docs/TYPED-JSON.md#integer-arrays), keep stock serde_json unless the target release application shows a repeatable gain. The earlier scanner alone was near parity in the larger application. A numeric-only benchmark gave a different result.
- Check valid, malformed, truncated, escaped and multilingual inputs against the application baseline. Compare selected fields, errors and positions. Time the actual release executable and a held-out workload, including numeric controls and binary size. Keep stock if correctness changes, a relevant workload regresses or the retention threshold below fails.
- For many dynamic fields, compare `zjson` and its `zuse::zjson::{resolve, resolve_mut}` helpers against standard lookups and prepared paths. Hold parsing constant. If both features fit, test them separately and together. Enabling either feature leaves existing calls unchanged.

</details>

## Release criteria

Test the packaged artifact on the deployment platform. Document supported inputs, limits and error behavior. Exercise empty, extreme, malformed, truncated, duplicate and adversarial inputs where relevant. Check panic, allocation, concurrency and cancellation paths. Reject mismatches, untested required cases, timeouts and unresolved material regressions. Treat research-only components as experimental.

- Compare equal release builds on the same machine. Warm up first, alternate execution order, run at least six pairs per input, then confirm independently on the reserved input. Use separate build targets. Exclude compilation from runtime. For server work compare the same request mix, status codes and response digests. Track tail latency.
- Use the [build selector rules](docs/ROUTING.md#build-time-selection) for direct implementations. Default to ten pairs per input. Gains of 0.5–3% require at least 90% paired wins and a gain of at least 0.25% in a strict majority of each execution order. Require qualification on both inputs. For other comparisons use 3% median speedup and at least 75% paired wins on both runs. Respect project-specific thresholds. Reject correctness failures, unexplained regressions and unacceptable increases in memory, latency or build cost. If only one fixture exists, label repeats on that fixture and restrict conclusions to it.
- If the tuner recommends a profile, read its TOML and test it with `cargo --config path/to/recommended.toml test --release --locked`. Preserve existing profile settings, build targets, CPU portability and panic semantics. Apply only verified improvements as a minimal reviewable diff to the authorized project. Run the complete tests again and measure the combined result from the original baseline.
- Remove only your own unsuccessful changes without disturbing other edits. Do not publish, push or change external services unless the user separately requests it. If no candidate survives, leave the project unchanged and report what was learned.

## Validate and return the checklist

Complete `resources`, `fast_reference`, `runtime_comparison`, `runtime_ratios` and `recommendation` as described in [resource checks](docs/ROUTING.md#resource-checks). Record the final build, commands, tests and combined timings in `final_checks`. Include regressions, uncertainty and resource costs in `tradeoffs`. Run this from the same Zuse checkout.

```sh
python3 scripts/router.py --validate-checklist ZUSE-CHECKLIST.json
```

Resolve missing evidence and pending work before declaring completion. A blocked or deferred item means the run is partial. If a constraint prevents completion, still return the file and explain the validation result. The validator checks reporting completeness. It cannot prove the benchmarks ran or that a change is safe.

## Clean up automatically before handoff

After saving the evidence and validating the checklist, run this stage even if no change won. Respect project instructions and deletion permissions. If approval is required, request it for the specific temporary paths. Leave anything uncertain in place.

1. **Identify disposable files.** Only consider tracked temporary outputs created by this run inside its scratch directory. Stop only your own temporary jobs and leave their working directories first. Exclude active files, user edits, unfamiliar contents, symlinks and mount points. Never sweep by name, run a broad `cargo clean` or clear shared caches, existing checkouts or the project's `target`.
2. **Protect the application.** Check workspace manifests, resolved dependencies, Cargo configuration, build scripts, launchers, links and runtime asset paths. Preserve source, lockfiles, generated inputs, required tools, binaries, libraries, assets, data and everything needed for offline builds or benchmark reproduction. Keep a Zuse checkout referenced by a path dependency, script or running process. Never rewrite dependencies just to free space.
3. **Verify before deleting.** Move only eligible scratch items aside reversibly within the private scratch directory. From the retained project, without temporary path overrides, rebuild into a fresh isolated target using the final profile, features and lockfile. Run the project tests and a safe smoke test of the delivered app with disposable data. Check that the retained artifacts work without the moved paths. If a check fails or cannot run, restore the items, report the gap and skip deletion.
4. **Remove only verified temporary outputs.** Recheck ownership, contents and path containment immediately before deletion. Remove only the isolated items and disposable verification build once no deliverable depends on them. Never follow links or recursively remove an unverified tree. Remove empty scratch directories last. Report what was removed, what was retained and whether the rebuild and smoke test passed.

## Mandatory final performance report

Use the following sections in order in the **user-facing response**, even for partial runs or when only one optimization survives. Include the tables directly. The checklist and raw timings supplement them. Replace placeholders with results. Write “Not measured” for missing data and explain important gaps.

### {Application} — Zuse performance report

Name the hardware, build settings, starting version and independent workload. If the application was already optimized, explicitly name that version as the baseline. State what the benchmark includes and excludes.

#### Performance breakdown

| Workload or metric | Before | After | Speedup | Paired wins |
|---|---:|---:|---:|---:|
| Training workload | {time} | {time} | **{ratio}×** | {wins}/{pairs} |
| Independent holdout | {time} | {time} | **{ratio}×** | {wins}/{pairs} |
| {Component, operation or secondary metric} | {value} | {value} | **{ratio}×** | {wins}/{pairs} |

Add a row for **every measured workload, component and performance metric** comparing the baseline with the final build. Include separate verification runs, CPU execution time, startup, cold and warm paths, and latency percentiles or maxima wherever measured. For audio, show synthesis, WAV export and callback timing separately. Label the dataset, run, units and statistic for each row. Report slowdowns, ties and inconclusive results alongside wins. Do not infer device latency from offline rendering.

#### Resource consumption

| Metric | Before | After | Change |
|---|---:|---:|---:|
| Peak memory | {MiB} | {MiB} | {signed change} |
| Clean build time | {seconds} | {seconds} | {signed change} |
| Executable size | {bytes} | {bytes} | {signed change} |

Include all other measured resource costs and split rows by workload when they differ. Calculate signed change as `100 × (after / before − 1)` percent. For a zero baseline, show the absolute difference. Explain material trade-offs, including extra dependencies, memory or CPU use.

#### Was it worth it?

Give a direct verdict of **Keep**, **Conditional**, **Revert** or **Insufficient evidence** and explain it in plain language. Compare the final build with both the starting version and the fast reference. State which resource trials helped or lost speed. Quantify absolute costs as well as percentages, including memory per process and extra seconds per build. Explain who pays each cost, how often, and whether it fits the expected workload. If relevant, contrast one desktop instance with concurrent workers, or frequent developer builds with occasional releases. Identify the conditions that would reverse your recommendation. State assumptions when deployment limits are unknown.

#### Optimizations implemented

| Change and origin | Workload | Before | After | Isolated speedup | Paired wins |
|---|---|---:|---:|---:|---:|
| {change and provider} | {input} | {time} | {time} | **{ratio}×** | {wins}/{pairs} |

Give each retained change its own row. Explain what it does and credit Zuse, a third-party library or project-specific work. Use each isolated comparison's own baseline and identify any comparison that removed one change from the combined build. If nothing qualified, say so.

#### Verification

Report correctness and output comparisons, paired wins by workload, repeatability, remaining risks and cleanup results. Give the Zuse commit, validation result, checklist outcome counts and unresolved items. Attach or link the filled `ZUSE-CHECKLIST.json` and available raw timings, including for partial runs. Include commands, changed files and rejected or skipped candidates in the checklist. Keep the files private and review paths and package names before sharing. Exclude secrets, customer data, absolute machine paths and raw inputs.

#### Total speedup — {ratio}× on {independent workload}

**{before} → {after} · {throughput change} · {wins}/{pairs} paired wins**

Use a direct comparison of the starting version and the final combined build on the independent workload. State the measured scope and any material regressions. If distinct workloads have no measured combined run, give separate totals. Never combine overlapping component metrics into a headline figure.

If Zuse helped, end with the following optional link. Leave starring to the user.

[★ Star Zuse on GitHub](https://github.com/bleuclid/zuse)

### Measurement rules

- For equal work, divide median baseline time by median candidate time. For throughput measurements, divide candidate throughput by baseline throughput. For latency percentiles and maxima, compare the same statistic on both sides. Calculate from unrounded data and display three decimals, using more near parity. A ratio below 1× is a slowdown. Keep the median of paired ratios used for qualification separate from the displayed ratio of medians.
- If reporting percentages, throughput gain is `100 × (ratio − 1)` and elapsed-time reduction is `100 × (1 − 1 / ratio)`. Never add or multiply individual gains to obtain a total.
- Label component-only measurements, training results and comparisons against a partial build. If a change was measured only in combination, write “Measured together” in its row. Never attribute the combined gain to each change or present a component timing as an application speedup.
- If no change qualifies, say so. If the combined result lacks independent evidence, write **Total speedup — unverified** and explain what is missing. Do not invent a multiplier. Report any material regression alongside the total. Recheck after changes to the platform, code, dependencies or data. Never publish automatically.
