# Six Rust workloads with Zuse

**The combined build was about 15.5% faster by CPU cycles than build tuning alone.** The biggest change came from selecting exactly the rows needed to answer a web request. The table shows speed ratios from two runs. Each number divides stock cycles by candidate cycles. Above one is faster.

| Program | Build only | Build and application changes | Added changes |
|:--|--:|--:|:--|
| Allocation | 1.536 / 1.540 | 1.556 / 1.554 | Shared mimalloc shim only |
| Ray queries | 1.178 / 1.173 | 1.172 / 1.172 | Retained all eight required scene layouts |
| Classic Rust | 1.372 / 1.363 | 1.482 / 1.462 | Borrowed keys, name comparison, top 100, integer sorting and formatting, JSON |
| Generics | 1.158 / 1.159 | 1.159 / 1.159 | Kept all 40 generic key types |
| Huffman | 1.114 / 1.113 | 1.111 / 1.110 | Striped length counts and skipping empty buckets on the original bitstream |
| HTTP application | 1.113 / 1.114 | 2.441 / 2.438 | Page selection, top reports, two percentiles, prebuilt search and JSON |
| **Geometric mean** | **1.236 / 1.234** | **1.429 / 1.425** | **1.156 / 1.154 vs build only** |

The difference between the two optimized arms on the three untouched programs includes training and measurement variation. Huffman did not improve over build tuning. Wall-clock ratios were 1.188 / 1.191 for build only and 1.346 / 1.345 combined against stock. The corresponding user instruction ratios were 1.447 / 1.447 and 1.686 / 1.686. Server wall time covers the request window. Batch wall time includes process and measurement startup.

## Controls

The six workloads came from the private benchmark checkout dd940a5 with Rust 1.100.1 and LLVM 23.1.5 on Linux x86-64. Stock binaries used Cargo release and System. Both optimized arms used the iteration 3 recipe with the mimalloc shim, fat LTO, one codegen unit, x86-64-v3, LLVM inline threshold 1000, static relocation and BOLT trained separately on training inputs. All twelve optimized executables contained rewritten text. Static relocation disables PIE here. Keep these binaries isolated from production.

The integration drew on Zuse 4d626b4. Only compatible code was applied. The proc-macro2 1.0.107 and serde_json 1.0.157 patches matched. The suite uses syn 3 so the syn 2 patch was excluded. zsort, zmap, ztext, zweb and compatible zhuff library changes were used. The allocator experiments, custom LLVM plugins, new zstats, full zhuff frame format and unrelated dependencies were excluded. The web application used the standard library for report selection and the two quantiles. No change to tests, checksums, generator, workloads or official checkout. Application edits make this a separate experiment outside the frozen-source compiler leaderboard.

The build-only and combined builds took 331 and 415 CPU seconds including training, respectively, versus the archived stock build’s 93 seconds. Build load differed. Executable totals were 33.61 MB in both optimized arms. Expect substantial build cost.

## Verification and replay

Each optimized build passed 106 tests and all six original checksums. Smaller diagnostic inputs and training inputs also matched. Each timing run used nine rotating interleaved rounds of all three variants on the same physical core with two hardware threads. The server handled 2,000 measured requests per sample. Linux counted user and kernel cycles. The counter reader ran with elevated permissions while the workloads ran as the ordinary user. Batch counts include the same privilege-drop launcher in all three arms. System counter settings were unchanged.

[First run](samples/run2.json) · [Repeat](samples/run3.json). In each, base is stock, inc is build only and cand includes source changes. The score takes each arm’s median for each program, divides matching medians and gives equal weight to each program. These are repeat measurements of the same binaries. A separate HTTP replay used 12 new seeds per concurrency level and matched response digests with zero reported errors across 216,000 requests excluding warmup. [One in flight](samples/requests-1.jsonl) · [Four](samples/requests-4.jsonl) · [Eight](samples/requests-8.jsonl).

Run `python3 scripts/combined.py` to recalculate the tables and check digests. The private benchmark sources and build binaries are separate. There is no independent six-program holdout or guarantee of the same gains in another application.

## Position-independent executables

We also tested the entire combined arm with position-independent code. All six executables were ELF DYN and had BOLT-rewritten text. Across [six rounds](samples/runpie.json) and [a repeat](samples/runpie2.json), speedups were 1.420× and 1.419× by cycles and 1.345× and 1.338× on wall time vs stock. This retained over 99% of the non-PIE throughput. Here inc means the non-PIE combined build and cand means PIE. Prefer retaining PIE when testing the stack in an application.

