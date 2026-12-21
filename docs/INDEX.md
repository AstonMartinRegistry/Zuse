# Zuse source index

The root Cargo crate installs the portable library and optional tuner. Patch folders are independent. Standalone crates build from their own manifests.

| Category | Folder | Role | Integration |
|---|---|---|---|
| Build | [zbuild](../zbuild/) | Build profiles | Cargo tool |
| Algorithms | [zsort](../zsort/) | Partial selection | Library |
| Algorithms | [zstats](../zstats/) | Rank queries | Library |
| Algorithms | [ztext](../ztext/) | Search and formatting | Library |
| Algorithms | [zmap](../zmap/) | String aggregation | Standalone crate |
| Algorithms | [zio](../zio/) | Resumable byte lines | Standalone crate |
| Crates | [zpeg](../zpeg/) | Parsing expression grammars | Patch |
| Crates | [zjson](../zjson/) | Dynamic JSON Pointer reads and edits, string scanning | Optional library feature and separate parser patch |
| Crates | [zglob](../zglob/) | Glob matching | Patch |
| Crates | [zunicode](../zunicode/) | Unicode normalization | Patch |
| Crates | [ztoken](../ztoken/) | BERT WordPiece | Patch |
| Crates | [zmacro](../zmacro/) | Derive expansion | Patch |
| Crates | [zminiz](../zminiz/) | DEFLATE buffers | Patch |
| Crates | [zembed](../zembed/) | CPU embeddings | Patch |
| Crates | [zhuff](../zhuff/) | Huffman decoder | Standalone crate |
| Systems | [zalloc](../zalloc/) | Thread-local allocator | Experimental crate |
| Systems | [zray](../zray/) | Ray queries | Standalone crate |
| Systems | [zweb](../zweb/) | HTTP handlers | Application diff |
| Systems | [zasync](../zasync/) | Async responsiveness | Application diff |
