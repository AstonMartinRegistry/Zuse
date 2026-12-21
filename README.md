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

> **Private research preview.** These results describe experiments. A speedup alone does not qualify a component for release. Keep the existing implementation whenever safety, edge cases or behavior remain unresolved.

### How much faster was the combined build?

Over six Rust workloads, the build recipe reached **1.234–1.236×** the stock release performance by CPU cycles. With compatible library and application changes, it reached **1.425–1.429×**. Most of the extra gain came from selecting only the requested rows in a web application.

A read-only catalog layout raised the result to **1.481–1.483× by cycles** and **1.397–1.400× by wall time**. Hand-tuned Rust using the same layout reached **1.479× by cycles**, effectively tied. The layout added about 2 MiB of startup memory and increased p99 latency compared with the earlier hand-tuned server. Keep it experimental.

[See the six workloads, controls and limitations](docs/COMBINED.md)

### New experiments

| Operation | Measured speedup | When it helps |
|:--|:--|:--|
| [CSV output](ztext/#two-integer-columns) | **1.29–1.35×** vs the fastest tested released writer | Export 12,288 pairs of request IDs and latencies. Tiny batches can lose. |
| [Dynamic JSON fields](zjson/#reading-or-changing-many-fields-at-once) | **1.83–1.84×** vs serde_json 1.0.157 | Parse and read or edit hundreds of fields per document. For borrowed data, simd-json was faster. |

### What to try first

| Workload | Established option | Zuse alternative |
|:--|:--|:--|
| Frequent allocation of response buffers | [Test mimalloc against Rust System](docs/CHOICES.md#memory-allocation) | [zalloc](zalloc/) passed targeted fork tests. Reusing buffers with mimalloc still won 7 of 8 file-serving comparisons. |
| BERT tokenization | [Reuse a released Hugging Face tokenizer](docs/CHOICES.md#bert-tokenization) | [WordPiece patch](ztoken/) reached 1.051–1.058× on new rows using the released API. The development stack has separate offset limitations. |
| Small, fragmented reads | [Preallocate a BytesMut buffer](docs/CHOICES.md#fragmented-network-reads) | [Bounded reader example](zio/fragmented.rs) using bytes. Earlier 4 KiB preallocation tests reached 2.91–3.15× vs starting empty. |
| Huffman decoding | [Check format compatibility and compare optimized decoders](docs/CHOICES.md#huffman-decoding) | [zhuff](zhuff/) uses a different frame format. Zstandard HUF won on all six real-file slices. |

[Compare measurements, trade-offs and setup steps](docs/CHOICES.md)

### Give your agent one instruction

```text
Use https://github.com/AstonMartinRegistry/Zuse/blob/main/OPTIMIZE.md to optimize this Rust project. Compare my current code, established libraries and relevant Zuse optimizations. Test changes separately and together with build tuning. Keep only safe, verified changes with all identified edge cases covered. Report measured gains and unresolved risks.
```

Your agent needs read access to this private repository. It can use a local checkout of [OPTIMIZE.md](OPTIMIZE.md) instead.

<details>
<summary>Browse the interactive field guide offline</summary>

Run `python3 scripts/preview.py > Zuse.html` from the repository root and open the file. It contains the artwork, all 20 module cards, and a copy button for the instruction. Only the links to GitHub require network access.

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
| [**zstats**](zstats/) | **7.73–7.84× · 128 ranks in a narrow range** | Rust copy and sort_unstable | A monitoring dashboard requests 128 percentiles from one batch of tightly clustered latency readings. |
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
| [**zjson**](zjson/) | **1.176×** | serde_json 1.0.157, typed GitHub issues | An issue tracker imports JSON containing long titles, comments and labels. Numeric feeds can be slower. |
| [**zglob**](zglob/) | **4.34×** | glob 0.3.4, mixed patterns on real paths | A backup tool filters a manifest of file paths against exclusion patterns before uploading files. |
| [**zunicode**](zunicode/) | **2.25× NFC, 2.31× NFKC** | unicode-normalization 0.1.26, 31 text inputs | A catalog search matches full-width product codes to ordinary Latin letters and digits using NFKC. |
| [**ztoken**](ztoken/) | **12.96–14.40× · first ID batch, full development stack** | Hugging Face tokenizers 0.23.2 encode_fast | A search indexer needs BERT token IDs for batches of documents. Use the released encoder for highlighting offsets. |
| [**zmacro**](zmacro/) | **Tested together · mixed timings** | syn 2.0.119 and proc-macro2 1.0.107 | A generated SDK derives serialization traits on hundreds of structs. Keep stock dependencies unless clean rebuilds improve consistently. |
| [**zminiz**](zminiz/) | **38.5% less memory** | miniz_oxide 7600725, level 1 after reset | A WebSocket gateway keeps a compression stream per connection. Smaller buffers save memory across thousands of mostly idle clients. |
| [**zembed**](zembed/) | **1.35× short prose, 1.49× paragraphs** | Hugging Face TEI 1.10.1, MiniLM CPU inference | A help center batches short search queries for CPU embeddings. Grouping them reduces work on padding. |
| [**zhuff**](zhuff/) | **No matched baseline** | External decoder for the same bitstream required | A telemetry reader decodes blocks with a complete eight-bit Huffman codebook. Check format compatibility first. |

![Systems](art/systems.svg)

| Module | Measured result | Baseline | Real-world example |
|:--|:--|:--|:--|
| [**zalloc**](zalloc/) | **Experimental · 1.047× across nine tests** | mimalloc 0.1.52, eight pairs per case | A job runner creates short-lived objects across threads. Test real traffic before changing allocators. |
| [**zray**](zray/) | **1.023–1.030×** | Morton encoding by shifts and masks in spread10 | A molecular viewer casts thousands of rays through the same atoms. A spatial index can pay off when many rays share one scene. |
| [**zweb**](zweb/) | **2.04× all three handler changes, 1.80× page only** | Rust sort_unstable_by and sort_unstable in HTTP handlers | A sales dashboard displays the top ten orders and median sale value. Return just those results without sorting every order. |
| [**zasync**](zasync/) | **15.37 → 1.04 ms p99** | Inline CPU work on one Tokio event loop, eight streams | A large report stalls a service’s health checks. Move the calculation to a bounded worker and monitor throughput. |
| [**zpeep**](zpeep/) | **No verified gain** | Stock LLVM optimization pipeline | A compiler engineer checks whether a packet parser repeats a length comparison after two branches merge. |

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

**Private engineering preview** · [Verification](docs/VERIFY.md) · [Attribution](NOTICE.md)