The separate concurrency checks above yielded 2.31×, 2.36× and 2.45× median paired HTTP throughput vs stock at 1, 4 and 8 in-flight requests respectively. These are loopback timings.

## Hand-tuned Rust control

Would an experienced developer get the same benefit with ordinary Rust? Across the same six workloads, **hand-tuned Rust led by 1.1% in cycles and 0.6% in wall time**. Both used the optimized build recipe. The hand-tuned arm used released dependencies without Zuse patches. It borrowed keys for aggregation and name comparisons, selected the top 100 and the two medians directly and used standard integer formatting. The web handler reused a memchr searcher, partitioned its index in place and selected just the requested reports and percentiles.

| Compared with stock | Hand-tuned Rust | Combined Zuse |
|:--|--:|--:|
| All six, cycles | 1.442× | 1.426× |
| All six, wall time | 1.353× | 1.346× |
| Classic Rust, cycles | 1.479× | 1.479× |
| HTTP application, cycles | 2.563× | 2.422× |

The original Zuse page helper built another index. The control reused an existing mutable index. This is a candidate explanation for the HTTP difference. Several other implementation details also differed.

The hand-tuned build passed the 106 tests and six checksums. In the [12-round comparison](samples/tuned.json), base is stock, inc is hand-tuned and cand is the combined build. Three workers each measured two programs, rotating the order of the three arms after warmup. Compare within the run because the degree of parallelism differed from the earlier measurements.

## Can Zuse reuse the web handler’s index?

Yes. In a separate HTTP-only comparison, [in-place page selection](../zsort/page_in_place.rs) improved throughput per CPU cycle by **2.9–3.5%** over the original combined application. The hand-tuned control still led by **0.4–0.8%**. These small differences may include measurement noise. This changes only the page selection step and has no new six-program score.

[First run](samples/compare-reuse.json) · [Repeat](samples/compare-reuseB.json). Each run rotated the original combined application (full), hand-tuned version (expert) and in-place version (inplace) for 12 measured rounds after warmup. The two runs used separate cores. The new build passed tests and all six checksums. Another [100,000 selection cases](../zsort/verify_inplace.rs) matched fully sorted pages and preserved every element. The caller must own a mutable list whose order can change. Use a unique tie-breaker for reproducible pagination.

## Compact catalog

For a read-only product catalog, group product IDs, prices and ratings by category at load time. Scan these compact fields for filter and report requests. Fetch full records only when needed for text, ordering or output. The experiment used 50,000 records in 20 categories and kept the original record array. Mutating records would require maintaining or rebuilding the index. The experiment made the dataset immutable.

| Six-program experiment | Ordinary tuned Rust | Zuse | Zuse wall time |
|:--|--:|--:|--:|
| [Original tuned control, compact Zuse](samples/cat.json) | 1.439× | 1.481× | 1.397× |
| [Same compact layout in both](samples/layout.json) | 1.479× | 1.483× | 1.400× |

Ratios are against stock. The first two result columns use cycles. The final column divides stock elapsed time by Zuse elapsed time. Both comparisons used 12 rotating rounds, the same tuned build recipe and the original program checksums. The Zuse web application alone measured 3.061× and 3.095× stock by cycles. With the same layout, the hand-tuned server measured 2.969×. The difference for the whole suite was only 0.23%, too small to establish superiority. These builds used the same non-PIE research configuration as the initial comparison.

[Separate HTTP replay](samples/catalog-http.jsonl) matched response digests across 201,600 requests excluding warmup. An additional 1,523 query combinations matched full response bodies for both compact builds against stock, including unusual filters and pagination boundaries. Across [32 launches per variant](samples/catalog-cost.json), the median time to the first health response increased from 6.63 to 7.16 ms for Zuse. Median resident memory rose from 15,714 to 17,762 KiB.

### Latency check

The compact layout regressed on the slowest requests. A separate [loopback replay](samples/catalog-tails.json) used four seeds per mix and 4,096 measured requests per seed and server. Every response digest matched. These are medians of per-seed latency percentiles in microseconds for one request in flight.

| Mix | Tuned Rust p50 / p99 without index | Zuse p50 / p99 with index |
|:--|--:|--:|
| 85% listings | 344 / 1,700 | 212 / 2,499 |
| 60% reports | 320 / 1,268 | 139 / 2,458 |
| 80% compute | 356 / 1,221 | 274 / 2,492 |

The hand-tuned server with the same index also showed higher p99. Grouping by category can change access order for broad listings. Keep the layout on hold for latency-sensitive services.
