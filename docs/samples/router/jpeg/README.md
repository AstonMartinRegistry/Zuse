# JPEG to owned RGBA8

Try direct RGBA output from zune-jpeg 0.5.17 for tile-like images. It beat image 0.25.10 in 185 of 192 paired tile trials. Both use the same decoder. The timings compare complete API paths, including setup, allocation and conversion. For noisy images the difference was small.

[Source](src/main.rs) · [Paired nanoseconds](rounds.csv) · [Analysis](report.py)

| Generated input | Direct vs image into_rgba8 | Direct vs Rust RGB expansion |
|---|---:|---:|
| 8×8 color tiles, 256 or 257 × 193 pixels | 1.213–1.243× | 1.606–1.676× |
| Random pixels, same sizes | 1.018–1.029× | 1.045–1.063× |
| Tiny crops, 1×1 and 8×8 pixels | 1.855–1.919× | 0.991–1.014× |

The Rust control requests RGB from zune-jpeg and appends opaque alpha per pixel. Tiny crops show little difference between the two direct decoder paths. The benchmark uses permissive options with dimension limits disabled only on small generated inputs. Keep application limits and validate error handling on external data.

Each range spans medians of paired control time divided by direct time across two seed sets, two sizes and two processes per build. Tiny combines both fields. Each seed set used a separate release build. Each process ran six warmups and 24 measured rounds per fixture, rotating through all six method orders. The order column records image (i), Rust (r) and direct (d). Each measured call returned a new frame. Verification and final output destruction were outside the timer. An earlier pilot was excluded after process accounting failed.

These synthetic quality-85 inputs were repeatedly decoded on a shared Apple M1 Mac running macOS 14.4.1 with rustc 1.100.1. Test real photos, other JPEG layouts and target CPUs before switching. The three paths share decoder code, limiting independent correctness checks.

## Reproduce

From this directory, check the recorded pair counts and ratios. Then verify dimensions and every output byte on 60 edge cases and 16 generated fixtures. The source embeds the original four numeric seeds so no input files are required.

```sh
python3 -B report.py
cargo run --locked --release -j 1 -- check
```

Collect new measurements in an empty directory.

```sh
set -eu
mkdir replay
for build in main confirm; do
  cargo build --locked --release -j 1 --target-dir "target/$build"
  for size in regular tiny; do
    for run in A B; do
      "target/$build/release/jpeg-screen" "$build" "$size" "$run" > "replay/$build-$size-$run.csv"
    done
  done
done
python3 -B report.py replay
```
