![Crates](../art/crates.svg)

# zjson · Typed parsing and dynamic fields

**Zuse patch + API** · Optional features · Zuse adds lookup helpers and an optional patched serde_json parser.

**1.333–1.339× typed, 1.500–1.514× dynamic** · serde_json 1.0.157, 100 issues or nine documents

**When to use it**

Use zjson-parse to extract selected fields from text-heavy JSON. Use zjson to read or edit many paths chosen at runtime.

## Typed JSON parsing

[Check the verified backend](../docs/TYPED-JSON.md#agent-decision), then enable `zjson-parse` and call `zuse::zjson_parse::from_slice` for the selected workload. [Cargo setup and a typed example](../docs/USAGE.md#optional-typed-json-parsing) show how to switch one importer. The optional [parser backend](parser/) includes both tested patches. No manual patching is required.

On 100 GitHub issues, an independent release application using the feature won [48 of 48 pairs](../docs/TYPED-JSON.md#public-feature-benchmark) against serde_json 1.0.157. Verify performance on your executable. The bundled parser uses its own error type and default settings. Retain the installed parser if it has required custom features.

**For integer arrays, keep stock serde_json** unless your application consistently improves. In the [four-way comparison](../docs/TYPED-JSON.md#integer-arrays), the earlier scanner alone reached 0.996–0.998× stock in the larger program. The packaged `zjson-parse` feature reached 0.984–0.986×. Both were faster than stock in the numeric-only program.

## Dynamic field lookups

Add the feature to your existing Zuse dependency or use a sibling checkout.

```toml
[dependencies]
zuse = { path = "../zuse", features = ["zjson"] }
serde_json = "1"
```

```rust
use serde_json::json;
use zuse::zjson::{resolve, resolve_mut};

let mut data = json!({"orders": [{"total/usd": 75}]});
let path = "/orders/0/total~1usd";
assert_eq!(resolve(&data, path), Some(&json!(75)));
*resolve_mut(&mut data, path).unwrap() = json!(80);
assert_eq!(data["orders"][0]["total/usd"], 80);
```

The feature uses your installed serde_json parser. It works independently of the tuner. Missing keys and out-of-range indexes return `None`. An empty pointer selects the root. Use `~1` for a slash and `~0` for a tilde in a key.

## Parsing typed GitHub issues

<details>
<summary>Original parser benchmarks and controls</summary>

**1.323×** against released serde_json 1.0.157 on the original benchmark. This experiment parses 100 GitHub issues directly into Rust structs with a title, number and optional body. It includes allocation and dropping the result. It excludes file reads and all JSON Pointer lookups.

The original scanner measured 1.1762× stock. [Six reruns](../docs/samples/typed/replay.json) with the original executable reached 1.1697–1.1746×. We then added two [inlining hints](inline.patch) to the scanner and the function that skips ignored strings. They encourage the compiler to put the code directly into its callers. The byte handling and validation logic stayed the same.

| Same typed input, three fresh-process runs | Median per 100 issues | Speed vs stock |
|:--|--:|--:|
| Released serde_json 1.0.157 | 338.59 µs | 1.000× |
| [String scanner](strings.patch) | 289.92 µs | 1.170× |
| String scanner with both hints | **256.06 µs** | **1.323×** |

The new candidate was **1.131×** as fast as the existing scanner and beat it in all 18 paired orders. [Per-process timings](../docs/samples/typed/candidate.json) cover three rounds of all six execution orders. The first sample per process was discarded. The median of the remaining three samples gives the process time. Each sample averages eight complete parses. The table gives medians of process times and medians of paired timing ratios.

### What happens in separate applications?

We [built each variant separately](../docs/samples/typed/independent.json) to see whether the result depended on linking three parsers together. Each profile ran all 24 orders, then reversed them. The control used the same compiler settings as each candidate. The separate programs returned the same typed fields.

| Build profile | Scanner alone | Hints on stock alone | Scanner and hints |
|:--|--:|--:|--:|
| Cargo release defaults | 1.177–1.181× | 0.989–0.991× | **1.275×** |
| One code generation unit | 1.196–1.202× | 1.062–1.063× | **1.308–1.311×** |

**Where it helps.** An issue importer needs only three fields and skips most of the response. The combination also beat stock by 1.30–1.33× on two typed npm inputs. When the application built a complete JSON value for numeric coordinates, the result was 0.992–1.009× stock. [Other inputs](../docs/samples/typed/controls.json) include reformatted issue data and full JSON values.

**Status.** Experimental. The `zjson-parse` backend uses [strings.patch](strings.patch) and [inline.patch](inline.patch) in that order. The separate `zjson` feature only enables dynamic lookups. [Independent verification](../docs/TYPED-JSON.md) found no output mismatch in the tested cases. The [integer-array tests](../docs/TYPED-JSON.md#integer-arrays) distinguish directly patched builds from the packaged feature.

**Evidence.** Run `python3 scripts/typed_json.py` from the repository root. [Original harness](../docs/samples/typed/fresh.rs) · [Independent harness](../docs/samples/typed/solo.rs). Both ran on Linux x86-64 with Rust 1.100.1 and a pinned CPU. The original harness used one code generation unit and selected the parser by argument. The separate builds used distinct target directories and binary hashes. We discarded a preliminary build that reused the same executable, along with parallel trials that shared an output file. The original fixture was 489,103 bytes with SHA-256 `518bfc969f3061d398ce0d3bed11cc93cb6d2fe7c1b3595ea23fcd85220e63b7`. Input contents are excluded.

### Comparing with simd-json on the same issues

The [separate comparison](../docs/samples/typed/alternatives.rs) checks equality of all 100 typed records before timing. All methods return owned titles and bodies. A caller who can borrow a full document has a different tradeoff, covered in the dynamic lookup study below.

| Parse and drop 100 typed records | Median time, two process orders | Zuse speed relative to that method |
|:--|--:|--:|
| Scanner with both inlining hints | 271.0–271.3 µs | 1.00× |
| Stock serde_json 1.0.157 | 340.4–343.3 µs | 1.25–1.27× |
| simd-json 0.15.1, reused work buffers and input copy | 399.3–400.3 µs | 1.47–1.48× |
| simd-json, reused work buffers and prepared mutable inputs | 411.2–420.3 µs | 1.51–1.54× |
| simd-json, fresh allocation and input copy | 792.5–800.2 µs | 2.90–2.96× |

This comparison used one release executable with one code generation unit. It rotated the five methods over 24 measured rounds after warmup and reversed the order on repeat. Each time is a median per parse. Each ratio is the median of paired times. The prepared mutable case uses eight distinct input copies created outside the timer. Reusing one scratch copy can have different cache behavior. Compare only within this study. [Forward samples](../docs/samples/typed/control-A.csv) · [Reverse samples](../docs/samples/typed/control-B.csv). Columns give method, round, parses and total nanoseconds.

</details>

## Packaged benchmark

<details>
<summary>Nine-document results and reproduction commands</summary>

We ran the same [example program](bench.rs) from the Cargo archive against the released and patched parsers. With each parser the program measured standard and Zuse lookups on owned documents. Each cell compares with the released parser and standard lookup in the corresponding build profile.

| Cargo release, 521–4,096 paths per document | Read | Edit |
|:--|--:|--:|
| Optional feature with stock parser | **1.511–1.526×** | **1.495–1.500×** |
| Experimental parser with standard lookup | 1.096–1.101× | 1.090–1.092× |
| Optional feature and experimental parser | **1.715–1.735×** | **1.736–1.752×** |

The combined build beat stock on all nine documents in both orders for these batches. The parser patch alone fell to 0.91× on one ticket-catalog read. For one path the optional helper alone measured 1.002–1.023× across the runs. Changing to one code generation unit gave combined results of 1.750–1.773× on reads and 1.677–1.757× on edits. Keep the default profile unless your workload benefits.

**Elapsed time.** Adding the per-document medians for one pass over all nine inputs gave 30.85–31.33 ms for stock reads, 23.55–23.74 ms for the feature and about 20.97 ms for both changes. This sum weights larger jobs more heavily than the geometric means above.

**Method.** Linux x86-64, Rust 1.100.1, one pinned thread per run on a shared machine. Document order reversed between runs. Parser builds alternated by case. Standard and Zuse calls alternated over eight measured pairs after warmup. Each timed call parsed the bytes, visited the supplied paths and dropped the document. Edits replaced selected values with null. Path generation and file access were outside timing. The driver checked reference identity for reads and equality after edits. The two builds also produced byte-identical serialized documents before and after edits.

Run `python3 scripts/pointers.py` to recompute the figures. It takes the median time for each method on each document and the geometric mean of the nine ratios. Each [measurement file](../docs/samples/pointers/matched-forward-stock.txt) records document, operation, path count, round, repetitions, standard ns and helper ns. The `matched` files use default release settings. The `unit` files use one code generation unit. The original input files are private.

### Try your own document

Run this from the repository root. Use a JSON document and a second file containing an array of pointer strings such as `["/orders/0/total~1usd"]`.

```sh
cargo run --release --locked --features zjson --example zjson -- orders.json paths.json 10
```

Each output row gives operation, path count, round, repetitions and elapsed nanoseconds for standard and Zuse lookup. The example edits only in memory. Append `reverse` after the repeat count to reverse the order.

### Compare both changes

The separate [string-scanning patch](strings.patch) targets serde_json 1.0.157. It searches for quotes, backslashes and control bytes together. The [typed issue study](#parsing-typed-github-issues) also tests two extra inlining hints. The packaged lookup benchmark used the scanner alone for its parser change. Its combined numbers predate the two-patch `zjson-parse` feature. Numeric feeds can slow down.

To reproduce the combined build, work in a disposable checkout. Apply the patch to a private copy of the matching dependency, then point the top-level Cargo workspace at the patched copy. Keep the registry cache unchanged.

```sh
git -C ../serde_json-1.0.157 apply --check "$PWD/zjson/strings.patch"
git -C ../serde_json-1.0.157 apply "$PWD/zjson/strings.patch"
```

```toml
[patch.crates-io]
serde_json = { path = "../serde_json-1.0.157" }
```

Run `cargo update -p serde_json --precise 1.0.157`, verify the path with `cargo tree --features zjson` and repeat the example. Check the lockfile for unrelated changes. Before considering the patch for an application, test its parser features, invalid input, escape boundaries and error offsets.

</details>

## Reading or changing many fields at once

<details>
<summary>Lookup experiments and prepared paths</summary>

An analytics service reads hundreds of nested values from each API response. For dynamic JSON Pointer paths, [pointer.rs](pointer.rs) borrows ordinary keys and decodes escaped keys only when necessary. Compare `zuse::zjson::resolve(&value, path)` or `zuse::zjson::resolve_mut(&mut value, path)` with the matching stock method. It follows that library’s handling of invalid tilde escapes. Use a separate validator if strict syntax is required.

The original standalone experiment used a different build and benchmark driver. Its 1.83–1.84× combined result did not repeat in the packaged benchmark above.

| Parse plus 521–4,096 field operations | Reads | Edits |
|:--|--:|--:|
| Helper only | 1.580–1.583× | 1.583× |
| String parser patch only | 1.105× | 1.112–1.114× |
| Both changes | **1.834–1.840×** | **1.833–1.836×** |

Each value compares with released serde_json parsing a byte slice into Value and using pointer or pointer_mut. The ratios are geometric means over nine documents, including API responses, GitHub events, a ticket catalog and build metadata. Queries came from actual leaf locations. They were generated in advance. Each measurement includes parsing, visiting the requested fields, setting the fields to null for edits and dropping the result. This measures a batch of operations. The numbers do not describe parsing speed alone.

**Choose based on ownership.** In an independent read comparison across the same nine documents, simd-json 0.15.1 with a borrowed document and reusable work buffers reached 2.68–2.69× the stock baseline, even including a fresh input copy. Prefer that option when the data can borrow the input. When both parsers produced an owned serde_json::Value, the Zuse combination was 5.6–7.0% faster than the tested simd-json setup with reused buffers. Check the target data types and parser semantics before switching.

One field per document gave the helper alone 1.006–1.016× on reads. Escaped keys showed little benefit in a separate test. For a known schema or repeated paths, also time direct field access or preparing the paths once. The string patch can slow down numeric workloads.

Two passes reversed the parser order. Each binary alternated the helper and standard methods with eight measured pairs. Run `python3 scripts/pointers.py` at the repository root to recompute these results. Input contents stay private. Each row in the sample files under `docs/samples/pointers` records the document, operation, path count, round, repetitions and elapsed nanoseconds without and with the helper.

The serialized results matched before and after 45,114 edits on 13 path sets, including overlapping sets. Another 200,000 generated documents matched after 1.2 million read and edit attempts spanning escapes, Unicode and different key lengths. The lab used Linux x86-64 with the default map implementation. Keep both changes experimental until checked with the target application’s features, inputs and error handling.

### When paths repeat

With the stock serde_json 1.0.157 parser, the helper alone reached **1.60–1.64×** the standard pointer method for 512 reads on one document. For a single lookup the two were effectively tied. If the same paths recur, split and unescape each path once and reuse those segments.

| Paths per document | Parses per batch | Helper vs stock | Helper vs preparing paths once per batch |
|---:|---:|---:|---:|
| 1 | 1 | 0.99–1.01× | 0.99–1.01× |
| 128 | 1 | 1.22–1.24× | 1.11–1.12× |
| 512 | 1 | 1.60–1.64× | 1.07–1.21× |
| 512 | 4 | 1.59–1.61× | 1.00–1.02× |
| 512 | 16 | 1.63–1.64× | 0.94–0.95× |

These are [forward](../docs/samples/pointers/plan-forward.txt) and [reverse](../docs/samples/pointers/plan-reverse.txt) runs of the compact prepared-path control. Each batch parsed and dropped the same input anew for every pass. The control stored path segments together, borrowed unescaped keys and parsed array indexes during traversal. If paths were already prepared before timing, the helper reached only 0.91–0.94× their speed at 512 lookups on one document.

For each of three documents covering maps, GitHub events and Apache builds, we took the median paired ratio over eight rotations, then the geometric mean across documents. The log columns give input, paths, batch size, round, method and nanoseconds. Methods 0–3 are stock, helper, prepare once and already prepared. The script above prints all three comparisons. File reads and query generation are excluded.

[An additional test](check_pointer.rs) matched the stock reader and editor on 3,780 cases with each of the default and preserve_order maps. It checks object keys, array indices, Unicode, escapes, missing values, reference identity and serialized mutations. The test now imports the public Zuse API. Run `cargo test --locked --features zjson --test check_pointer` and repeat with `--features zjson,serde_json/preserve_order`.

</details>

[Benchmark details](../docs/samples/selected-six-7229113/#component-measurements)
