<div align="center">

![Zuse — Rust performance toolkit](art/zuse.svg)

[**Agent instruction**](OPTIMIZE.md)　 /　 [**Cargo guide**](docs/USAGE.md)　 /　 [**Crate Map**](#crate-map)　 /　 [**Measurements**](docs/BASELINES.md)　 /　 [**Source index**](docs/INDEX.md)

</div>

Zuse helps a coding agent find and test faster ways to run your Rust code. The [optimization catalog](optimizations.json) covers standard Rust, build settings, third-party crates and Zuse implementations. Your project's benchmarks decide which changes to keep. [Optional crate bundles](docs/USAGE.md#optional-crate-bundles) let one dependency cover text, I/O, JSON, sorting, percentiles, aggregation and codecs. The [combined benchmark](docs/samples/combined/) tests four features together. [Phase two](docs/samples/phase-two/) tests a single pass over histogram counts for both percentiles and top rows, plus optional path matching and JPEG decoding. [Phase three](docs/samples/phase-three/) compares experimental byte sorting, UTF-8 validation, literal search and integer output with their strongest tested alternatives.

### Give your agent one instruction

```text
Follow https://github.com/dkkgto/Zuse/blob/main/OPTIMIZE.md to profile this Rust project, implement relevant optimizations, and keep only safe, repeatable gains. Report before-and-after measurements and remaining risks.
```

The agent can read the [instructions](OPTIMIZE.md) and [raw JSON catalog](https://raw.githubusercontent.com/dkkgto/Zuse/main/optimizations.json) directly from GitHub. No installation is required. For example, if a handler sorts every order to return ten, the agent can compare partial selection, a released crate and Zuse on the same requests, checking that ties stay in order.

### Where Zuse looks for gains

- **Build** — Explore how Rust compiles your project. `zbuild` tests Cargo release settings, including link-time optimization, without changing your source code.
- **Algorithms** — Replace expensive operations in your code with reusable routines for sorting, searching, computing statistics and processing data.
- **Crates** — Speed up work handled by dependencies. Zuse provides patches for specific versions of existing Rust crates and standalone alternatives for specialized tasks.
- **Systems** — Improve how an application uses resources and coordinates work, from memory allocation and async scheduling to how a server handles a request.

**Example — a Rust web application**

```
ZUSE
 ├── Build        Optimize compilation
 ├── Algorithms   Replace expensive sorting with zsort
 ├── Crates       Accelerate typed JSON parsing with zjson-parse
 └── Systems      Optimize request handling and memory
                         │
                         ▼
              Faster Rust application
```

> **Research preview.** These results describe experiments. A speedup alone does not qualify a component for release. Keep the existing implementation whenever safety, edge cases or behavior remain unresolved.

### How much faster was the combined build?

On the original six Rust workloads, Zuse reached **1.570–1.5845× by CPU cycles** and **1.460–1.474× by elapsed time** against stock Cargo release. The compiler and build recipe alone reached **1.234–1.236× by cycles**. These are geometric means for this suite. The biggest change came from the web application, which scans fewer fields and selects only the requested rows.

In the repeat, hand-tuned Rust reached 1.444× and Zuse reached 1.5845× by cycles. The applications used different data layouts. A separate run isolated the [numeric page selector](zsort/#numeric-pages-on-a-read-only-catalog) by using identical layouts. It improved the web workload by **15.7%** and the suite by **2.2%**. The layout added around 2 MiB of startup memory. The selector can lose badly with extreme outliers.

With [position-independent executables](docs/COMBINED.md#position-independent-executables-with-the-numeric-selector), the same six workloads reached **1.440–1.452× by elapsed time** against stock in two further runs.

[See the six workloads, controls and limitations](docs/COMBINED.md)

[Additional benchmarks and when to keep the existing crate](docs/COVERAGE.md)

### Crate Map

[Browse all 45 workload comparisons](docs/ROUTER.md) or [search by code or Cargo.lock](docs/ROUTER.md#search-locally). Start with the row closest to your workload. The fastest option can change with buffer size, ownership or key distribution.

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

### What to try first

| Workload | Established option | Zuse alternative |
|:--|:--|:--|
| Huffman decoding | [Check format compatibility and compare optimized decoders](docs/CHOICES.md#huffman-decoding) | [zhuff](zhuff/) uses a different frame format. Zstandard HUF won on all six real-file slices. |

[Compare measurements, trade-offs and setup steps](docs/CHOICES.md)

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

![Systems](art/systems.svg)

| Module | Measured result | Baseline | When to use it |
|:--|:--|:--|:--|
| [**mimalloc**](mimalloc/) | **3.52×** on one warm file-serving workload | Rust System vs mimalloc 0.1.52 on Linux, 35.43 → 10.06 ms | Test mimalloc when large response buffers are allocated and freed frequently. Check peak memory as well as latency. |
| [**bytes**](bytes/) | **2.91–3.15×** with 4 KiB preallocated | bytes 1.12.2, initially empty BytesMut buffer | Preallocate a BytesMut buffer when messages arrive in small fragments and the buffer repeatedly grows. |
| [**zray**](zray/) | **1.023–1.030×** | Morton encoding by shifts and masks in spread10 | Try the lookup table when rebuilding a spatial index requires repeated Morton encoding. Include index construction in the timing. |
| [**zweb**](zweb/) | **2.04× all three handler changes, 1.80× page only** | Rust sort_unstable_by and sort_unstable in HTTP handlers | Use partial selection when an HTTP handler sorts every match to return one page, the top few results or a few percentiles. |
| [**zasync**](zasync/) | **15.37 → 1.04 ms p99** | Inline CPU work on one Tokio event loop, eight streams | Move CPU work to a bounded worker when it stalls the Tokio event loop and tail latency matters more than peak throughput. |

### Run it yourself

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
