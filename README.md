<div align="center">

![Zuse — Rust performance toolkit](art/zuse.svg)

[**Agent instructions**](OPTIMIZE.md)　 /　 [**Cargo guide**](docs/USAGE.md)　 /　 [**Crate Map**](docs/ROUTER.md)　 /　 [**Routing**](docs/ROUTING.md)　 /　 [**Benchmarks**](docs/BASELINES.md)

</div>

**Zuse helps you find faster Rust code for your workload.** Compare your existing implementation with standard Rust, released crates and Zuse algorithms. Keep the changes that preserve output and win on a second input.

**[0.1.0-alpha.3 · Source preview](docs/RELEASE.md)** · [Try the demo](docs/USAGE.md#run-the-demo) · [Find an optimization](docs/ROUTER.md) · [See what ships](docs/INDEX.md)

### Start here

**Using an agent?** Paste this into your project's chat.

```text
Follow https://github.com/dkkgto/Zuse/blob/main/OPTIMIZE.md to profile this Rust project, test matching optimizations and keep only verified, repeatable gains. Report before and after timings and any trade-offs.
```

**Working directly?** Scan a project with Python 3.11+ and Git. The scan reads Rust files and Cargo metadata locally without running the project.

```sh
git clone https://github.com/dkkgto/Zuse.git
cd Zuse
python3 scripts/router.py --project ../my-rust-project --summary
```

Replace `../my-rust-project` with your project path. For a runnable example, use `docs/samples/record-reuse`. Pick an operation from the summary and [compare alternatives](docs/USAGE.md#choose-a-tool).

### 1.496× across six Rust workloads

The [six-program benchmark](docs/samples/selected-six-7229113/) measured **1.49550×** with automatic selection and **1.49727×** with manual integration against the original Rust release builds with the System allocator in a private suite. Automatic selection reduced elapsed time by **33.1%** on a geometric-mean basis. Individual results ranged from 1.11× for Huffman coding to 3.48× for HTTP. Scanning alone makes no changes.

```
ZUSE
 ├── Build        Tune Cargo and compiler settings
 ├── Algorithms   Select a page of results with zsort
 ├── Crates       Parse product records with zjson-parse
 └── Systems      Reuse buffers across HTTP requests
                         │
                         ▼
              Faster Rust application
```

**Example · A storefront sorted by price**

When a shopper asks for 20 products, the server can select just those rows and keep equal prices in their original order. Compare [zsort](zsort/) with Rust’s stable `sort_by_key` on the same keys, including ties and deep pages.

**[Origin](docs/BASELINES.md#reading-the-comparisons)** identifies who supplies the optimization. Zuse implements algorithms, patches and integrations. Third-party rows recommend existing crates. Cargo supplies the compiler settings.

[Read the performance review](docs/samples/selected-six-7229113/#component-measurements) for prior results, platforms and regressions. Some measurements used previously compiled binaries. Component speedups cannot be multiplied together.

![Build](art/build.svg)

Tune how Cargo compiles your project. [Compare release profiles](zbuild/RESULTS.md) or [see the six-application benchmark](docs/samples/selected-six-7229113/).

| Module | Origin | Measured result | Baseline | When to use it |
|:--|:--|:--|:--|:--|
| [**zbuild**](zbuild/) | Cargo | **1.220×** | Cargo release defaults, nom_parse | Try ThinLTO when parsing dominates CPU time and longer release builds are acceptable. |

![Algorithms](art/algorithms.svg)

Reduce the work required to sort, search, aggregate and process data. [Adaptive routes](docs/samples/routing/) compare two implementations on local batches.

| Module | Origin | Measured result | Baseline | When to use it |
|:--|:--|:--|:--|:--|
| [**zsort**](zsort/) | Zuse | **6.22–6.23×** | Rust sort_by_key on random keys | Select a small, ordered page from a large collection when ties must keep their input order. Heavy duplication can erase the gain. |
| [Routed byte sort](docs/samples/routing/) | Zuse | **3.909–3.954×** | voracious_radix_sort 2.1.12 | Sort 83-byte rows with repeated runs of 11 equal bytes. The router kept the control for 12-byte rows. |
| [**zstats**](zstats/) | Zuse | **1.119–1.144× · three percentiles** | Rust select_nth_unstable, median first | Compute p50, p95 and p99 together when you need a few exact percentiles from the same sample. |
| [**zstats**](zstats/#when-counting-wins) | Zuse | **13.45–13.77× · 128 narrow-range ranks on Mac** | Rust sort_unstable on a copy of the full input | Count values when you need many exact percentiles and the integers span a narrow range. |
| [Combined dashboard](docs/samples/phase-two/#dashboard) | Zuse | **1.121–1.137×** | Rust HashMap::get_mut and select_nth_unstable, 24,576 rows and 64 recurring keys | Aggregate totals, calculate three percentiles and return the top ten rows together. Wide values erased the gain. |
| [**ztext**](ztext/) | Zuse patch | **3.227×** | heck 0.5.0, Python identifiers | Convert large batches of identifiers between naming conventions when case conversion dominates processing time. |
| [Routed UTF-8 validation](docs/samples/routing/) | Zuse | **1.324–1.383×** | smoothutf8 0.2.3 | Check short ASCII fields for validity. The router kept smoothutf8 for Chinese text. |
| [Routed literal search](docs/samples/routing/) | Zuse | **1.144–1.157×** | daachorse 5.1.0 | Reuse 16 patterns across short records when only a yes or no is needed. |
| [Routed decimal output](docs/samples/routing/) | Zuse | **1.049–1.056× · small integers** | itoap 1.0.1 | Try batches of small integers separated by newlines. Keep itoap unless the gain repeats locally. |
| [**zmap**](zmap/) | Zuse | **1.174×** | Rust HashMap::entry with owned strings, ten books | Use borrowed lookups when the same string keys recur often and copying each key would waste memory. |
| [**zio**](zio/) | Zuse | **1.952×** | Rust BufRead::read_until, five warm files | Read lines with a known size limit when a record can span buffers or a read can block partway through. |

![Crates](art/crates.svg)

Choose a dependency, enable a Cargo feature or apply a version-specific patch. [Browse all 51 workload comparisons](docs/ROUTER.md).

| Module | Origin | Measured result | Baseline | When to use it |
|:--|:--|:--|:--|:--|
| [**zpeg**](zpeg/) | Zuse patch | **1.38–1.42× JSON, 1.266–1.269× TOML** | pest 2.9.7, default diagnostics | Try it when most inputs are valid but the parser spends time preparing diagnostics it rarely returns. |
| [**zjson**](zjson/) | Zuse patch + API | **1.333–1.339× typed, 1.500–1.514× dynamic** | serde_json 1.0.157, [100 issues](docs/USAGE.md#optional-typed-json-parsing) or [nine documents](docs/USAGE.md#optional-json-lookups) | Use zjson-parse to extract selected fields from text-heavy JSON. Use zjson to read or edit many paths chosen at runtime. |
| [**zglob**](zglob/) | Zuse patch | **4.55–4.60×** | glob 0.3.4, mixed patterns on real paths | Match many existing paths against glob patterns. The measured gain excludes directory traversal. |
| [zimage](docs/samples/phase-two/#paths-and-jpeg) | Zuse + zune-jpeg | **1.163–1.166×** | image 0.25.10, 257×193 grayscale JPEG | Decode directly to RGBA8 when metadata and color management are unnecessary. No consistent gain on noise. |
| [**zunicode**](zunicode/) | Zuse patch | **2.478× NFC, 2.546× NFKC** | unicode-normalization 0.1.26, 31 text inputs | Normalize text before comparison when equivalent Unicode spellings should match. Use NFKC only if compatibility differences can be ignored. |
| [**ztoken**](ztoken/) | Zuse + upstream | **3.609× BERT, 2.892× MiniLM** | Hugging Face tokenizers 1.0.0, warm IDs, full stack | Try it when a loaded WordPiece model repeatedly produces token IDs. Keep the existing encoder if you need byte offsets. |
| [**zminiz**](zminiz/) | Zuse patch | **38.5% less memory** | miniz_oxide 7600725, level 1 after reset | Reduce memory use when many compression streams stay open at level 1 and rarely switch to higher levels. |
| [**zembed**](zembed/) | Zuse patch | **1.371× short prose, 1.483× paragraphs** | Hugging Face TEI 1.10.1, MiniLM CPU inference | Pack short CPU embedding requests when they vary in length and padding wastes computation. |
| [**zstd**](zstd/) | Third-party | **3.46–3.50× · full-frame decoding** | zstd 0.14.5 vs ruzstd 0.9.1 on five identical Zstandard frames, Apple Silicon | Test zstd when decoding many small Zstandard frames and native dependencies are acceptable. Keep ruzstd when pure Rust is required. |

![Systems](art/systems.svg)

Improve memory use, I/O and request latency by changing how the application manages resources.

| Module | Origin | Measured result | Baseline | When to use it |
|:--|:--|:--|:--|:--|
| [**zsystem**](zsystem/) | Zuse | **1.329× full allocation, 3.354–3.371× record reuse** | Stock Rust with fresh strings and owned map keys per lookup on Apple Silicon | Reuse field buffers and count recurring keys when formatting many short records. |
| [**mimalloc**](mimalloc/) | Third-party | **3.74× on warm file serving** | Rust System vs mimalloc 0.1.52 on Linux, 30.02 → 8.03 ms | Test mimalloc when large response buffers are allocated and freed frequently. Check peak memory as well as latency. |
| [**bytes**](bytes/) | Third-party | **2.91–3.14×** | bytes 1.12.2, initially empty BytesMut buffer | Preallocate a BytesMut buffer when messages arrive in small fragments and the buffer repeatedly grows. |
| [**zray**](zray/) | Zuse | **0.978× default, 1.025× native** | Rust shifts and masks in spread10 | Keep shifts and masks by default. Test the table with deployment flags and include index construction in the timing. |
| [**zweb**](zweb/) | Zuse integration | **1.525× combined, 1.462× page only** | Rust sort_unstable_by and sort_unstable in HTTP handlers | Use partial selection when an HTTP handler sorts every match to return one page, the top few results or a few percentiles. |
| [**zasync**](zasync/) | Zuse integration | **14.07 → 1.26 ms p99** | Inline CPU work on one Tokio event loop, eight streams | Move CPU work to a bounded worker when it stalls the Tokio event loop and tail latency matters more than peak throughput. |

---

```text
    ██████  ██  ██  ██████  ██████      BUILD
       ██   ██  ██  ██      ██          ALGORITHMS
      ██    ██  ██  ██████  █████       CRATES
     ██     ██  ██      ██  ██          SYSTEMS
    ██████  ██████  ██████  ██████      ░░▒▒▓▓████
```

**Research preview** · [Verification](docs/VERIFY.md) · [Attribution](NOTICE.md)
