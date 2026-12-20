# Zuse source index

The root Cargo crate installs the portable library and optional tuner. Patch folders are independent. Standalone crates build from their own manifests.

| Layer | Folder | Role | Integration |
|---|---|---|---|
| Z1 | [zbuild](../zbuild/) | Build profiles | Cargo tool |
| Z2 | [zsort](../zsort/) | Partial selection | Library |
| Z2 | [zstats](../zstats/) | Rank queries | Library |
| Z2 | [ztext](../ztext/) | Search and formatting | Library |
| Z2 | [zmap](../zmap/) | String aggregation | Standalone crate |
| Z2 | [zio](../zio/) | Resumable byte lines | Standalone crate |
| Z3 | [zpeg](../zpeg/) | Parsing expression grammars | Patch |
| Z3 | [zjson](../zjson/) | String scanning | Patch |
| Z3 | [zglob](../zglob/) | Glob matching | Patch |
| Z3 | [zunicode](../zunicode/) | Unicode normalization | Patch |
| Z3 | [ztoken](../ztoken/) | BERT WordPiece | Patch |
| Z3 | [zmacro](../zmacro/) | Derive expansion | Patch |
| Z3 | [zminiz](../zminiz/) | DEFLATE buffers | Patch |
| Z3 | [zembed](../zembed/) | CPU embeddings | Patch |
| Z3 | [zhuff](../zhuff/) | Huffman decoder | Standalone crate |
| Z4 | [zalloc](../zalloc/) | Thread-local allocator | Experimental crate |
| Z4 | [zray](../zray/) | Ray queries | Standalone crate |
| Z4 | [zweb](../zweb/) | HTTP handlers | Application diff |
| Z4 | [zasync](../zasync/) | Async responsiveness | Application diff |
| Z4 | [zpeep](../zpeep/) | LLVM comparisons | Compiler experiment |
