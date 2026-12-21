# Data structures and numerical kernels

This review grouped 148 EAT job records across eight topics and inspected selected implementation sites from the pinned release archives. A reviewed benchmark can favor an existing Rust control. The preliminary comparisons below describe those screens and require isolated confirmation. They are not new Zuse measurements. File paths refer to the published source of the specified crate version. The ideas below are design notes. No dependency source was copied.

## Key aggregation

- hashbrown 0.17.2 (`src/map.rs:1242`) and hashish 0.0.1 (`src/map.rs:1251`), both MIT OR Apache-2.0, compute a hash from a borrowed key and look up an equivalent entry. hashish gained 1.11–1.21× against borrowed Rust probes with 128–4,096 distinct strings. axhash-map 1.0.0 (MIT, `src/lib.rs:5–9`) aliases hashbrown with a different builder. It reached 1.251–1.542× against hashbrown with RandomState for repeated keys but fell to 0.911× on one unique-key run. Retain caller-selected hashers and isolate allocation and hashing effects. Never silently change the hash policy.
- inturn 0.2.1 (MIT OR Apache-2.0, `src/interner/unsync/bytes.rs:117`) reuses a hash during mutable lookup and stores new bytes in an arena. It beat the packed dictionary by 1.210–1.220× on 8,192 distinct keys. For a Zuse candidate, store each key once and use compact IDs for repeated operations. Charge reverse lookup and arena construction. ustr 1.1.0 (BSD-2-Clause-Patent, `src/lib.rs:236`) uses a global sharded cache. Its warm results exclude costs that matter on fresh, all-unique data.
- ringmap 0.2.9 (MIT OR Apache-2.0, `src/inner.rs:760`) stores offset indices for FIFO eviction. linked-hash-table 0.1.3 (MIT, `src/map.rs:812`) moves a located node for LRU. FIFO and LRU differ on hits. Preserve eviction order, including ties, rather than switching between them for speed.

## Bitsets

- geiserx_ts_bitset 0.68.0 (`src/rank.rs:43`) and ts_bitset 0.7.1 (`src/rank.rs:42`), both BSD-3-Clause, AND four words with an inclusive mask and count bits. A precomputed mask won by 1.55–1.70× versus building prefix counts for one query per row. At 32 queries per row the prefixes won by 1.14× including construction. Test a direct masked count for single requests and a reusable per-word prefix table for repeated queries. Include positions 0, 63, 64 and 255.
- sparsemap 5.11.0 (MIT, `src/lib.rs:373`) scans runs and dense chunks for rank. An indexed word bitmap won by 18.41–21.62× on aligned runs and 88.44–101.68× after a shift. Construction and space were excluded. Compare the indexed bitmap with direct prefix lookup and charge updates before selecting a representation.
- fixedbitset 0.5.9 (MIT OR Apache-2.0, `src/lib.rs:1005`) tests disjointness by short-circuiting SIMD block pairs. A safe eight-word OR reduction of intersections improved two mixed traces but lost on other distributions. Compare overlap near the first word and entirely disjoint data separately.

## Percentiles

- quantile-sketch 0.1.0 (MIT OR Apache-2.0, `src/lib.rs:282,325`) initializes blocks lazily, increments atomic counters and chooses the nearer rank endpoint. base2histogram 0.2.4 (Apache-2.0, `src/histogram/histogram.rs:153`) maps into logarithmic buckets. Use exact dense counters only for known bounded samples. Preserve concurrency, approximate error bounds and merge semantics where required.
- sliding-quantile 0.1.0 (MIT OR Apache-2.0, `src/lib_actual/mod.rs:213,249`) tracks expiring slots and heap positions. A two-level descending histogram won 1.44–2.07× on ten-bit bursty and uniform rolling p95, but the heap won by over 5× on zeros. For frozen digests, tdigests 1.0.1 (MIT, `src/lib.rs:338`) accumulates centroid weights per request. Cache weights only with invalidation on mutation. Preserve interpolation.

## Stable pagination

