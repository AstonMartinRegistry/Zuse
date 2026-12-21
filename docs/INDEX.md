# Zuse project guide

| I want to | Start here |
|---|---|
| Try the demo or add a feature | [Quick start](USAGE.md) |
| Optimize a project with an agent | [Agent instructions](../OPTIMIZE.md) |
| Find a faster implementation | [Crate Map](ROUTER.md) |
| Configure build-time or runtime selection | [Routing](ROUTING.md) |
| Check the numbers | [Performance review](samples/selected-six-7229113/) · [Methodology](BASELINES.md) |
| Review the source preview | [Release notes](RELEASE.md) · [Verification](VERIFY.md) · [Usage terms](../NOTICE.md) |

<details>
<summary>Source index by category</summary>

The root Cargo crate installs the portable library and optional tuner. Patch folders are independent. Standalone crates build from their own manifests.

| Category | Folder | Role | Integration |
|---|---|---|---|
| Routing | [Build-time selection](ROUTING.md#build-time-selection) | Compare compiled implementations on two inputs | Cargo command |
| Routing | [Calibration](../src/route.rs) | Compare pure functions on local data | Root API |
| Routing | [Batch routes](../src/routing.rs) | Sort, UTF-8, decimal and literal search | Cargo feature `phase3` |
| Routing | [Evidence](../scripts/evidence.py) | Generate benchmark priorities from both passes | [Agent CLI](ROUTING.md) |
| Build | [zbuild](../zbuild/) | Build profiles | Cargo tool |
| Algorithms | [zsort](../zsort/) | Partial selection | Library |
| Algorithms | [zstats](../zstats/) | Rank queries | Library |
| Algorithms | [ztext](../ztext/) | Identifier conversion, search and formatting | Separate heck patch and library APIs |
| Algorithms | [zmap](../zmap/) | String aggregation | Standalone crate |
| Algorithms | [zio](../zio/) | Resumable byte lines | Standalone crate |
| Crates | [zpeg](../zpeg/) | Parsing expression grammars | Patch |
| Crates | [zjson](../zjson/) | Typed parsing and dynamic JSON Pointer reads and edits | Independent zjson-parse and zjson features |
| Crates | [zglob](../zglob/) | Glob matching | Patch |
| Crates | [zunicode](../zunicode/) | Unicode normalization | Patch |
| Crates | [ztoken](../ztoken/) | BERT WordPiece | Patch |
| Crates | [zminiz](../zminiz/) | DEFLATE buffers | Patch |
| Crates | [zembed](../zembed/) | CPU embeddings | Patch |
| Crates | [hashbrown](../hashbrown/) | Repeated string keys | Third-party crate |
| Crates | [zstd](../zstd/) | Zstandard compression and decompression | Third-party crate |
| Research | [zalloc](../zalloc/) | Experimental Linux allocator | Keep disabled by default due to fork risk |
| Research | [zpeep](../zpeep/) | LLVM pass experiments | Disabled after a verification failure |
| Research | [zhuff](../zhuff/) | Custom Huffman frames | Standalone experiment |
| Systems | [mimalloc](../mimalloc/) | Response buffer allocation | Third-party crate |
| Systems | [zsystem](../zsystem/) | Record buffers and recurring string keys | Cargo feature `zsystem` |
| Systems | [bytes](../bytes/) | BytesMut preallocation for fragmented reads | Third-party crate |
| Research | [zray](../zray/) | Ray queries | Archived experiment |
| Systems | [zweb](../zweb/) | HTTP handlers | Application diff |
| Systems | [zasync](../zasync/) | Async responsiveness | Application diff |

</details>
