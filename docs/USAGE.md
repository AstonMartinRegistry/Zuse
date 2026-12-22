# Zuse 0.1.0-alpha.3

Zuse helps you test build settings on your Rust project and use faster algorithms where they fit. The Cargo command is optional. The root crate forbids unsafe Rust. The optional JSON parser dependency includes reviewed unsafe code for string handling.

## Run the demo

Use a checkout of this repository or the complete source bundle. The preview includes local dependencies and is unavailable through crates.io. Use Rust 1.88 or newer. The scanner needs Python 3.11 or newer. Review [use and attribution](../NOTICE.md) before adopting code.

From a fresh checkout, try the included record formatter. These commands for macOS and Linux install the tool under a new temporary directory and run the example in a subshell. Your project and shell configuration stay unchanged.

```sh
(
  set -eu
  run="$(mktemp -d)"
  cargo install --path . --locked --features tuner --bin cargo-zuse --root "$run/tool"
  export PATH="$run/tool/bin:$PATH"
  cd docs/samples/record-reuse
  cargo zuse select --bin record-reuse --candidate reuse \
    --out "$run/results" --confirm-arg confirm -- screen
)
```

Look for **Selected candidate-1** or **Selected baseline**. The first means buffer reuse won twice. The second keeps the original implementation. Either outcome is valid. The tool prints the measured binary and report paths. A changed output or failed job stops selection. [Read the example](samples/record-reuse/).

## Match a benchmark to the code

The homepage includes both packaged APIs and separate upstream patches. Check the implementation before comparing timings.

| Benchmark | What to test | What the same-named Cargo feature provides |
|---|---|---|
| Identifier conversion | [ztext patches for heck](../ztext/) | Search and number formatting |
| Glob matching | [zglob patches for glob](../zglob/) | A pattern matcher with specialized paths |
| BERT and MiniLM | [ztoken development stack](../ztoken/) | Whitespace-based WordPiece segmentation only |
| Typed JSON | [zjson-parse](../zjson/) | The patched parser, available through the explicit API |

## Choose a tool