- adqselect 0.1.5 (MIT, `src/lib.rs:345`) specializes extrema before adaptive partitioning. Its narrow win on long locally sorted blocks reversed on short blocks and deep offsets. kth 0.1.2 (MIT OR Apache-2.0, `src/select.rs:10`, `src/fr.rs:6`) dispatches by range and rank, including sampled selection. Packing score and original index won 1.168–1.195× over Rust two-boundary selection for width 50 on highly tied byte scores. Uniform width 1,024 lost. Never truncate either packed field.
- itertools 0.16.0 (MIT OR Apache-2.0, `src/k_smallest.rs:59`) offers relaxed top-k selection. The root package uses a different itertools version. more-itertools 0.1.6 (MIT, `src/utils.rs:81`) sorts all indices. For known sorted runs test merging from the nearer end, preserving original indices for ties. Validate sortedness or require that contract explicitly.

## Lines

- bstr 1.14.0 (MIT OR Apache-2.0, `src/io.rs:139,240,289`) visits borrowed records and trims endings in the line layer. linereader 0.4.0 (MIT, `src/lib.rs:172`) tracks complete spans and locates delimiters with memchr. Reuse the existing bounded reader, borrow complete slices and grow scratch only for split records. Check CRLF across refills, maximum lengths and terminal empty records.
- ripline 0.1.0 (Unlicense OR MIT, `src/lines.rs:44,88`) advances a range over the same source. Its apparent 26–27× long-line win versus split_inclusive disappeared against memchr 2.8.4 (0.997–0.999×). buffered-reader 1.5.0 (LGPL-2.0-or-later, `src/lib.rs:723`) grows requested spans during delimiter search. byte_lines 0.1.1 (AGPL-3.0-only, `src/lib.rs:20`) constructs owned records per call. These are distinct contracts. No code from either was transferred.

## Async and allocation

- async-channel 2.5.0 (`src/lib.rs:230,637`) and tachyonix 0.3.1 (`src/lib.rs:94,277`), both MIT OR Apache-2.0, combine queue operations with wakeups. A local bounded deque won against tachyonix but cannot suspend producers. gil 0.9.0 (MIT, `src/spsc/sender.rs:75`) refreshes its head on apparent fullness. kanal 0.1.1 (MIT, `src/lib.rs:641`) drains into spare vector capacity under one acquisition. Whole-burst drains beat individual awaits inside Kanal by 1.386–1.489×. Keep individual operations for partial consumption, cancellation or fairness requirements.
- orx-concurrent-queue 2.0.0 (`src/queue.rs:400`), ps-st3 0.6.4 (`src/fifo.rs:570`) and youpipe-st3 0.11.0 (`src/lifo.rs:677`), all MIT OR Apache-2.0, illustrate index reservation and bounded transfers. Batch steals can reduce coordination per item. Uncontended tests cannot justify replacing a concurrent scheduler. Validate contention, starvation, close and wakeup behavior.
- mimalloc 0.1.52 (MIT, `src/lib.rs:50–55`) forwards aligned and zeroed allocation requests to the native allocator. Its 1.92–1.96× gain versus System for fresh queued responses excludes buffer reuse. Compare bounded reuse first, charge retained capacity and rotation, and keep global allocator changes explicit.

## Matrix operations

- rten-gemm 0.28.0 (MIT OR Apache-2.0, `src/lib.rs:943,989,1035,1108`) separates vector cases, reuses packing storage and packs operand panels for a kernel. It gained 2.84–3.00× over a local tiled f32 kernel on 31×257×131 but reached just 0.162–0.194× on 4×4×16. Investigate reusable packing only above a measured size threshold. Compare against optimized BLAS. The current square f64 API is a different workload.
- tropical-gemm 0.4.0 (MIT, `src/api.rs:219`) accepts reusable workspace for semiring operations. Its min-plus result cannot transfer to ordinary multiplication. oxicuda-blas 0.5.5 (Apache-2.0, `src/gemm/strassen.rs:62`) uses a default cutoff of 64. The local 4×8 f64 kernel won dense cases but lost on an identity matrix. Check sparsity and rounding independently.

## Additional findings from the coverage check

The 148 job records comprise 118 marked reviewed, four measured and 26 screened. Some screens ended before timing. The notes below cover selected omissions from the first pass. The reported ratios come from archived shared-machine trials. None establish a general replacement.

### Read-only pages and repeated ranks

