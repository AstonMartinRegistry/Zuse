<div align="center">

![Zuse — Rust performance toolkit](art/zuse.svg)

[**Agent instruction**](OPTIMIZE.md)　 /　 [**Cargo guide**](docs/USAGE.md)　 /　 [**Measurements**](zbuild/profile-matrix.csv)　 /　 [**Source index**](docs/INDEX.md)

</div>

# +4.0% throughput across 24 Rust programs

**Up to +22.5% on the parser.** Zuse selected new Cargo settings for 12 programs. All 12 ran faster in a fresh retest, averaging **+8.2%**. The other 12 kept their original builds. No Rust source edits.

These are geometric means against default release builds on Linux x86-64. The median gain across all 24 was **1.1%**. [See the method and reproduce the numbers](zbuild/RESULTS.md).

Zuse runs your workload against several builds, checks the result, and measures the winner again. When the bottleneck is a function, the library and patch collection give your agent targeted alternatives to test.

### Give your agent one instruction

```text
Use https://github.com/AstonMartinRegistry/Zuse/blob/main/OPTIMIZE.md to optimize this Rust project. Keep only verified improvements and report the measured speedup.
```

Your agent needs read access to this private repository. It can use a local checkout of [OPTIMIZE.md](OPTIMIZE.md) instead.

<details>
<summary>Browse the interactive Z1–Z4 field guide offline</summary>

Run `python3 scripts/preview.py > Zuse.html` from the repository root and open the file. It contains the artwork, all 20 module cards, and a copy button for the instruction. Only the links to GitHub require network access.

</details>

### Run it yourself

```sh
# From the Zuse checkout
cargo install --path . --locked --features tuner --bin cargo-zuse

# From your Rust project
cargo zuse inspect
cargo zuse tune --bin my_app --out ../zuse-run --confirm-arg second.csv -- first.csv
```

Replace the binary and inputs with a trusted, repeatable batch command that prints a stable result. Zuse writes the measurements to `results.json`. You get a `recommended.toml` only when the improvement repeats. [See how to apply it.](docs/USAGE.md)

## The scorecard

| Experiment | Measured result | Scope |
|:--|--:|:--|
| [Cargo tuner](zbuild/) | **+19.8%** | Parser throughput on the second input, six paired wins |
| [Pagination](zweb/) | **1.80×** | Page selection alone, detached HTTP server |
| [BERT normalization](ztoken/) | **+18.5%** | 20 held-out locales against the guarded patch |
| [Streaming compression](zminiz/) | **−49.5%** | Resident memory per level 1 stream after reset |
| [Health checks](zasync/) | **15.37 → 1.04 ms** | p99 under load, with 2.2% lower throughput |

The four build profiles ran on **24 unchanged Rust programs**. Thin LTO averaged 1.030× and fat LTO 1.030× on the main inputs. Fat LTO ranged from 0.908× to 1.217×. These are geometric means of throughput ratios on one Linux x86-64 host. The larger gains in the table come from individual experiments with different baselines. They do not add together.

![Z1 — Build](art/z1.svg)

**Start with the project you already have.** Inspect dependencies, compare code generation settings, and separate the edit loop from the shipping build.

[**zbuild**](zbuild/) · [Cargo command](src/bin/cargo-zuse.rs) · [Iteration profile](profiles/iterate.toml) · [Raw samples](zbuild/samples/profiles.jsonl)

![Z2 — Algorithms](art/z2.svg)

**Change the work a function does.** The first three APIs ship in the root crate. The last two have separate manifests.

| Module | Use it when |
|:--|:--|
| [**zsort**](zsort/) | You want one stable page from a large collection, or a packed integer sort. |
| [**zstats**](zstats/) | You need multiple ranks from the same array without changing it. |
| [**ztext**](ztext/) | You search for the same pattern repeatedly or format integers into an existing string. |
| [**zmap**](zmap/) | You aggregate repeated string keys without always allocating first. |
| [**zio**](zio/) | You need bounded line scanning that can resume after a blocked read. |

```rust
let prices = [20, 10, 20, 30];
let ids = zuse::sort::page_by(&prices, 1, 2, Ord::cmp);
assert_eq!(ids, [0, 2]); // Ties stay in input order.
```

![Z3 — Crates](art/z3.svg)

**Test a patch against its intended dependency.** Each directory describes its base, result and known tradeoffs. Patches are opt-in.

| Parsing | Text | Data |
|:--|:--|:--|
| [**zpeg** · pest diagnostics](zpeg/) | [**zunicode** · normalization](zunicode/) | [**zminiz** · DEFLATE](zminiz/) |
| [**zjson** · string scanning](zjson/) | [**ztoken** · WordPiece](ztoken/) | [**zembed** · CPU embeddings](zembed/) |
| [**zglob** · path patterns](zglob/) | [**zmacro** · derive expansion](zmacro/) | [**zhuff** · Huffman codec](zhuff/) |

![Z4 — Systems](art/z4.svg)

**Measure the whole application.** These components are independent projects and experiments. Installing the tuner leaves your allocator and toolchain alone.

[**zalloc** · memory](zalloc/)　/　[**zray** · spatial queries](zray/)　/　[**zweb** · HTTP](zweb/)　/　[**zasync** · scheduling](zasync/)　/　[**zpeep** · LLVM](zpeep/)

---

```text
    ██████  ██  ██  ██████  ██████      Z1    BUILD
       ██   ██  ██  ██      ██          Z2    ALGORITHMS
      ██    ██  ██  ██████  █████       Z3    CRATES
     ██     ██  ██      ██  ██          Z4    SYSTEMS
    ██████  ██████  ██████  ██████      ░░▒▒▓▓████
```

**Private engineering preview** · [Verification](docs/VERIFY.md) · [Attribution](NOTICE.md)
