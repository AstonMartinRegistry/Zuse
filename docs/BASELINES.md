# What each measurement compares

[Additional API measurements, patch comparisons and regressions](COVERAGE.md)

The baseline is the function, upstream dependency or application pattern being replaced. For a throughput ratio above 1, larger is faster. A measurement describes the named workload only. Missing comparisons stay unscored. [Release criteria](../OPTIMIZE.md) apply separately to every change.

## Standard library

The [page benchmark](../scripts/pages.rs) builds a stable index with Rust’s `sort_by_key` and extracts 50 positions. Both implementations return exactly the same original indices. For random keys the geometric means were 5.84× and 5.90× across three lengths and three offsets per seed. Duplicates reduced these to 2.20× and 2.03×. One duplicate-heavy result was 0.98×. [First sample](samples/j00837.txt) · [Second sample](samples/j00838.txt)

The [rank benchmark](../scripts/offset.rs) copies the input to preserve the caller’s data, then uses `select_nth_unstable` for one rank or `sort_unstable` for multiple ranks. Each result is checked against an independent sort. Both benchmarks alternate order over ten pairs per case and report the ratio of median times. See [reproduction commands](VERIFY.md).

**Historical zstats regression at 4d626b4.** A rank is a position in the sorted array. The 128-rank test requests 128 evenly spaced positions. When a narrow cluster crosses a high bit, many ranks can land in a single bucket. The original implementation could search that bucket repeatedly.

| 300,001 integers from 2,147,483,584 through 2,147,487,679 | Rust copy and sort | Zuse rank selection |
|:--|--:|--:|
| [Seed 33437](samples/j00839.txt) | 2.83 ms | 41.88 ms |
| [Seed 71983](samples/j00840.txt) | 2.79 ms | 41.42 ms |

The revised selector counts offsets from the minimum. The same two seeds took 0.349 and 0.347 ms against 2.720 and 2.724 ms for copy and sort. A new seed took 0.356 ms against 2.749 ms. [First](samples/rank-33437.txt) · [Second](samples/rank-71983.txt) · [New](samples/rank-349983.txt). Columns give length, minimum possible value, range width, rank count, stock ns, Zuse ns and ratio. Single-rank queries copy and select directly.

## Dependency comparisons

[Typed JSON parsing](../zjson/#parsing-typed-github-issues) measures deserialization and drop. [Dynamic JSON field lookup](../zjson/#packaged-benchmark) includes a separate batch of reads or edits. The ratios apply to different workloads and cannot be multiplied.

- **Unicode.** [Paired times](samples/normalization.json) cover 31 inputs, eight rounds each. Take the median of stock time divided by patched time within each input, then the geometric mean across inputs for each normalization form.
- **Parsing.** Both pest patches ran together against unmodified pest 2.9.7. With detailed errors enabled, JSON measured 1.43× and TOML 1.21–1.22×. The README uses default settings. Both glob patches ran together against glob 0.3.4 on mixed patterns. Literal-only patterns gained just 5.6–7.2%.
- **Embeddings.** All three CPU patches ran against unmodified TEI 1.10.1 on one Xeon Platinum 8488C thread. Short prose rose from 58.67 to 78.95 rows/s and mixed paragraphs from 22.37 to 33.41. All 144 MiniLM vectors matched byte for byte. These timings exclude tokenization and networking.
- **Tokenization.** Compare the three-patch stack with [tokenizers 1.0.0](../ztoken/#comparison-with-tokenizers-100) for warm BERT and MiniLM IDs. The opt-in compatibility setting preserves older punctuation rules and can change IDs relative to 1.0.0.
- **Earlier tokenizer baseline.** The [historical BERT development stack](../ztoken/#historical-bert-ids-only) and released tokenizers 0.23.2 produced the same IDs on 36 files. In two runs, IDs-only encoding without special tokens measured 20.31–20.46× the throughput of encode_fast on those files. This comparison covers the entire development stack including upstream work. That earlier stack differed on punctuation. [The opt-in compatibility patch](../ztoken/) addresses those cases. Native offsets are still missing.
- **Allocation.** The old delayed policy could hang at startup during fork. [Guarded allocator results](../zalloc/) cover a separate patch against mimalloc 0.1.52. Keep application defaults unless verified.
- **Compression.** The memory comparison uses 192 simultaneous miniz_oxide streams after reset. Huffman needs a reference decoder with equivalent framing and codebooks before a ratio is meaningful.

## Application comparisons

[Combined application and build study](COMBINED.md)

The HTTP control sorts matching indices, report rows and prices with standard Rust sorts. The server benchmark recorded 1,728 requests/s for the control, 3,121 for page selection and 3,514 for all changes. Ratios use paired measurements. All 100,000 response digests matched. The separate async test compares running handler work directly on the event loop with bounded offloading. Measure throughput and tail latency together.
