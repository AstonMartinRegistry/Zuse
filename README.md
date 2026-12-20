<div align="center">

![Zuse — Rust performance toolkit](art/zuse.svg)

[**Agent instruction**](OPTIMIZE.md)　 /　 [**Cargo guide**](docs/USAGE.md)　 /　 [**Measurements**](zbuild/RESULTS.md)　 /　 [**Source index**](docs/INDEX.md)

</div>

# Rust optimizations by workload

Find the operation that takes the most time in your program. Each result below compares one change with the baseline shown. Test it on your own inputs before adopting it.

### Give your agent one instruction

```text
Use https://github.com/AstonMartinRegistry/Zuse/blob/main/OPTIMIZE.md to optimize this Rust project. Keep only verified improvements and report the measured speedup.
```

Your agent needs read access to this private repository. It can use a local checkout of [OPTIMIZE.md](OPTIMIZE.md) instead.

<details>
<summary>Browse the interactive field guide offline</summary>

Run `python3 scripts/preview.py > Zuse.html` from the repository root and open the file. It contains the artwork, all 20 module cards, and a copy button for the instruction. Only the links to GitHub require network access.

</details>

![Build](art/build.svg)

| Module | Measured result | Baseline | When it helps |
|:--|:--|:--|:--|
| [**zbuild**](zbuild/) | **1.225×** | Default Cargo release, nom_parse | Try thin LTO when parsing takes most of the runtime. |

[See each program and its selected build settings](zbuild/RESULTS.md) · [Raw measurements](zbuild/samples/retest.jsonl)

![Algorithms](art/algorithms.svg)

| Module | Measured result | Baseline | When it helps |
|:--|:--|:--|:--|
| [**zsort**](zsort/) | **7.22× broad, 1.77× mixed** | Full sort in the listing prototype, excluding HTTP | Select just one page when a filter returns many matches. |
| [**zstats**](zstats/) | **≈20×** | Earlier Zuse rank lookup, synthetic boundary cases | Use for tightly clustered integers that straddle a power of two. |
| [**ztext**](ztext/) | **3.22×** | Stock heck, Python identifiers | Try the case conversion patch when renaming many identifiers. |
| [**zmap**](zmap/) | **1.15×** | Direct String entry, eleven prepared inputs | Probe before allocating when the same keys recur often. |
| [**zio**](zio/) | **2.00×** | Reused read_until buffer, five warm files | Read bounded byte lines when records can span multiple reads. |

```rust
let prices = [20, 10, 20, 30];
let ids = zuse::sort::page_by(&prices, 1, 2, Ord::cmp);
assert_eq!(ids, [0, 2]); // Ties stay in input order.
```

![Crates](art/crates.svg)

| Module | Measured result | Baseline | When it helps |
|:--|:--|:--|:--|
| [**zpeg**](zpeg/) | **1.42× JSON, 1.23× TOML** | pest with the outline patch and detailed errors enabled | Delay building error descriptions when most parses succeed. |
| [**zjson**](zjson/) | **1.176×** | Stock serde_json, typed GitHub issues | Use for string-heavy JSON. Numeric inputs can slow down. |
| [**zglob**](zglob/) | **1.66–1.67×** | First Zuse patch, trailing-star patterns | Use when many patterns end in a wildcard. Mixed paths gained 1.8%. |
| [**zunicode**](zunicode/) | **1.73× NFC, 1.78× NFKC** | Earlier Zuse normalization, 31 release-mode inputs | Use when composing Unicode text. Decomposition stayed near parity. |
| [**ztoken**](ztoken/) | **1.185×** | Guarded BERT patch, 20 locales | Try for multilingual WordPiece encoding after checking offset requirements. |
| [**zmacro**](zmacro/) | **Unverified together** | Stock syn and proc-macro2 | Test both patches when derives dominate clean builds. |
| [**zminiz**](zminiz/) | **49.5% less memory** | Slim patch, level 1 streams after reset | Use for many concurrent streams that rarely switch to higher compression. |
| [**zembed**](zembed/) | **1.33×** | Adaptive MiniLM batching, short prose | Pack short CPU embedding requests when padding wastes work. |
| [**zhuff**](zhuff/) | **9.5× uniform, 1.048× nonuniform** | Prior m6b four-stream decoder | The largest gain needs a complete eight-bit codebook. |

![Systems](art/systems.svg)

| Module | Measured result | Baseline | When it helps |
|:--|:--|:--|:--|
| [**zalloc**](zalloc/) | **1.078×** | mimalloc, nine workloads | Test the delayed patch in isolation. A startup stress test timed out. |
| [**zray**](zray/) | **1.023–1.030×** | Original Morton bit spreading, two build profiles | Try a lookup table when rebuilding spatial indexes frequently. |
| [**zweb**](zweb/) | **2.04× combined, 1.80× page only** | Original HTTP server, 100,000 requests | Use when listings, reports or percentiles trigger full sorts. |
| [**zasync**](zasync/) | **15.37 → 1.04 ms p99** | Original Tokio health check, eight streams | Offload CPU work when health checks stall. Throughput fell 2.2%. |
| [**zpeep**](zpeep/) | **Near parity** | Original LLVM pipeline | Use for compiler experiments on comparison-heavy code. |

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
