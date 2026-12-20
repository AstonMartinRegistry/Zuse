# Build settings by program

| Workload | Selected profile | Throughput vs default release |
|:--|:--|--:|
| aho_corasick | base | 1.00000× |
| btree | single | 1.02283× |
| csv_parse | thin | 1.03151× |
| flate_miniz | base | 1.00000× |
| game_of_life | base | 1.00000× |
| huffman | fat | 1.04407× |
| image_jpeg | fat | 1.02947× |
| image_png | base | 1.00000× |
| interp | thin | 1.08705× |
| iter_numeric | thin | 1.05312× |
| lz4 | base | 1.00000× |
| mandelbrot | base | 1.00000× |
| nbody | base | 1.00000× |
| nom_parse | thin | 1.22493× |
| petgraph_algos | base | 1.00000× |
| raymarch | base | 1.00000× |
| rayon_work | base | 1.00000× |
| regex_multi | fat | 1.07233× |
| sort | base | 1.00000× |
| spectral_norm | fat | 1.16874× |
| string_fmt | fat | 1.05543× |
| syn_parse | thin | 1.06763× |
| tokio_tasks | fat | 1.14869× |
| vec_string | base | 1.00000× |

All 12 changed builds ran faster on retest. Two gains fell below the original 3% screening threshold. We retained both in the analysis.

We compared 24 Rust benchmark programs against their own default Cargo release builds on one Linux x86-64 host. The only changes were build settings. Timing includes process startup and excludes compilation.

1. **Choose on the first input.** We replayed the [Cargo tuner](../src/bin/cargo-zuse.rs) decision rule on the [four-profile matrix](samples/profiles.jsonl). Each candidate needed a median paired speedup of at least 1.03× and six wins in eight rounds. The fastest qualifying candidate advanced. All candidates used one codegen unit, with default, thin or fat LTO settings.
2. **Check on the second input.** The graph benchmark lost 2.5% and reverted to baseline. Eleven others had no qualifying candidate. This left 12 changes.
3. **Freeze the choices and time again.** We ran each changed binary and its baseline in 12 new pairs on the same second input, alternating order on a pinned CPU and checking every result against the reference checksum. This is a fresh timing sample on a previously seen input. We kept every result. Each unchanged program contributes exactly 1× because it retains the same binary.
4. **Report each program.** Use the median of the paired baseline time divided by tuned time. Rows marked base retain the original binary and have no new timing sample.

Run `python3 scripts/programs.py` from the repository root to reproduce the figures and see every program. The [timing script](../scripts/retest.py) records how the [fresh samples](samples/retest.jsonl) were collected in the research harness. This analysis uses archived builds and eight-round screening. The [separate parser run](parser-live.json) exercised the CLI directly.

A project's gain depends on its workload, existing release settings and hardware. Measure with representative inputs before adopting a recommendation.
