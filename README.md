<div align="center">

![Zuse — Rust performance toolkit](art/zuse.svg)

[**Agent instruction**](OPTIMIZE.md)　 /　 [**Cargo guide**](docs/USAGE.md)　 /　 [**Measurements**](docs/BASELINES.md)　 /　 [**Source index**](docs/INDEX.md)

</div>

Zuse is a Rust performance toolkit. The [agent instruction](OPTIMIZE.md) guides your coding agent through four areas and tests which changes work best together on your workload.

- **Build** — Explore how Rust compiles your project. `zbuild` tests Cargo release settings, including link-time optimization, without changing your source code.
- **Algorithms** — Replace expensive operations in your code with reusable routines for sorting, searching, computing statistics and processing data.
- **Crates** — Speed up work handled by dependencies. Zuse provides patches for specific versions of existing Rust crates and standalone alternatives for specialized tasks.
- **Systems** — Improve how an application uses resources and coordinates work, from memory allocation and async scheduling to how a server handles a request.

**Example — a Rust web application**

```
ZUSE
 ├── Build        Optimize compilation
 ├── Algorithms   Replace expensive sorting with zsort
 ├── Crates       Accelerate JSON parsing with zjson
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

### New experiments

The JSON lookup helper is available with the optional [`zjson` feature](docs/USAGE.md#optional-json-lookups). The parser patch and CSV writer remain separate experiments.

| Operation | Measured speedup | When it helps |
|:--|:--|:--|
| [CSV output](ztext/#two-integer-columns) | **1.29–1.35×** owned text vs itoap or lexical-write-integer. **1.005–1.075×** with reuse on separate traces | Export 12,288 pairs of unsigned 32-bit request IDs and latencies. Keep a simpler writer for small batches. |
| [Typed JSON parsing](zjson/#parsing-typed-github-issues) | **1.323×** on the original benchmark, **1.275×** in separate default release builds vs serde_json 1.0.157 | An importer reads title, number and body from 100 issues. These experimental parser patches require no field lookups after parsing. |
| [Dynamic JSON fields](zjson/#packaged-benchmark) | **1.50–1.53×** with the feature, **1.72–1.75×** with the parser patch too, vs serde_json 1.0.157 | Parse an owned document and visit 521–4,096 paths. For a single field the helper was near even. |

### What to try first

| Workload | Established option | Zuse alternative |
|:--|:--|:--|
| Frequent allocation of response buffers | [Test mimalloc against Rust System](docs/CHOICES.md#memory-allocation) | [zalloc](zalloc/) passed targeted fork tests. With [reusable buffer slots](zalloc/#reusing-buffer-slots), mimalloc won 11 of 12 unpaced confirmation pairs at 80 slots per worker. |
| BERT tokenization | [Reuse a released Hugging Face tokenizer](docs/CHOICES.md#bert-tokenization) | [WordPiece patch](ztoken/) reached 1.051–1.058× on new rows using the released API. The development stack has separate offset limitations. |
| Small, fragmented reads | [Preallocate a BytesMut buffer](docs/CHOICES.md#fragmented-network-reads) | [Bounded reader example](zio/fragmented.rs) using bytes. Earlier 4 KiB preallocation tests reached 2.91–3.15× vs starting empty. |
| Huffman decoding | [Check format compatibility and compare optimized decoders](docs/CHOICES.md#huffman-decoding) | [zhuff](zhuff/) uses a different frame format. Zstandard HUF won on all six real-file slices. |

[Compare measurements, trade-offs and setup steps](docs/CHOICES.md)

### Give your agent one instruction

```text
Use https://github.com/AstonMartinRegistry/Zuse/blob/main/OPTIMIZE.md to optimize this Rust project. Compare my current code, established libraries and relevant Zuse optimizations. Test changes separately and together with build tuning. Keep only safe, verified changes with all identified edge cases covered. Report measured gains and unresolved risks.
```

Your agent can read [OPTIMIZE.md](OPTIMIZE.md) directly on GitHub or use a local checkout.

<details>
<summary>Browse the interactive field guide offline</summary>

Run `python3 scripts/preview.py > Zuse.html` from the repository root and open the file. It contains the artwork, the module cards, and a copy button for the instruction. Only the links to GitHub require network access.

</details>

![Build](art/build.svg)

| Module | Measured result | Baseline | Real-world example |
|:--|:--|:--|:--|
| [**zbuild**](zbuild/) | **1.225×** | Cargo release defaults, nom_parse | A nightly import parses millions of log lines. Try thin LTO if parsing dominates the job. |

[See each program and its selected build settings](zbuild/RESULTS.md) · [Raw measurements](zbuild/samples/retest.jsonl)

![Algorithms](art/algorithms.svg)

| Module | Measured result | Baseline | Real-world example |
|:--|:--|:--|:--|
| [**zsort**](zsort/) | **5.84–5.90×** | Rust sort_by_key on random keys | A store shows the 50 cheapest matching products. Select that page and preserve the order of ties. |
| [**zstats**](zstats/) | **1.09–1.13× · three percentiles** | Rust select_nth_unstable, median first | A monitoring dashboard calculates p50, p95 and p99 for 16,384 recorded request times. |
| [**zstats**](zstats/#when-counting-wins) | **7.73–7.84× · 128 ranks in a narrow range** | Rust sort_unstable on a copy of the full input | A sensor dashboard estimates a distribution from 128 evenly spaced ranks. The test used 300,001 synthetic readings spanning 4,096 possible values. |
| [**ztext**](ztext/) | **3.22×** | heck 0.5.0, Python identifiers | An API client generator converts thousands of field names from camelCase to snake_case. |
| [**zmap**](zmap/) | **1.15×** | Rust HashMap::entry with owned strings, ten books | A log analyzer counts requests by route. Look up each route before allocating another copy of its name. |
| [**zio**](zio/) | **2.00×** | Rust BufRead::read_until, five warm files | A log collector reads long records split across socket buffers. Resume partial lines after a blocked read. |

```rust
let prices = [20, 10, 20, 30];
let ids = zuse::sort::page_by(&prices, 1, 2, Ord::cmp);
assert_eq!(ids, [0, 2]); // Ties stay in input order.
```

![Crates](art/crates.svg)

| Module | Measured result | Baseline | Real-world example |
|:--|:--|:--|:--|
| [**zpeg**](zpeg/) | **1.44–1.45× JSON, 1.27–1.28× TOML** | pest 2.9.7, default diagnostics | A configuration checker parses hundreds of valid TOML files. Build detailed error messages only when needed. |
| [**zjson**](zjson/) | **1.50–1.53×** with the optional feature | serde_json 1.0.157 with pointer or pointer_mut, nine documents | An analytics service reads or updates hundreds of fields chosen by a customer. Prepare the paths once if they recur. |
| [**zglob**](zglob/) | **4.34×** | glob 0.3.4, mixed patterns on real paths | A backup tool filters a manifest of file paths against exclusion patterns before uploading files. |
| [**zunicode**](zunicode/) | **2.25× NFC, 2.31× NFKC** | unicode-normalization 0.1.26, 31 text inputs | A catalog search matches full-width product codes to ordinary Latin letters and digits using NFKC. |
| [**ztoken**](ztoken/#comparison-with-tokenizers-100) | **3.62–3.63× BERT · 2.89–2.90× MiniLM** | Hugging Face tokenizers 1.0.0, warm IDs only, full development stack | A search indexer turns multilingual documents into BERT IDs or pads MiniLM inputs to 128 tokens. Check punctuation rules before switching. |
| [**ztoken**](ztoken/#zuse-gain-over-upstream) | **1.298–1.299× · Zuse patches alone** | Hugging Face tokenizers PR 2893, BERT IDs only | An indexer already using the upstream development code needs BERT IDs for multilingual text. The two Zuse patches won on 35 of 36 files in each run. |
| [**ztoken**](ztoken/#historical-bert-ids-only) | **20.31–20.46× · IDs only, historical full stack** | Hugging Face tokenizers 0.23.2 encode_fast, no special tokens | An indexer needs BERT token IDs from 36 files. This earlier stack included upstream work and differed on some punctuation. |
| [**ztoken**](ztoken/) | **2.13–2.26× · selective highlighting** | Faster of tokenizers 0.23.2 encode and encode_fast plus replay | A search indexer collects BERT token IDs for every document and highlights only matching rows. Use the released encoder when most rows need offsets. |
| [**zmacro**](zmacro/) | **Hold · inconsistent build gains** | syn 2.0.119 and proc-macro2 1.0.107 | A generated SDK derives serialization traits on hundreds of structs. Keep stock dependencies unless clean rebuilds improve consistently. |
| [**zminiz**](zminiz/) | **38.5% less memory** | miniz_oxide 7600725, level 1 after reset | A WebSocket gateway keeps a compression stream per connection. Smaller buffers save memory across thousands of mostly idle clients. |
| [**zembed**](zembed/) | **1.35× short prose, 1.49× paragraphs** | Hugging Face TEI 1.10.1, MiniLM CPU inference | A help center batches short search queries for CPU embeddings. Grouping them reduces work on padding. |
| [**zhuff**](zhuff/) | **8.04–9.93× · six file slices** | bitstream-io 2.6.0, prebuilt tree, identical compressed streams | A telemetry reader decodes canonical Huffman blocks. For complete eight-bit codebooks, simple Rust bit reversal still wins. |

![Systems](art/systems.svg)

| Module | Measured result | Baseline | Real-world example |
|:--|:--|:--|:--|
| [**zalloc**](zalloc/) | **Experimental · 1.047–1.049× across nine tests** | mimalloc 0.1.52, two process studies | A job runner creates short-lived objects across threads. Test real traffic before changing allocators. |
| [**zray**](zray/) | **1.023–1.030×** | Morton encoding by shifts and masks in spread10 | A molecular viewer casts thousands of rays through the same atoms. A spatial index can pay off when many rays share one scene. |
| [**zweb**](zweb/) | **2.04× all three handler changes, 1.80× page only** | Rust sort_unstable_by and sort_unstable in HTTP handlers | A sales dashboard displays the top ten orders and median sale value. Return just those results without sorting every order. |
| [**zasync**](zasync/) | **15.37 → 1.04 ms p99** | Inline CPU work on one Tokio event loop, eight streams | A large report stalls a service’s health checks. Move the calculation to a bounded worker and monitor throughput. |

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
