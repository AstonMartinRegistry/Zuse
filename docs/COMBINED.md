# Six Rust workloads with Zuse

The [numeric selector study](#hybrid-scans-and-numeric-pages) reached 1.570–1.5845× by cycles. The original study below measured how much the first integration added to build tuning.

## Initial integration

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

## Hybrid scans and numeric pages

A store needs both fast category pages and responsive searches across its full catalog. Grouped access helped category queries but slowed some broad searches. The revised server scans records in their original order when a request does not specify a category. It keeps the compact groups for category queries, reports and computation. Rows arrive in ascending ID order, so the listing can skip sorting by ID. This assumes an immutable catalog with consistent IDs and ordering.

For at least 8,192 matches ordered by price, rating or stock, the numeric variant creates a column of integer keys and uses [stable page selection](../zsort/numpage.rs). Descending order inverts the keys while keeping ties in ascending ID order. Smaller results and names retain the in-place comparison path. This threshold is an experimental choice.

| Workload | Hybrid scans | Hybrid with numeric selection | Original hand tuning in repeat | Numeric repeat |
|:--|--:|--:|--:|--:|
| Allocation | 1.536× | 1.536× | 1.554× | 1.538× |
| Ray queries | 1.176× | 1.177× | 1.172× | 1.175× |
| Classic Rust | 1.479× | 1.460× | 1.507× | 1.494× |
| Generics | 1.157× | 1.156× | 1.155× | 1.155× |
| Huffman | 1.110× | 1.111× | 1.111× | 1.112× |
| HTTP application | 3.821× | 4.422× | 2.573× | 4.562× |
| **Six programs, cycles** | **1.536×** | **1.570×** | **1.444×** | **1.5845×** |
| **Six programs, wall time** | **1.440×** | **1.460×** | **1.362×** | **1.474×** |

The [first comparison](samples/hyb.json) isolates the numeric change. The [repeat](samples/num.json) compares with the original hand-tuned Rust application using released dependencies. Each program row uses stock cycles divided by candidate cycles. Both runs use 12 measured rounds per arm, with three workers measuring two programs each. Both new builds passed the original tests and checksums, with the same research-only build settings and separately trained executables. The repeat reuses the numeric binary. Source changes make these application experiments. The five other workloads showed little change between tuned versions.

**What the selector added.** With the same layout, the web workload used 13.6% fewer cycles, equivalent to 15.7% more throughput per cycle. The suite gained 2.2%. A separate [100,800-request replay](samples/numeric-http.jsonl) matched digests. The numeric version achieved 1.140× and 1.169× hybrid throughput on the mixed workload with one and four requests in flight. On listings only it reached 1.172× and 1.156×. It won all six pairs at each setting. A further 1,523 boundary cases matched stock response bodies. The selector passed 120,000 generated stable-order checks on Linux, including duplicate keys, huge offsets and size thresholds.

### Check the slowest requests

[Four fresh seeds per request mix](samples/numeric-tails.json) rotated server order and matched response digests across 196,608 measured requests. Entries are median p99 latency in microseconds. Compare columns within this run because server load and seeds vary across runs.

| Mix | Original hand tuning | Compact groups everywhere | Hybrid | Hybrid and numeric |
|:--|--:|--:|--:|--:|
| 85% listings | 1,813 | 3,132 | 1,777 | 1,789 |
| 60% reports | 1,477 | 3,537 | 1,382 | 1,367 |
| 80% compute | 1,359 | 4,428 | 1,415 | 1,249 |

The large p99 regression disappeared on these mixes. [Startup through the first health response](samples/numeric-cost.json) took a median 7.69 ms vs 7.14 ms for the original hand-tuned server over 32 launches. Median resident memory was 17,788 vs 15,736 KiB. Keep the experiment isolated. Extreme numeric outliers, mutable catalogs, different request mixes and deployment hardening still need application-specific checks. Run `python3 scripts/combined.py` to replay the reported ratios and validate matching digests.

### Large page offsets and narrow filters

[24 additional trials](samples/numeric-depth.json) measured 393,216 requests across four servers. Each workload used four seeds and included both initial pages and deep offsets. Response digests matched. Against the original hand-tuned Rust server, the median ratios of mean request time were 1.89× for price, 1.86× for stock and rating, 1.32× for general requests and 2.58× for category listings. Rare filters were close at 1.01×. Name searches fell to 0.955×. These comparisons include the effect of the data layout. Against hybrid scans alone, numeric selection reached 1.89× for prices and 1.76× for stock and rating.

### Position-independent executables with the numeric selector

The same six applications kept most of their measured gains with position-independent code. Both optimized builds used the grouped catalog, numeric selector and BOLT. Each table entry divides stock time or cycles by the corresponding optimized result, then takes the geometric mean across the six programs.

| Build | Cycles, first / repeat | Elapsed time, first / repeat |
|:--|--:|--:|
| Static relocation | 1.572× / 1.570× | 1.449× / 1.464× |
| Position-independent | 1.566× / 1.561× | 1.440× / 1.452× |

All six position-independent executables had ELF type DYN and BOLT-rewritten code. Tests and baseline checksums passed. Each [first run](samples/selector-pie-0.json) and [repeat](samples/selector-pie-1.json) used 12 rotating rounds after warmup. The machine was busier during the repeat. Compare the two builds within each run. The results support retaining position-independent code on this machine. They do not establish portability or production readiness.
