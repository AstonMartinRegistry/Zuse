<div align="center">

![Zuse — Rust performance toolkit](art/zuse.svg)

[**Agent instruction**](OPTIMIZE.md)　 /　 [**Cargo guide**](docs/USAGE.md)　 /　 [**Measurements**](docs/BASELINES.md)　 /　 [**Source index**](docs/INDEX.md)

</div>

# Rust optimizations by workload

Find the operation that takes the most time in your program. Each result compares a workload with the named Rust function, upstream crate or application pattern. [See the measurements and limits](docs/BASELINES.md).

> **Private research preview.** These results describe experiments. A speedup alone does not qualify a component for release. Keep the existing implementation whenever safety, edge cases or behavior remain unresolved.

### Give your agent one instruction

```text
Use https://github.com/AstonMartinRegistry/Zuse/blob/main/OPTIMIZE.md to optimize this Rust project. Compare with the current implementation. Keep only safe, verified changes with all identified edge cases covered. Report measured gains and unresolved risks.
```

Your agent needs read access to this private repository. It can use a local checkout of [OPTIMIZE.md](OPTIMIZE.md) instead.

<details>
<summary>Browse the interactive field guide offline</summary>

Run `python3 scripts/preview.py > Zuse.html` from the repository root and open the file. It contains the artwork, all 20 module cards, and a copy button for the instruction. Only the links to GitHub require network access.

</details>

![Build](art/build.svg)

| Module | Measured result | Baseline | When it helps |
|:--|:--|:--|:--|
| [**zbuild**](zbuild/) | **1.225×** | Cargo release defaults, nom_parse | Try thin LTO for CPU-bound parsers. |

[See each program and its selected build settings](zbuild/RESULTS.md) · [Raw measurements](zbuild/samples/retest.jsonl)

![Algorithms](art/algorithms.svg)

| Module | Measured result | Baseline | When it helps |
|:--|:--|:--|:--|
| [**zsort**](zsort/) | **5.84–5.90×** | Rust sort_by_key on random keys | Select a 50-row page without sorting the full index. Duplicates can erase the gain. |
| [**zstats**](zstats/) | **Hold · 0.067× worst case** | Rust sort_unstable for multiple ranks | Keep standard sorting for broad rank requests. A 128-rank case took 15× as long. |
| [**ztext**](ztext/) | **3.22×** | heck 0.5.0, Python identifiers | Try the case conversion patch when renaming many identifiers. |
| [**zmap**](zmap/) | **1.15×** | Rust HashMap::entry with owned strings, ten books | Probe before allocating when the same keys recur often. |
| [**zio**](zio/) | **2.00×** | Rust BufRead::read_until, five warm files | Read bounded byte lines across multiple buffers. Against bstr the gain was only 4.5%. |

```rust
let prices = [20, 10, 20, 30];
let ids = zuse::sort::page_by(&prices, 1, 2, Ord::cmp);
assert_eq!(ids, [0, 2]); // Ties stay in input order.
```

![Crates](art/crates.svg)

| Module | Measured result | Baseline | When it helps |
|:--|:--|:--|:--|
| [**zpeg**](zpeg/) | **1.44–1.45× JSON, 1.27–1.28× TOML** | pest 2.9.7, default diagnostics | Delay error construction when most parses succeed. |
| [**zjson**](zjson/) | **1.176×** | serde_json 1.0.157, typed GitHub issues | Use for string-heavy JSON. Numeric inputs can slow down. |
| [**zglob**](zglob/) | **4.34×** | glob 0.3.4, mixed patterns on real paths | Use for repeated path matching. Directory traversal was excluded. |
| [**zunicode**](zunicode/) | **2.25× NFC, 2.31× NFKC** | unicode-normalization 0.1.26, 31 text inputs | Use when composing multilingual text. |
| [**ztoken**](ztoken/) | **Hold · punctuation differs** | Hugging Face tokenizers 0.23.2 | Keep the released encoder when exact token IDs and offsets matter. |
| [**zmacro**](zmacro/) | **Unverified together** | syn 2.0.119 and proc-macro2 1.0.107 | Test both patches when derives dominate clean builds. |
| [**zminiz**](zminiz/) | **38.5% less memory** | miniz_oxide 7600725, level 1 after reset | Use for many concurrent streams that rarely switch to higher compression. |
| [**zembed**](zembed/) | **1.35× short prose, 1.49× paragraphs** | Hugging Face TEI 1.10.1, MiniLM CPU inference | Pack short CPU embedding requests when padding wastes work. |
| [**zhuff**](zhuff/) | **No matched baseline** | External decoder for the same bitstream required | Investigate when complete eight-bit codebooks are common. |

![Systems](art/systems.svg)

| Module | Measured result | Baseline | When it helps |
|:--|:--|:--|:--|
| [**zalloc**](zalloc/) | **Hold · 1.078× measured** | mimalloc 0.1.52, nine workloads | Keep mimalloc in production. A startup stress test timed out. |
| [**zray**](zray/) | **1.023–1.030×** | Morton encoding by shifts and masks in spread10 | Try a lookup table when rebuilding spatial indexes frequently. |
| [**zweb**](zweb/) | **2.04× combined, 1.80× page only** | Rust sort_unstable_by and sort_unstable in HTTP handlers | Use when listings, reports or percentiles trigger full sorts. |
| [**zasync**](zasync/) | **15.37 → 1.04 ms p99** | Inline CPU work on one Tokio event loop, eight streams | Offload CPU work when health checks stall. Throughput fell 2.2%. |
| [**zpeep**](zpeep/) | **No verified gain** | Stock LLVM optimization pipeline | Keep the standard compiler for production. |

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
