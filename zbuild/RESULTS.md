# What the headline measures

| Fresh retest | Throughput gain |
|:--|--:|
| All 24 programs, geometric mean | **+4.0%** |
| All 24 programs, median | +1.1% |
| 12 changed builds, geometric mean | +8.2% |
| Best result, nom_parse with thin LTO | +22.5% |

All 12 changed builds ran faster on retest. Two gains fell below the original 3% screening threshold. We retained both in the analysis.

We compared 24 Rust benchmark programs against their own default Cargo release builds on one Linux x86-64 host. The only changes were build settings. Timing includes process startup and excludes compilation. Each program carries the same weight.

1. **Choose on the first input.** We replayed the [Cargo tuner](../src/bin/cargo-zuse.rs) decision rule on the [four-profile matrix](samples/profiles.jsonl). Each candidate needed a median paired speedup of at least 1.03× and six wins in eight rounds. The fastest qualifying candidate advanced. All candidates used one codegen unit, with default, thin or fat LTO settings.
2. **Check on the second input.** Before applying the confirmation rule, the first choices averaged 4.0% more throughput across all 24. The graph benchmark lost 2.5% and reverted to baseline. Eleven others had no qualifying candidate. This left 12 changes.
3. **Freeze the choices and time again.** We ran each changed binary and its baseline in 12 new pairs on the same second input, alternating order on a pinned CPU and checking every result against the reference checksum. This is a fresh timing sample on a previously seen input. We kept every result. Each unchanged program contributes exactly 1× because it retains the same binary.
4. **Aggregate.** For each changed program take the median of baseline time divided by tuned time within each pair. Take the geometric mean across all 24 programs. A throughput gain of 4% corresponds to about 3.8% less elapsed time for the same work.

Run `python3 scripts/headline.py` from the repository root to reproduce the figures and see every program. The [timing script](../scripts/retest.py) records how the [fresh samples](samples/retest.jsonl) were collected in the research harness. This analysis uses archived builds and eight-round screening. The [separate parser run](parser-live.json) exercised the CLI directly.

A project's gain depends on its workload, existing release settings and hardware. Measure with representative inputs before adopting a recommendation.
