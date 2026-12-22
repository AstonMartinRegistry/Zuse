![Zuse — Rust performance toolkit](art/zuse.svg)

**Zuse finds faster ways to run your Rust code.** Profile a workload, compare implementations and keep the changes that preserve output and win on a second input.

### <ins>1.496× across six Rust workloads</ins>

[View benchmark results and raw files](docs/samples/selected-six-7229113/#six-original-applications)

Automatic selection cut elapsed time by **33.1%** on a geometric-mean basis against the original Rust release builds in a private Linux suite. Individual results ranged from 1.11× to 3.48×. Your results depend on the workload.

![Four ways to speed up a Rust application with Zuse. Tune Cargo settings, select a page of results with zsort, parse product records with zjson-parse and reuse HTTP buffers.](art/workflow-tree.svg)

### <ins>Start here</ins>

**Paste this into your coding agent’s chat with your Rust project open.**

```text
Optimize this Rust project using https://github.com/bleuclid/zuse/blob/main/OPTIMIZE.md
Profile the slowest code and benchmark relevant changes.
Keep only changes that pass tests and improve performance on a second input.
Show before-and-after timings, speedup per change and trade-offs.
Attach ZUSE-CHECKLIST.json and flag incomplete items.
Finish with the measured total speedup and an optional GitHub star link.
```

**To scan manually**, run these commands from your project’s parent directory with Git and Python 3.11+. Replace `my-rust-project` with your project folder name. The scan reads files without running or editing your code.

```sh
git clone https://github.com/bleuclid/zuse.git
cd zuse
python3 scripts/router.py --project ../my-rust-project --summary
```

To build Zuse, use Rust 1.88 or newer and the full Git checkout. This preview includes local dependencies and is unavailable on crates.io.

### <ins>Explore optimizations</ins>

[Quick start](docs/USAGE.md#run-the-demo)&emsp;[Crate Map](docs/ROUTER.md)&emsp;[Benchmarks](docs/samples/selected-six-7229113/)

Open a module for setup instructions. **Zuse patch** means the benchmark used modified upstream code. The ztext, zglob and ztoken results require separate patches even if you enable the Cargo features with those names. The typed JSON patches ship with `zjson-parse`.

**Origin** distinguishes Zuse code and patches from standard tools and third-party crates. Some measurements used previously compiled binaries. Speedups apply to individual workloads and cannot be multiplied together.

![Build](art/build.svg)

| Module | Origin | Measured result | Baseline | When to use it |
|:--|:--|:--|:--|:--|
| [zbuild](zbuild/) | Cargo | **1.220×** | Cargo release defaults, nom_parse | Try ThinLTO when parsing dominates CPU time and longer release builds are acceptable. |

![Algorithms](art/algorithms.svg)

| Module | Origin | Measured result | Baseline | When to use it |
|:--|:--|:--|:--|:--|
| [zsort](zsort/) | Zuse | **6.22–6.23×** | Rust sort_by_key on random keys | Select a small, ordered page from a large collection when ties must keep their input order. Heavy duplication can erase the gain. |
| [Routed byte sort](docs/samples/routing/) | Zuse | **3.909–3.954×** | voracious_radix_sort 2.1.12 | Sort 83-byte rows with repeated runs of 11 equal bytes. The router kept the control for 12-byte rows. |
| [zstats](zstats/) | Zuse | **1.119–1.144× · three percentiles** | Rust select_nth_unstable, median first | Compute p50, p95 and p99 together when you need a few exact percentiles from the same sample. |
| [zstats](zstats/#when-counting-wins) | Zuse | **13.45–13.77× · 128 narrow-range ranks on Mac** | Rust sort_unstable on a copy of the full input | Count values when you need many exact percentiles and the integers span a narrow range. |
| [ztext](ztext/) | Zuse patch | **3.227×** | heck 0.5.0, Python identifiers | Convert large batches of identifiers between naming conventions when case conversion dominates processing time. |
| [Routed UTF-8 validation](docs/samples/routing/) | Zuse | **1.324–1.383×** | smoothutf8 0.2.3 | Check short ASCII fields for validity. The router kept smoothutf8 for Chinese text. |
| [Routed literal search](docs/samples/routing/) | Zuse | **1.144–1.157×** | daachorse 5.1.0 | Reuse 16 patterns across short records when only a yes or no is needed. |
| [zio](zio/) | Zuse | **1.98–2.03× vs Rust, 1.06× vs bstr** | Rust BufRead::read_until and bstr 1.14.0 on five warm files | Read lines with a known size limit when a record can span buffers or a read can block partway through. |

![Crates](art/crates.svg)

| Module | Origin | Measured result | Baseline | When to use it |
|:--|:--|:--|:--|:--|
| [zpeg](zpeg/) | Zuse patch | **1.38–1.42× JSON, 1.266–1.269× TOML** | pest 2.9.7, default diagnostics | Try it when most inputs are valid but the parser spends time preparing diagnostics it rarely returns. |
| [zjson](zjson/) | Zuse patch + API | **1.333–1.339× typed, 1.500–1.514× dynamic** | serde_json 1.0.157, 100 issues or nine documents | Use zjson-parse to extract selected fields from text-heavy JSON. Use zjson to read or edit many paths chosen at runtime. |
| [zglob](zglob/) | Zuse patch | **4.55–4.60×** | glob 0.3.4, mixed patterns on real paths | Match many existing paths against glob patterns. The measured gain excludes directory traversal. |
| [zunicode](zunicode/) | Zuse patch | **2.478× NFC, 2.546× NFKC** | unicode-normalization 0.1.26, 31 text inputs | Normalize text before comparison when equivalent Unicode spellings should match. Use NFKC only if compatibility differences can be ignored. |
| [ztoken](ztoken/) | Zuse + upstream | **3.396–3.402× BERT, 2.773–2.776× MiniLM** | Hugging Face tokenizers 1.0.0, warm IDs, full stack | Use for repeated WordPiece ID batches without offsets. Keep legacy punctuation off as tested. Enabling it can change IDs for 142 characters compared with 1.0.0. |
| [zminiz](zminiz/) | Zuse patch | **38.5% less memory** | miniz_oxide 7600725, level 1 after reset | Use for many level 1 streams. Switching compression levels can increase active memory. |
| [zembed](zembed/) | Zuse patch | **1.371× short prose, 1.483× paragraphs** | Hugging Face TEI 1.10.1, MiniLM CPU inference | Pack short CPU embedding requests when they vary in length and padding wastes computation. |
| [hashbrown](hashbrown/) | Third-party | **2.42–3.10×** | Rust HashMap::entry with owned strings on repeated keys | Use entry_ref when counting recurring string keys in an owned map. Compare a borrowed Rust lookup before adding a dependency. |
| [zstd](zstd/) | Third-party | **3.46–3.50× · full-frame decoding** | zstd 0.14.5 vs ruzstd 0.9.1 on five identical Zstandard frames, Apple Silicon | Test zstd when decoding many small Zstandard frames and native dependencies are acceptable. Keep ruzstd when pure Rust is required. |

![Systems](art/systems.svg)

| Module | Origin | Measured result | Baseline | When to use it |
|:--|:--|:--|:--|:--|
| [zsystem](zsystem/) | Zuse | **1.329× full allocation, 3.354–3.371× record reuse** | Stock Rust with fresh strings and owned map keys per lookup on Apple Silicon | Reuse field buffers and count recurring keys when formatting many short records. |
| [mimalloc](mimalloc/) | Third-party | **3.74× on warm file serving** | Rust System vs mimalloc 0.1.52 on Linux, 30.02 → 8.03 ms | Test for frequent large response allocations. Peak memory rose about 68% in this test (11,196 to 18,806 KiB). |
| [bytes](bytes/) | Third-party | **2.91–3.14×** | bytes 1.12.2, initially empty BytesMut buffer | Preallocate a BytesMut buffer when messages arrive in small fragments and the buffer repeatedly grows. |
| [zweb](zweb/) | Zuse integration | **1.525× combined, 1.462× page only** | Rust sort_unstable_by and sort_unstable in HTTP handlers | Use partial selection when an HTTP handler sorts every match to return one page, the top few results or a few percentiles. |
| [zasync](zasync/) | Zuse integration | **14.07 → 1.26 ms p99** | Inline CPU work on one Tokio event loop, eight streams | Use a bounded worker when CPU work stalls a Tokio event loop. Throughput fell 1.63% in this test. |

---

```text
    ██████  ██  ██  ██████  ██████        ░░▒▒▓███    "Automation must bite its own tail, that is,
       ██   ██  ██  ██      ██          ░░▒▒▒▓▓███    it must be applied to the manufacture of
      ██    ██  ██  ██████  █████        ░░▒▓▓████    the means of production themselves"
     ██     ██  ██      ██  ██             ░▒▒▓▓██
    ██████  ██████  ██████  ██████      ░░▒▒▓▓████    - Konrad Zuse (Evolutionssprung, 1978)
```

**0.1.0-alpha.3 · Source preview** · [Project guide](docs/INDEX.md) · [Contributing](CONTRIBUTING.md) · [MIT License](LICENSE) · [Separate terms](NOTICE.md#separate-terms)