- phylacter 0.5.0 (MIT, `src/topk_heap.rs:48–67`) keeps the worst retained item at the heap root. A better item replaces it in one operation. With the original row index breaking ties, its heap delivered **1.473–2.046×** versus Rust window selection for the first 50 of 50,000 keys. At offset 500 it fell to **0.538–0.869×**. Use the total number of retained rows, including skipped rows, when deciding whether a heap is economical.
- histogram 1.6.5 (MIT OR Apache-2.0, `src/standard.rs:407–449`) fills caller-provided output and advances one cumulative scan to successive rank targets. With exact buckets for 0–4095, p50/p95/p99 reached **1.102–1.189×** versus direct counting on bursty data and **0.844–0.860×** on uniform data. For a small known set of sorted ranks, test a single forward walk through the counts.
- zw-fast-quantile 1.0.1 (Apache-2.0, `src/lib.rs:241–252`) invalidates its summary cache on insertion and buffers rank records. In the exact p99.9 test a local control needed only the largest 17 values for all prefixes up to 16,391 samples. The harness used zero-based ascending index `floor(999 × n / 1000)`, equivalent to descending rank `ceil(n / 1000)` counting duplicates from one. This differs from the usual nearest-rank convention at multiples of 1,000. Ascending input favored Rust sorting by 4.68–4.69×. A longer stream or a lower percentile can require more storage.

### Key and bit layouts

- halfbrown 0.4.0 (Apache-2.0 OR MIT, `src/vecmap.rs:257–268`) scans borrowed keys until a match. At 31 distinct keys, moving the frequent key from first to last changed its speed relative to Rust HashMap from **1.885–1.922×** to **0.454–0.457×**. A plain vector won every configuration. small-map 0.2.0 (MIT OR Apache-2.0, `src/lib.rs:332–339`) chooses heap storage when requested capacity exceeds the inline limit. Every measured small-map case used the heap, so its repeated-key wins provide no evidence for inline storage.
- metrohash 1.0.7 (MIT, `src/lib.rs:25–28`, `src/metrohash64.rs:45–58`) selects a 64-bit hasher that buffers partial 32-byte blocks. Its preliminary borrowed-key result of 1.030–1.172× versus Rust RandomState changed the hasher policy. Retain the existing policy by default. This screen omitted hashbrown and zmap.
- compact_bitset 0.1.3 (MIT OR Apache-2.0, `src/bitref.rs:29–34`) reads one flag by shifting and masking. Packing 16 flags per row reached **1.409–1.416×** versus a boolean array across 65,536 rows, falling to parity at 256 rows. Plain `u16` access already provides this layout. bitgrid 0.1.0 (MIT, `src/lib.rs:430–442`) skips empty words and removes one low set bit per iteration. Padding rows to word boundaries sped up clustered enumeration by 1.82–1.94× at 24.5% additional storage. The compact grid won on scattered points.

### Channels, records and generated code

- lite-sync 0.3.0 (MIT OR Apache-2.0, `src/notify.rs:82–89`) coalesces notifications and wakes only a registered waiter. Bursts of 1–16 sends narrowly beat a mutex control, while single sends lost. Coalescing requires that multiple early sends may count as one notification. oneshot 0.2.1 (MIT OR Apache-2.0, `src/sender.rs:77–92`) consumes the sender to publish once. Its 6.379–6.737× versus a fresh capacity-one channel lost to a dedicated atomic slot on one mix. Async support was disabled.
- magnetic 2.5.2 (MIT, `src/spsc.rs:102–112`) checks receiver liveness and queue capacity on push. rtrb 0.4.1 (MIT OR Apache-2.0, `src/chunks.rs:307–316`) reserves a slice, copies across up to two spans and commits once. On 512-byte frames the rtrb whole-block path beat slices at burst 31 and lost at burst one. Both studies used a single thread. Compare local deques first when no thread handoff is required.
- rs-json 0.6.1 (MIT OR Apache-2.0, `src/ndjson.rs:14–22`) locates newlines with memchr, strips a final carriage return and skips whitespace-only records. Its 1.12–2.51× over Rust `skip_until` applies only to filtered records. A lossless reader must preserve empty lines and distinguish a bare terminal CR from CRLF.
- nano-gemm-codegen 0.2.1 (MIT, `src/lib.rs:442,536,622,754`) builds fresh Rust source strings per scalar type. A batch-local cache reached **2.40–2.46×** over regenerating six AArch64 requests totaling 12.29 MB with matched output ownership. Cache only repeated identical generation requests. This measures source generation and says nothing about matrix throughput.
