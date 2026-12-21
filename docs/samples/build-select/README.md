# Choosing an integer formatter at build time

This standalone application formats 50,000 IDs into a reusable string 100 times per process. Each call writes decimal digits and a newline per ID. The last complete buffer goes to stdout. The screen uses IDs below 1,000 and the held-out job uses IDs below 283. Both consist of short numbers.

After [installing cargo-zuse](../../USAGE.md#try-the-tuner), run from this directory with a fresh output path.

```sh
cargo test --release --locked
cargo test --release --locked --features buffer
cargo test --release --locked --features direct
cargo zuse select --bin format-records --out .zuse-run \
  --candidate buffer --candidate direct --pairs 10 \
  --confirm-arg holdout -- train
```

The [source](src/main.rs) selects one function at compile time. The baseline uses Rust writeln!, buffer uses itoa 1.0.19 and direct calls Zuse append_u32_lines. These are alternatives for the same call site. Use each separately.

In one [Apple Silicon trial](measurements.json), the screen measured 2.79× for itoa and 6.73× for Zuse relative to writeln!. The selected Zuse binary reached 7.26× against writeln! on the held-out job, winning ten of ten pairs. Only the finalist ran on the held-out job. These timings apply to this synthetic formatter. They do not measure the six-application suite. Executable paths in the archived report refer to the original local run.