| Goal | Start with | Result |
|---|---|---|
| Find relevant code | `python3 scripts/router.py --project ../my-rust-project --summary` | Candidate operations with source locations or dependency clues |
| Understand a match | `python3 scripts/router.py --operation record-reuse` | Controls, changes, limits and checks |
| Find your binary | `cargo zuse inspect` | Cargo targets, features and dependency hints |
| Compare build settings | [cargo zuse tune](#try-the-tuner) | Compiler profile measurements |
| Compare implementations | [cargo zuse select](ROUTING.md#build-time-selection) | A measured binary and its feature set |
| Use an API directly | [Cargo features](#optional-crate-bundles) | Only the modules you enable |

Run Python commands from Zuse. Run installed Cargo commands from your target project. Replace the example path and operation with your own. The scanner never rewrites code. Add the alternatives you want to test behind Cargo features before using `select`. For a server or library use a representative benchmark harness.

## Intelligent routing

Prefer build-time selection for stable workloads. For batches that change over time, the root API [Route::calibrate](../src/route.rs) compares two supplied functions on each of your calibration batches. Use the [routing guide and Rust example](ROUTING.md) to enable the four built-in batch routes. Profile recommendations work without installing the library.

## Which code runs?

The [Crate Map](ROUTER.md) lists each implementation and its baseline. A Zuse feature can expose an upstream dependency unchanged. For example, `zbase64` calls base64-simd and `zlz4` calls lz4_flex. The native [lz4 comparison](samples/router/lz4-paired/) uses a separate dependency. Zuse supplies the page and rank selectors, the JSON lookup helper and record buffers. The typed JSON parser uses a patched serde_json backend.

## Optional crate bundles

<details>
<summary>Feature list, dependencies and examples</summary>

Enable only the groups you use. For a checkout next to your project, add this dependency in Cargo.toml.

```toml
[dependencies]
zuse = { path = "../zuse", features = ["ztext", "zio", "zsort"] }
```

| Feature and module | APIs | When to try it |
| --- | --- | --- |
| `phase3` | `routing::{sort, utf8, decimal, search}` | Calibrate repeated batches against the current implementation and fall back on ineligible inputs. |
| `ztext` | `memchr`, `aho_corasick`, `itoa` | Reuse a literal finder, match many patterns or append decimal integers. |
| `zio` | `bytes`, `bstr` | Preallocate fragmented messages or compare byte readers with Zuse’s bounded `ByteLines` and `VisitError`. |
| `zsort` | `itertools` | Compare shallow top-k selection with Zuse’s `page_by`, `by_u64` and `copy_by_u64` for pagination or full sorting. |
| `zglob` | `Pattern` | Compile a case-sensitive UTF-8 glob once for many paths. Use ordinary string methods when the literal is known. |
| `zglob-set` | `zglob::{Glob, GlobSet, GlobSetBuilder}` | Get all matching rule IDs with globset. Verify byte wildcards and brace alternation. |
| `zimage` | `jpeg_rgba`, `jpeg_rgba_with` | Decode directly into RGBA8 with dimension and output limits. Keep the existing decoder when orientation, color profiles, metadata or detailed errors matter. |
| `zstats` | `percentiles_with_top`, `percentiles`, `nth_many_u32` | Exact u32 ranks on a read-only batch. P0 is the minimum. Other integer percentiles use nearest rank, without interpolation. |
| `zmap` | `sum_by_key`, `aggregate`, `aggregate_borrowed` | Sum u64 values by string with checked overflow or combine values with custom callbacks. |
| `zutf8` | `verify`, `from_utf8` | Compare smoothutf8 for boolean checks and simdutf8 for complete buffers with error positions. Keep standard Rust for small or frequently invalid data when it wins. |
| `zbase64`, `zlz4` | `zcompress::base64`, `zcompress::lz4` | Use base64-simd and lz4_flex raw blocks. Enable both with `zcompress`. Preserve alphabet, padding, output bounds and frame format. |
| `zsystem` | `ResponseBuffer`, [RecordBuffers and increment](samples/record-reuse/) | Reuse byte or record buffers and count recurring keys. Oversized capacity is released on the next write. No global allocator change or secure erasure. |
| `zjson`, `zjson-parse` | `resolve`, `resolve_mut`, `zjson_parse::from_slice` | Enable the paths for dynamic lookup and typed parsing independently. See the compatibility details below. |

### Percentiles and top rows together

Enable `zstats` and call the combined method when both answers use the same read-only u32 slice. Its second output contains original row indices with stable ties. A missing sample for a requested percentile or a percentage above 100 returns `None`. The limit is clipped. [Measurements and limits](samples/phase-two/).

```rust
let (p, rows) = zuse::zstats::percentiles_with_top(&[40, 90, 90, 20], &[50, 95], 2).unwrap();
assert_eq!(p, [40, 90]);
assert_eq!(rows, [1, 2]);
```

### Development APIs

Use a local checkout. These candidates need independent confirmation before deployment. The [combined dashboard example](samples/combined/) uses `ztext`, `zstats`, `zmap` and `zsort` in one program. Keep a tuned Rust control and test both repeated and unique keys.

- `ztext::ByteMatcher` searches for a 2–64 byte literal with at most one byte edit, including adjacent swaps. Use exact search when no edits are allowed. It does not implement Unicode character distance or general regex syntax.
- `ztext::parse_fixed::<2>(b"12.34")` returns `Some(1234)`. This accepts unsigned ASCII with exactly two fractional digits. Choose the scale explicitly. Reject unsupported input instead of silently rounding.
- `ztoken::WordPiece` segments whitespace-separated text using a vocabulary with `##` continuations. It returns original byte offsets, rolls back incomplete words and uses a caller-defined byte limit. It skips normalization, special tokens, punctuation splitting and padding. Keep the original tokenizer when those steps are needed.
- `zcompute::square_f64` multiplies square row-major matrices into caller storage with fused multiply-add. Compare against optimized BLAS. Check rounding, special values, dimensions, and sparse or identity inputs before switching.


```rust
use zuse::ztext::memchr::memmem::Finder;

let finder = Finder::new("error");
assert_eq!(finder.find(b"log: error"), Some(5));
```

Enabling a feature alone leaves existing calls unchanged. Prefer a direct upstream dependency when you need only one crate. Measure the chosen call on your inputs. The [Crate Map](ROUTER.md) lists comparisons and limitations.

</details>

## Try the tuner

<details>
<summary>Install, compare builds and check the chosen profile</summary>

Use [cargo zuse select](ROUTING.md#build-time-selection) for feature-gated implementations and `cargo zuse tune` for compiler profiles. Both use the same installation.

Run the install command from the repository root. It builds a local Cargo subcommand. No package has been published.

```sh
cargo install --path . --locked --features tuner --bin cargo-zuse
```

From a trusted project with an up-to-date Cargo.lock, list binary targets and dependency-specific suggestions.

```sh
cargo zuse inspect
```

For `tokenizers`, inspection gives separate guidance for each resolved version. It does not upgrade dependencies or apply patches. Check the active dependency path and features with [the agent checklist](../ztoken/#agent-checklist) before changing code.

Choose a short, deterministic workload that produces a checksum or another stable result on standard output. Replace the package name, binary and flags below with those of your program.

```sh
cargo zuse tune --package example --bin summarize --out ../zuse-run \
  --confirm-arg second.csv -- first.csv
```

Zuse builds the current release profile, one codegen unit, ThinLTO with one codegen unit, and fat LTO with one codegen unit. It rotates the execution order within pairs. With six pairs it requires a median speedup of at least 3% and wins in at least five pairs. The fastest qualifying variant must meet both thresholds again. Repeat `--confirm-arg` for each argument of an independent confirmation workload. Omit it to repeat the original workload. Set `--pairs` to an even count from 4 through 100. Use `--features a,b` to enable the same features for every build and pass the same features to your final test and build. Add `--offline` before `--` for cached projects.

Read `results.json` in the new output directory for build time, executable size and paired elapsed times in nanoseconds. If the winner repeats, try the generated file with your full test suite and build.

```sh
cargo --config ../zuse-run/recommended.toml test --release --locked
cargo --config ../zuse-run/recommended.toml build --release --locked
```

**Limits.** Allow disk space for four separate release builds. Run only programs you trust that terminate on their own and are safe to run repeatedly. With default settings Zuse launches the program up to 54 times. The tuner supplies closed stdin, inherits the environment and working directory, and limits each direct workload process to 60 seconds by default. Set `--timeout SECONDS` for slower programs. Build steps and descendants are outside that limit. Avoid programs that start subprocesses. It checks exact nonblank stdout up to 1 MiB and successful exit codes. It does not compare stderr or files, verify numerical tolerances or check all application behavior. Avoid servers and commands with side effects. Measurements include process startup. Use representative data, quiet hardware and a second workload. The command rejects CARGO_PROFILE_RELEASE_LTO and CARGO_PROFILE_RELEASE_CODEGEN_UNITS overrides. Check other build flags before interpreting results. Build cost and executable size are reported separately from runtime. Zuse writes its results to a new directory and does not rewrite Cargo.toml.

</details>

## Library

<details>
<summary>Add Zuse to Cargo.toml and use the core API</summary>

Add Zuse as a path dependency from a sibling project. Adjust the path for the extracted directory.
```toml
[dependencies]
zuse = { path = "../zuse" }
```

```rust
let values = [30, 10, 20, 20];
assert_eq!(zuse::stats::nth_many_u32(&values, &[3, 0, 2]), [30, 10, 20]);
let contains = zuse::find::Finder::new("rust");
assert!(contains.contains("trust"));
let mut rows = [(3, "a"), (1, "b"), (3, "c")];
zuse::sort::by_u64(&mut rows, |r| r.0);
assert_eq!(rows[1], (3, "a"));
```

Use `cargo test --locked --release` here. To try whole-program optimization in a consumer, pass `--config /path/to/package/profiles/lto.toml` to Cargo before `build --release`. Measure build time, memory and runtime for your application. The profile leaves CPU targeting alone.

</details>

## Optional typed JSON parsing

<details>
<summary>Parse text-heavy records with zjson-parse</summary>

Use a sibling Zuse checkout or the extracted source bundle. For a Git dependency, pin the reviewed commit in your project. Keep your existing serde_json dependency for other call sites.

```toml
[dependencies]
zuse = { path = "../zuse", features = ["zjson-parse"] }
serde = { version = "1", features = ["derive"] }
```

```rust
#[derive(serde::Deserialize)]
struct Issue {
    title: String,
    number: u64,
    body: Option<String>,
}

fn parse_issues(bytes: &[u8]) -> zuse::zjson_parse::Result<Vec<Issue>> {
    zuse::zjson_parse::from_slice(bytes)
}
```

This experimental feature bundles [a modified serde_json 1.0.157](../zjson/parser/) with default parser settings. It supports borrowed fields when the input permits borrowing. Its `Error` type is distinct from `serde_json::Error`. Check error handling at the call site. Your application's serde_json features, including `raw_value`, `float_roundtrip` and `arbitrary_precision`, do not carry over. Keep the existing parser where these settings matter.

Agents should [check the backend](TYPED-JSON.md#agent-decision) and automatically benchmark compatible text-heavy typed imports. Keep serde_json for [integer arrays](TYPED-JSON.md#integer-arrays) unless the full release application shows a repeatable gain. To also use the dynamic helpers, enable `features = ["zjson-parse", "zjson"]`. Neither feature replaces the application's parser automatically.

</details>

## Optional JSON lookups

<details>
<summary>Read and edit dynamic fields with zjson</summary>

Enable `zjson` when your application already parses JSON into a `serde_json::Value` and reads or edits many paths that change per request. This feature works independently of the Cargo tuner.

```toml
[dependencies]
zuse = { path = "../zuse", features = ["zjson"] }
serde_json = "1"
```

```rust
use serde_json::json;
use zuse::zjson::{resolve, resolve_mut};

let mut order = json!({"items": [{"price": 42}]});
let path = "/items/0/price";
assert_eq!(resolve(&order, path), Some(&json!(42)));
if let Some(price) = resolve_mut(&mut order, path) {
    *price = json!(39);
}
assert_eq!(order["items"][0]["price"], 39);
```

Both functions borrow the document. Missing paths return `None`. An empty path selects the root. In a key, encode a slash as `~1` and a tilde as `~0`. The helper follows serde_json 1.0.157 lookup semantics for malformed escapes. Validate strict syntax separately. For a few stable paths, compare direct access or preparing the paths once.

The feature keeps the installed parser unchanged. The package includes an example that compares standard lookup with the helper on your own inputs. From this checkout, provide a JSON document and a second file containing an array of pointer strings such as `["/items/0/price"]`.

```sh
cargo run --release --locked --features zjson --example zjson -- order.json paths.json 10
```

The example reads both files and edits only in memory. Each line gives operation, path count, round, repetitions, standard elapsed ns and helper elapsed ns. It includes parsing and dropping the document.

</details>

## Choosing an API

<details>
<summary>Select pages, ranks and text operations</summary>

- For many ranks on the same input, call `stats::nth_many_u32` once. Ranks are zero-based and may repeat. Invalid ranks panic. Bounded selection uses one usize per bucket up to 2²⁰ bins. Larger bounds use the general algorithm after validation.
- For small records with few varying key bytes, measure `sort::copy_by_u64`. The general `sort::by_u64` keeps indices for non-Copy values. Both have linear scratch costs. Compare against standard stable sorting on your inputs.
- Build `find::Finder` once per repeated query. Use `ShortFinder` for short patterns only. Repeated prefix matches can make it slow.
- Reuse `itoa::Buffer` for formatting. A custom Integer implementation must return a valid slice offset and UTF-8 or formatting will panic.

The checkout includes research patches and measurements. No upstream patches are applied automatically.

### Stable pages and clustered ranks

```rust
let prices = [20, 10, 20, 30];
let page = zuse::sort::page_by(&prices, 1, 2, Ord::cmp);
assert_eq!(page, [0, 2]);
let timestamps = [65_536, 65_535, 65_534, 65_537];
assert_eq!(zuse::stats::nth_many_clustered_u32(&timestamps, &[1, 3]), [65_535, 65_537]);
```

Choose `page_by` for a small page of a large unsorted collection. It returns original indices, breaks ties in input order and leaves the data alone. It can allocate one index per element. The clustered and general rank entry points now share the same adaptive implementation. Neither rank function accepts out-of-bounds ranks.

Run the library tests with `cargo test --release --locked --all-features`.

</details>

## Phase three research

<details>
<summary>Experimental sort, UTF-8, formatting and search APIs</summary>

The Cargo feature `phase3` exposes both [calibrated routes](ROUTING.md) and the four direct functions below. Existing calls stay unchanged. See [controls, recorded losses and raw timings](samples/phase-three/).

```rust
use zuse::phase3::{append_sorted_bytes, append_u32_lines, verify_field, AdaptiveSet};

let mut bytes = Vec::new();
append_sorted_bytes(&[3, 2, 2], &mut bytes);
assert_eq!(bytes, [2, 2, 3]);
let mut lines = String::new();
append_u32_lines(&mut lines, &[4, 12]);
assert_eq!(lines, "4\n12\n");
assert!(verify_field(b"GET /index"));
let set = AdaptiveSet::new(&[b"GET", b"POST"]).unwrap();
assert!(set.is_match(b"GET /index"));
```

Reuse output buffers and compile dictionaries outside the loop. Unsupported dictionaries return None. Keep the original search path available. Use a validator with error offsets when the caller needs diagnostics.

</details>
