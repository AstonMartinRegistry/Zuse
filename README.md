<div align="center">

![Zuse — Rust performance toolkit](art/zuse.svg)

[**Agent instructions**](OPTIMIZE.md)　 /　 [**Cargo guide**](docs/USAGE.md)　 /　 [**Crate Map**](docs/ROUTER.md)　 /　 [**Routing**](docs/ROUTING.md)　 /　 [**Benchmarks**](docs/BASELINES.md)

</div>

**Zuse helps you find faster Rust code for your workload.** Compare your existing implementation with standard Rust, released crates and Zuse algorithms. Keep the changes that preserve output and win on a second input.

**[Research preview](NOTICE.md)** · [Try the demo](docs/USAGE.md#run-the-demo) · [Find an optimization](docs/ROUTER.md) · [See what ships](docs/INDEX.md)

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

### 1.494× across six Rust workloads

The [six-program benchmark](docs/samples/selected-six-2715a6f/) measured **1.494×** with automatic selection and **1.495×** with a manual combination against stock Rust. The automatic build reduced elapsed time by about 33% on a geometric-mean basis. Results varied from 1.10× for Huffman coding to 3.48× for HTTP. Scanning alone makes no changes.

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

When a shopper asks for 20 products, the server can select just those rows and keep equal prices in their original order. With the same data layout, [page selection alone](zsort/#numeric-pages-on-a-read-only-catalog) cut CPU cycles by **13.6%** on the web workload.

![Build](art/build.svg)

Tune how Cargo compiles your project. [Compare release profiles](zbuild/RESULTS.md) or [see the six-application benchmark](docs/samples/selected-six-2715a6f/).

| Module | Measured result | Baseline | When to use it |
|:--|:--|:--|:--|
| [**zbuild**](zbuild/) | **1.225×** | Cargo release defaults, nom_parse | Try ThinLTO when parsing dominates CPU time and longer release builds are acceptable. |

![Algorithms](art/algorithms.svg)

Reduce the work required to sort, search, aggregate and process data. [Adaptive routes](docs/samples/routing/) compare two implementations on local batches.

| Module | Measured result | Baseline | When to use it |
|:--|:--|:--|:--|
| [**zsort**](zsort/) | **5.84–5.90×** | Rust sort_by_key on random keys | Select a small, ordered page from a large collection when ties must keep their input order. Heavy duplication can erase the gain. |
| [Routed byte sort](docs/samples/routing/) | **3.905–3.974×** | voracious_radix_sort 2.1.12 | Sort 83-byte rows with repeated runs of 11 equal bytes. The router kept the control for 12-byte rows. |
| [**zstats**](zstats/) | **1.09–1.13× · three percentiles** | Rust select_nth_unstable, median first | Compute p50, p95 and p99 together when you need a few exact percentiles from the same sample. |
| [**zstats**](zstats/#when-counting-wins) | **7.73–7.84× · 128 ranks in a narrow range** | Rust sort_unstable on a copy of the full input | Count values when you need many exact percentiles and the integers span a narrow range. |
| [Combined dashboard](docs/samples/phase-two/#dashboard) | **1.117–1.118×** | Tuned Rust, 24,576 rows and 64 recurring keys | Aggregate totals, calculate three percentiles and return the top ten rows together. Wide values erased the gain. |
| [**ztext**](ztext/) | **3.22×** | heck 0.5.0, Python identifiers | Convert large batches of identifiers between naming conventions when case conversion dominates processing time. |
| [Routed UTF-8 validation](docs/samples/routing/) | **1.221–1.234×** | smoothutf8 0.2.3 | Check short ASCII fields for validity. The router kept smoothutf8 for Chinese text. |
| [Routed literal search](docs/samples/routing/) | **1.165–1.171×** | daachorse 5.1.0 | Reuse 16 patterns across short records when only a yes or no is needed. |
| [Routed decimal output](docs/samples/routing/) | **0.983–1.043× · mixed** | itoap 1.0.1 | Keep itoap for writing small integers with newlines unless a local comparison shows a repeatable gain. |
| [**zmap**](zmap/) | **1.15×** | Rust HashMap::entry with owned strings, ten books | Use borrowed lookups when the same string keys recur often and copying each key would waste memory. |
| [**zio**](zio/) | **2.00×** | Rust BufRead::read_until, five warm files | Read lines with a known size limit when a record can span buffers or a read can block partway through. |

![Crates](art/crates.svg)

Choose a dependency, enable a Cargo feature or apply a version-specific patch. [Browse all 51 workload comparisons](docs/ROUTER.md).

| Module | Measured result | Baseline | When to use it |
|:--|:--|:--|:--|
| [**zpeg**](zpeg/) | **1.44–1.45× JSON, 1.27–1.28× TOML** | pest 2.9.7, default diagnostics | Try it when most inputs are valid but the parser spends time preparing diagnostics it rarely returns. |
| [**zjson**](zjson/) | **1.321–1.323×** [typed parsing](docs/USAGE.md#optional-typed-json-parsing) · **1.50–1.53×** [dynamic fields](docs/USAGE.md#optional-json-lookups) | serde_json 1.0.157, 100 issues for parsing or nine documents for lookups | Use zjson-parse to extract selected fields from text-heavy JSON. Use zjson to read or edit many paths chosen at runtime. |
| [**zglob**](zglob/) | **4.34×** | glob 0.3.4, mixed patterns on real paths | Match many existing paths against glob patterns. The measured gain excludes directory traversal. |
| [zimage](docs/samples/phase-two/#paths-and-jpeg) | **1.174–1.182×** | image 0.25.10, 257×193 grayscale JPEG | Decode directly to RGBA8 when metadata and color management are unnecessary. No consistent gain on noise. |
| [**zunicode**](zunicode/) | **2.25× NFC, 2.31× NFKC** | unicode-normalization 0.1.26, 31 text inputs | Normalize text before comparison when equivalent Unicode spellings should match. Use NFKC only if compatibility differences can be ignored. |
| [**ztoken**](ztoken/) | **3.62–3.63× BERT · 2.89–2.90× MiniLM** | Hugging Face tokenizers 1.0.0, warm IDs, full stack | Try it when a loaded WordPiece model repeatedly produces token IDs. Keep the existing encoder if you need byte offsets. |
| [**zminiz**](zminiz/) | **38.5% less memory** | miniz_oxide 7600725, level 1 after reset | Reduce memory use when many compression streams stay open at level 1 and rarely switch to higher levels. |
| [**zembed**](zembed/) | **1.35× short prose, 1.49× paragraphs** | Hugging Face TEI 1.10.1, MiniLM CPU inference | Pack short CPU embedding requests when they vary in length and padding wastes computation. |
| [**zhuff**](zhuff/) | **8.04–9.93× · six file slices** | bitstream-io 2.6.0, prebuilt tree, identical compressed streams | Decode compatible canonical Huffman streams with variable code lengths. Keep Zstandard HUF for Zstandard frames. |

![Systems](art/systems.svg)

Improve memory use, I/O and request latency by changing how the application manages resources.

| Module | Measured result | Baseline | When to use it |
|:--|:--|:--|:--|
| [**zsystem**](docs/samples/record-reuse/) | [**1.317×** full allocation workload](docs/samples/record-reuse/alloc/) · **3.27–3.35×** numbered records | Stock Rust with fresh strings and owned map keys per lookup on Apple Silicon | Reuse field buffers and count recurring keys when formatting many short records. |
| [**mimalloc**](mimalloc/) | **3.52×** on one warm file-serving workload | Rust System vs mimalloc 0.1.52 on Linux, 35.43 → 10.06 ms | Test mimalloc when large response buffers are allocated and freed frequently. Check peak memory as well as latency. |
| [**bytes**](bytes/) | **2.91–3.15×** with 4 KiB preallocated | bytes 1.12.2, initially empty BytesMut buffer | Preallocate a BytesMut buffer when messages arrive in small fragments and the buffer repeatedly grows. |
| [**zray**](zray/) | **1.023–1.030×** | Morton encoding by shifts and masks in spread10 | Try the lookup table when rebuilding a spatial index requires repeated Morton encoding. Include index construction in the timing. |
| [**zweb**](zweb/) | **2.04× all three handler changes, 1.80× page only** | Rust sort_unstable_by and sort_unstable in HTTP handlers | Use partial selection when an HTTP handler sorts every match to return one page, the top few results or a few percentiles. |
| [**zasync**](zasync/) | **15.37 → 1.04 ms p99** | Inline CPU work on one Tokio event loop, eight streams | Move CPU work to a bounded worker when it stalls the Tokio event loop and tail latency matters more than peak throughput. |

---

```text
    ██████  ██  ██  ██████  ██████      BUILD
       ██   ██  ██  ██      ██          ALGORITHMS
      ██    ██  ██  ██████  █████       CRATES
     ██     ██  ██      ██  ██          SYSTEMS
    ██████  ██████  ██████  ██████      ░░▒▒▓▓████
```

**Research preview** · [Verification](docs/VERIFY.md) · [Attribution](NOTICE.md)
