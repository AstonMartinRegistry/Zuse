# Reuse buffers for numbered records

Enable `zsystem` for workloads that format numbered keys, uppercase a space-delimited record and count recurring strings. This changes how the application uses memory and leaves the global allocator alone.

```rust
use std::collections::HashMap;
use zuse::zsystem::{RecordBuffers, increment};

let mut counts = HashMap::new();
let mut buffers = RecordBuffers::new(4096);
for id in [7_u32, 8, 7] {
    let (original, upper) = buffers.write(|line| {
        line.push_str("node disk");
        zuse::itoa::push(line, id);
    });
    for key in original.split(' ') {
        increment(&mut counts, key).expect("count exceeds u32");
    }
    println!("{upper}");
}
assert_eq!(counts["disk7"], 2);
```

Both strings borrow the buffers until the next write. Uppercasing preserves empty fields and replaces literal spaces with commas. Tabs stay intact. Unicode uses Rust uppercase conversion per field. This is not a CSV encoder. Each string releases capacity above the configured byte limit at the start of the next write. One oversized record can still use more memory. Clearing does not erase secrets.

Use `increment` separately for frequent key hits. It borrows on lookup and allocates only when inserting a missing string. It returns None without changing the count on overflow. Mostly unique keys can lose to the standard entry API. Measure both. The map size remains the caller's responsibility.

The [full allocation application](alloc/) reached **1.317×** stock Rust with automatic selection on Apple Silicon. It includes tree construction, memory churn and cross-thread messages alongside the string work.

## Reproduce the local comparison

After [installing the tuner](../../USAGE.md#try-the-tuner), run from this directory with a fresh output path.

```sh
cargo zuse select --bin record-reuse --out .zuse-new \
  --candidate reuse --confirm-arg confirm -- screen
```

The [example](src/main.rs) generates 3–10 fields per record from 256 recurring keys. The baseline formats temporary strings, creates new record buffers and builds an owned key for every map entry lookup. Both paths use a single ASCII pass for uppercase output and produce a digest and the full sorted count table.

In one [Apple Silicon run](measurements.json), the packaged implementation won 10/10 pairs on each input. It reached 3.27× on 100,000 records and 3.35× on 120,000 records with another seed. These ratios cover the combined changes on this synthetic input. [The earlier six-program experiment](../selected-six-b41b11c/) measured the prototype in a larger application including unrelated allocation work.
