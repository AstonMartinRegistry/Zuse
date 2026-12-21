# Zuse source index

[Who supplies each implementation](BASELINES.md#reading-the-comparisons) · [Baselines by workload](ROUTER.md)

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
| Algorithms | [ztext](../ztext/) | Search and formatting | Library |
| Algorithms | [zmap](../zmap/) | String aggregation | Standalone crate |
| Algorithms | [zio](../zio/) | Resumable byte lines | Standalone crate |
| Crates | [zpeg](../zpeg/) | Parsing expression grammars | Patch |
| Crates | [zjson](../zjson/) | Typed parsing and dynamic JSON Pointer reads and edits | Independent zjson-parse and zjson features |
| Crates | [zglob](../zglob/) | Glob matching | Patch |
| Crates | [zunicode](../zunicode/) | Unicode normalization | Patch |
| Crates | [ztoken](../ztoken/) | BERT WordPiece | Patch |
| Crates | [zminiz](../zminiz/) | DEFLATE buffers | Patch |
| Crates | [zembed](../zembed/) | CPU embeddings | Patch |
| Crates | [zstd](../zstd/) | Zstandard compression and decompression | Third-party crate |
| Research | [zhuff](../zhuff/) | Custom Huffman frames | Standalone experiment |
| Systems | [mimalloc](../mimalloc/) | Response buffer allocation | Third-party crate |
| Systems | [zsystem](../zsystem/) | Record buffers and recurring string keys | Cargo feature `zsystem` |
| Systems | [bytes](../bytes/) | BytesMut preallocation for fragmented reads | Third-party crate |
| Systems | [zray](../zray/) | Ray queries | Standalone crate |
| Systems | [zweb](../zweb/) | HTTP handlers | Application diff |
| Systems | [zasync](../zasync/) | Async responsiveness | Application diff |
