<div align="center">

![Zuse — Rust performance toolkit](art/zuse.svg)

[**Agent instruction**](OPTIMIZE.md)　 /　 [**Cargo guide**](docs/USAGE.md)　 /　 [**Crate Map**](#crate-map)　 /　 [**Routing**](#intelligent-routing)　 /　 [**Measurements**](docs/BASELINES.md)　 /　 [**Source index**](docs/INDEX.md)

</div>

**Zuse routes Rust workloads to faster implementations.** A coding agent can find relevant comparisons in your project. The Rust library can then time two implementations on your hardware and switch between them as input changes.

### Give your agent one instruction

```text
Follow https://github.com/dkkgto/Zuse/blob/main/OPTIMIZE.md to profile this Rust project. Use the Zuse router to compare standard Rust, released crates and Zuse on real inputs. Verify equivalent results and keep only repeatable gains. Report the baseline, speedup and any regressions.
```

The agent can read the [50 workload comparisons](docs/ROUTER.md) and [machine-readable catalog](optimizations.json) directly from GitHub. To use Zuse code, enable only the [Cargo features](docs/USAGE.md#optional-crate-bundles) you need. Some features expose existing crates, others provide Zuse algorithms. Version-specific patches have their own instructions.

### Intelligent routing

The [Crate Map](docs/ROUTER.md) guides the first comparison. The [Rust router](docs/ROUTING.md) decides what runs. Give it your current function and two different batches. It checks the results, measures both paths and keeps your function when the candidate loses or the next batch falls outside the calibrated workload.

```sh
python3 scripts/router.py --project /path/to/rust-project --json
python3 scripts/router.py --route sort/clustered83x11
python3 scripts/router.py --route utf8/variable_languages
```

| Held-out batch | Routed speedup | Direct control | How the router responded |
|:--|:--|:--|:--|
| 83-byte rows with repeated runs | **3.905–3.974×** | voracious_radix_sort | Switched to Zuse in all three trials. Kept the control for 12-byte rows. |
| Short printable ASCII fields | **1.221–1.234×** | smoothutf8 | Switched to Zuse in all three trials. Kept smoothutf8 for Chinese text. |
| 16 literals on short records | **1.165–1.171×** | daachorse | Switched to Zuse for repeated boolean queries using a prebuilt dictionary. |
| Small integers with newlines | **0.983–1.043×** | itoap | Switched twice in three trials. Keep itoap unless local gains hold up. |

These synthetic tests on one ARM64 Mac include dispatch and output allocation. Calibration runs separately. Each batch must meet the 3% median improvement and 75% win thresholds during calibration. The generic router is included in the root crate. Enable `phase3` for these four ready-made routes.

[Use the Rust API](docs/ROUTING.md#run-an-adaptive-batch) · [Reproduce all seven cases](docs/samples/routing/) · [Inspect the selection logic](src/route.rs)

### Where Zuse looks for gains

```text
ZUSE
 ├── Build        Tune Cargo and compiler settings
 ├── Algorithms   Change how the program does the work
 ├── Crates       Select, combine or patch dependencies
 └── Systems      Improve memory use, I/O and scheduling
```

### How much faster was the combined build?

| Workload | Measured result | What changed |
|:--|:--|:--|
| [Six Rust applications](docs/COMBINED.md) | **1.460–1.474×** by elapsed time vs stock Cargo release | Build settings and application changes together. The largest gain came from scanning fewer fields and selecting only the requested rows in a web handler. |
| [Dashboard with 24,576 rows and 64 recurring keys](docs/samples/phase-two/#dashboard) | **2.755–2.840×** vs straightforward Rust, **1.117–1.118×** vs tuned Rust | Combine parsing, aggregation, three percentiles and a stable top ten. One pass over the counts serves both queries. |

The dashboard beat tuned Rust in **46 of 48** paired rounds on recurring keys. With values spread across the full u32 range, it reached **0.974–1.001×**. Keep tuned Rust for that case. [Run the dashboard example](examples/combined.rs) or [inspect the original four-feature benchmark](docs/samples/combined/).

<details>
<summary>Separate the compiler, data layout and algorithm gains</summary>

On the six-application suite, compiler settings alone reached **1.234–1.236× by CPU cycles** against stock. The combined changes reached **1.570–1.5845×** by cycles. In the repeat, tuned Rust reached 1.444× and Zuse reached 1.5845× with different data layouts.

Holding layout constant, the [numeric page selector](zsort/#numeric-pages-on-a-read-only-catalog) improved the web workload by **15.7%** and the suite by **2.2%**. The layout added about 2 MiB at startup. Extreme outliers can make the selector slower. [Position-independent builds](docs/COMBINED.md#position-independent-executables-with-the-numeric-selector) reached 1.440–1.452× by elapsed time against stock.

</details>

### Experimental algorithms

These [direct algorithm tests](docs/samples/phase-three/) guide the router's testing priorities. They use different inputs and allocation patterns from the routed benchmarks above. Each number compares a single operation with its fastest tested alternative on that input.

| Operation | Speedup | Fastest tested alternative | When it helps |
|:--|:--|:--|:--|
| [Sort byte rows](docs/samples/phase-three/sort/) | **3.30–3.48×** | voracious_radix_sort 2.1.12 | Synthetic 83-byte rows with runs of 11 equal bytes. Random 12-byte rows fell to **0.23–0.24×** vs blazing-radix. |
| [Validate UTF-8](docs/samples/phase-three/utf8/) | **1.89–2.01×** | smoothutf8 0.2.3 | Check printable ASCII fields of 8–32 bytes when only a yes or no is needed. Multilingual fields reached **0.88–0.94×**. |
| [Append decimal lines](docs/samples/phase-three/decimal/) | **1.249–1.258×** | itoap 1.0.1 | Write small round numbers followed by a newline into a reused String. Full-width u32 values reached **0.76–0.78×**. |
| [Search for any literal](docs/samples/phase-three/search/) | **1.18–1.20×** | daachorse 5.1.0 | Reuse 16 patterns across timing records and stop at the first match. Setup is excluded. Colliding patterns were roughly even with Aho-Corasick. |

**32 of 92 cases** met both thresholds across all six measurements on one ARM64 Mac. Each required at least 3% median improvement and wins in at least 75% of paired rounds. Some inputs repeat. These results apply to the measured operations only.

[Source study](docs/samples/phase-three/) · [411 screened packages](docs/samples/phase-three/sources.csv) · [All results](docs/samples/phase-three/results.csv) · [Repeat](docs/samples/phase-three/repeat/results.csv)

### Crate Map

[Browse all 50 workload comparisons](docs/ROUTER.md) or [search by code or Cargo.lock](docs/ROUTER.md#search-locally). Start with the row closest to your workload. The fastest option can change with buffer size, ownership or key distribution.

| Category | Try first | Measured result |
|:--|:--|:--|
| [Line reading](docs/samples/router/#byte-lines) | zio for warm lines under 64 KiB | **1.065×** vs bstr and **1.421×** vs linereader with 64 KiB buffers |
| [String counts](docs/samples/router/#string-keys) | hashbrown entry_ref for repeated keys | **1.196–1.246×** vs zmap at 128 or 4,096 distinct keys |
| [Pattern matching](docs/samples/router/globs/) | globset for all matching IDs across 32 compatible rules | **6.78–8.23×** vs zglob on precompiled patterns |
| [Repeated search](docs/samples/router/search/) | memchr Finder for one literal across 2,048 warm lines | **4.38–8.23×** vs str::find on four files |
| [UTF-8 validation](docs/samples/router/utf8/) | simdutf8 compat for larger buffers | **3.21–4.62×** vs str::from_utf8 on three warm files |
| [First page](docs/samples/router/pages/) | itertools for the first 50 of 50,000 u64 keys | **1.87–2.21×** vs zsort with stable ties |
| [Base64](docs/samples/router/base64/) | base64-simd with reused output slices | **2.92–2.99× encoding**, **2.27–2.31× decoding** vs base64 0.23.1 at 1, 4 and 64 KiB |
| [JSON](zjson/) | simd-json for borrowed reads | **2.68–2.69×** vs serde_json on nine documents |
| [Sorting](docs/COVERAGE.md) | voracious_radix_sort for a full stable sort | **192 µs** vs Rust 459 µs for 24,576 records with u32 keys |
| [Integer formatting](docs/COVERAGE.md) | itoa for appending u32 values | **201 µs** vs Zuse 378 µs |

The first seven rows are preliminary ARM64 Mac results. [With seven-byte buffers](docs/COVERAGE.md), bstr beat zio on a separate registry workload.

[Compare setup and trade-offs](docs/CHOICES.md) · [More benchmarks](docs/COVERAGE.md)

<details>
<summary>Browse the interactive field guide offline</summary>

Run `python3 scripts/preview.py > Zuse.html` from the repository root and open the file. It contains the artwork, the module cards, and a copy button for the instruction. Only the links to GitHub require network access.

</details>

![Build](art/build.svg)

| Module | Measured result | Baseline | When to use it |
|:--|:--|:--|:--|
| [**zbuild**](zbuild/) | **1.225×** | Cargo release defaults, nom_parse | Try ThinLTO when parsing dominates CPU time and longer release builds are acceptable. |

[See each program and its selected build settings](zbuild/RESULTS.md) · [Raw measurements](zbuild/samples/retest.jsonl)

![Algorithms](art/algorithms.svg)

| Module | Measured result | Baseline | When to use it |
|:--|:--|:--|:--|
| [**zsort**](zsort/) | **5.84–5.90×** | Rust sort_by_key on random keys | Select a small, ordered page from a large collection when ties must keep their input order. Heavy duplication can erase the gain. |
| [**zstats**](zstats/) | **1.09–1.13× · three percentiles** | Rust select_nth_unstable, median first | Compute p50, p95 and p99 together when you need a few exact percentiles from the same sample. |
| [**zstats**](zstats/#when-counting-wins) | **7.73–7.84× · 128 ranks in a narrow range** | Rust sort_unstable on a copy of the full input | Count values when you need many exact percentiles and the integers span a narrow range. |
| [**ztext**](ztext/) | **3.22×** | heck 0.5.0, Python identifiers | Convert large batches of identifiers between naming conventions when case conversion dominates processing time. |
| [**zmap**](zmap/) | **1.15×** | Rust HashMap::entry with owned strings, ten books | Use borrowed lookups when the same string keys recur often and copying each key would waste memory. |
| [**zio**](zio/) | **2.00×** | Rust BufRead::read_until, five warm files | Read lines with a known size limit when a record can span buffers or a read can block partway through. |

```rust
let prices = [20, 10, 20, 30];
let ids = zuse::sort::page_by(&prices, 1, 2, Ord::cmp);
assert_eq!(ids, [0, 2]); // Ties stay in input order.
```

[Combine percentiles and top rows](docs/samples/phase-two/#dashboard) with `zstats::percentiles_with_top` when both answers come from the same read-only u32 sample.

![Crates](art/crates.svg)

| Module | Measured result | Baseline | When to use it |
|:--|:--|:--|:--|
| [**zpeg**](zpeg/) | **1.44–1.45× JSON, 1.27–1.28× TOML** | pest 2.9.7, default diagnostics | Try it when most inputs are valid but the parser spends time preparing diagnostics it rarely returns. |
| [**zjson**](zjson/) | **1.321–1.323×** [typed parsing](docs/USAGE.md#optional-typed-json-parsing) · **1.50–1.53×** [dynamic fields](docs/USAGE.md#optional-json-lookups) | serde_json 1.0.157, 100 issues for parsing or nine documents for lookups | Use zjson-parse to extract selected fields from text-heavy JSON. Use zjson to read or edit many paths chosen at runtime. |
| [**zglob**](zglob/) | **4.34×** | glob 0.3.4, mixed patterns on real paths | Match many existing paths against glob patterns. The measured gain excludes directory traversal. |
| [**zunicode**](zunicode/) | **2.25× NFC, 2.31× NFKC** | unicode-normalization 0.1.26, 31 text inputs | Normalize text before comparison when equivalent Unicode spellings should match. Use NFKC only if compatibility differences can be ignored. |
| [**ztoken**](ztoken/) | **3.62–3.63× BERT · 2.89–2.90× MiniLM** | Hugging Face tokenizers 1.0.0, warm IDs, full stack | Try it when a loaded WordPiece model repeatedly produces token IDs. Keep the existing encoder if you need byte offsets. |
| [**zminiz**](zminiz/) | **38.5% less memory** | miniz_oxide 7600725, level 1 after reset | Reduce memory use when many compression streams stay open at level 1 and rarely switch to higher levels. |
| [**zembed**](zembed/) | **1.35× short prose, 1.49× paragraphs** | Hugging Face TEI 1.10.1, MiniLM CPU inference | Pack short CPU embedding requests when they vary in length and padding wastes computation. |
| [**zhuff**](zhuff/) | **8.04–9.93× · six file slices** | bitstream-io 2.6.0, prebuilt tree, identical compressed streams | Decode compatible canonical Huffman streams with variable code lengths. Keep Zstandard HUF for Zstandard frames. |

For JPEG input, [zimage](docs/samples/phase-two/#paths-and-jpeg) decoded 257×193 grayscale images directly to RGBA8 at **1.174–1.182×** the throughput of image 0.25.10. Both paths use zune-jpeg. The noise test showed no consistent gain. Keep the existing decoder if you need metadata or color management.

![Systems](art/systems.svg)

| Module | Measured result | Baseline | When to use it |
|:--|:--|:--|:--|
| [**mimalloc**](mimalloc/) | **3.52×** on one warm file-serving workload | Rust System vs mimalloc 0.1.52 on Linux, 35.43 → 10.06 ms | Test mimalloc when large response buffers are allocated and freed frequently. Check peak memory as well as latency. |
| [**bytes**](bytes/) | **2.91–3.15×** with 4 KiB preallocated | bytes 1.12.2, initially empty BytesMut buffer | Preallocate a BytesMut buffer when messages arrive in small fragments and the buffer repeatedly grows. |
| [**zray**](zray/) | **1.023–1.030×** | Morton encoding by shifts and masks in spread10 | Try the lookup table when rebuilding a spatial index requires repeated Morton encoding. Include index construction in the timing. |
| [**zweb**](zweb/) | **2.04× all three handler changes, 1.80× page only** | Rust sort_unstable_by and sort_unstable in HTTP handlers | Use partial selection when an HTTP handler sorts every match to return one page, the top few results or a few percentiles. |
| [**zasync**](zasync/) | **15.37 → 1.04 ms p99** | Inline CPU work on one Tokio event loop, eight streams | Move CPU work to a bounded worker when it stalls the Tokio event loop and tail latency matters more than peak throughput. |

### Run it yourself

For library code, start with the [Cargo guide](docs/USAGE.md). To compare release profiles for a batch program, install the optional tuner.

```sh
# From the Zuse checkout
cargo install --path . --locked --features tuner --bin cargo-zuse

# From your Rust project
cargo zuse inspect
cargo zuse tune --bin my_app --out ../zuse-run --confirm-arg second.csv -- first.csv
```

Replace the binary and inputs with a trusted, repeatable batch command that prints a stable result. Zuse writes the measurements to `results.json`. You get a `recommended.toml` only when the improvement repeats. [See how to apply it.](docs/USAGE.md)

---

```text
    ██████  ██  ██  ██████  ██████      BUILD
       ██   ██  ██  ██      ██          ALGORITHMS
      ██    ██  ██  ██████  █████       CRATES
     ██     ██  ██      ██  ██          SYSTEMS
    ██████  ██████  ██████  ██████      ░░▒▒▓▓████
```

**Research preview** · [Verification](docs/VERIFY.md) · [Attribution](NOTICE.md)
