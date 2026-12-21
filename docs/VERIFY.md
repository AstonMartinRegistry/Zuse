# Verify the checkout

[Review the six-application measurements](samples/selected-six-7229113/) and run `python3 -B scripts/audit.py` to validate the published records. Timing a new build requires the corresponding benchmark fixtures.

For the complete release check, run `bash scripts/verify-release.sh` from a clean Git checkout. Use a current stable Rust toolchain, Git and Python 3.11+. The script validates the catalog, benchmark records, parser sources, tests, package metadata and extracted source bundle. The upstream JSON stream test opens a temporary listener on `localhost:20000`. The standalone Cargo archive needs local overrides for zio, zmap and the JSON parser. Distribute the full source tree for this preview. Review [the usage terms](../NOTICE.md) before sharing it.

Run `bash scripts/check.sh` to verify the routing profiles against both sets of recorded results, the local matcher, default features and optional batch routes. Follow the [held-out benchmark](samples/routing/) to test the routing decision on this CPU. The selected implementation can vary. Run `bash scripts/package-source.sh` to verify the catalog and tests from the extracted archive.

Run commands from the repository root. The root crate uses Rust 2021. The command and the isolated experimental crates were tested with Rust 1.100 on Linux x86-64. The allocator targets Linux. The root crate passed `cargo +1.88.0 check --release --locked --all-features --all-targets` on Apple Silicon. The separate benchmark projects may require newer toolchains.

```sh
cargo test --locked --release --all-features
cargo test --release --locked --no-default-features
cargo test --release --locked --features zjson-parse
cargo test --release --locked --features zjson-parse,zjson --test typed_json
cargo test --release --locked --features zjson
cargo test --release --locked --features zjson,serde_json/preserve_order --test check_pointer
bash scripts/check.sh
python3 scripts/profiles.py
```

The script checks each feature independently across all targets, then runs the root suite, tests for zio and zmap, library tests for the independent Huffman and ray crates, and a Linux compile check for allocator targets. A compile check is insufficient to approve a global allocator. The CSV script validates the 48 input records and regenerates the scorecard. It requires only Python's standard library.

To exercise the installed command on synthetic data, run `bash zbuild/verify-tuner.sh`. This creates a small temporary project and four builds. It keeps its directory for inspection. Its purpose is to check the CLI and result format. A tiny synthetic program may show no improvement.

## Verify typed JSON packaging

Run `bash scripts/check-typed-json.sh` to compare the bundled parser sources with a freshly patched serde_json 1.0.157 archive and run the [parser checks](TYPED-JSON.md). Check `cargo tree --locked --no-default-features -e normal` for a default build free of both parsers. Run `bash scripts/package-source.sh` to build and test `target/package/zuse-source.tar.gz` in a fresh directory. The unpublished parser is a local dependency, so use the Git checkout or this source bundle. The root `.crate` alone loses that dependency path during Cargo packaging.

## Reproduce the library comparisons

```sh
mkdir -p target/lab
rustc --edition 2021 -O scripts/pages.rs -o target/lab/pages
rustc --edition 2021 -O scripts/offset.rs -o target/lab/offset
target/lab/pages 33437
target/lab/pages 71983
target/lab/offset 33437
target/lab/offset 71983
```

Each output row ends with baseline nanoseconds, candidate nanoseconds and their ratio. The page harness checks stable indices. The rank harness uses select_nth_unstable on a copy for a single rank and sort_unstable on a copy for multiple ranks. It checks every result against independently sorted values. [Read the baseline notes](BASELINES.md). Run on idle hardware with release settings. Processor, toolchain and data distribution affect results.

## Dependency patches

Work on a disposable copy of the exact dependency. Read its license and local instructions. Check the base files against [the input hashes](../docs/bases.tsv) when present. For each patch in the component's specified order, run `git apply --check /absolute/path/to/change.patch` and then `git apply /absolute/path/to/change.patch` in the disposable checkout. Stop if the check fails. Do not strip line endings, force application or chain alternatives. Install any generated data listed in the module guide. Rebuild and run the original tests, differential tests and an independent workload before considering use.

## Interpreting the data

The 24-program table is two groups of 12 independent binaries, each built with four Cargo profiles. Each profile ran eight times per input. Order rotated within pairs, and timing used elapsed time on one pinned logical CPU. Other jobs ran on separate cores. Two inputs were used. For the main input each checksum matched a frozen reference. For the training input each checksum matched the ordinary release build. Rayon used its single-worker reference. The raw measurements and aggregates are included. The frozen evaluation harness and source corpora remain in the private lab.

Compare latency with latency, throughput with throughput and RSS with RSS. Larger application numbers come from separate experiments. Do not add the speedups or extrapolate one microbenchmark to the whole application.
