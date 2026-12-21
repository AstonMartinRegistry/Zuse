# Crate Map

Start with the operation you measured. Each row suggests the first comparison to run on your data. Follow the workload link for the tested versions, controls and limitations. A crate name in a lockfile is only a clue. Check the active features, target and hot path.

| Workload | Crates to match | Try first | Evidence | Check before switching |
|:--|:--|:--|:--|:--|
| [I/O · Warm lines, 64 KiB buffer](samples/router/#byte-lines) | bstr, linereader, zuse-byte-lines | zio | Preliminary 1.065× vs bstr, 1.421× vs linereader and 1.992× vs read_until | All lines fit. Excludes disk and network. |
| [I/O · Registry lines, 128-byte buffer](COVERAGE.md) | bstr, zuse-byte-lines | zio | 1.12 ms vs bstr 1.51 ms | Test long lines and interrupted reads. |
| [I/O · Registry lines, 7-byte buffer](COVERAGE.md) | bstr, zuse-byte-lines | bstr | 6.59 ms vs zio 8.36 ms | Verify line limits and recovery after a stall. |
| [I/O · Fragmented messages](CHOICES.md#fragmented-network-reads) | bytes | BytesMut with 4 KiB | 2.91–3.15× vs empty on 1–57 byte fragments | Keep existing 8 KiB buffers if memory permits. |
| [JSON · Typed text records](TYPED-JSON.md) | serde_json, simd-json | zjson-parse | 1.321–1.323× vs serde_json on 100 issues | Check error types, options and text length. |
| [JSON · Integer arrays](TYPED-JSON.md#integer-arrays) | serde_json | serde_json | zjson-parse reached 0.984–0.986× stock in the larger program | Repeat in the full binary. |
| [JSON · Borrowed dynamic reads](../zjson/) | serde_json, simd-json | simd-json | 2.68–2.69× vs stock on nine documents | Requires mutable input and borrowed lifetimes. Include copy costs. |
| [JSON · Owned dynamic paths](../zjson/) | serde_json, simd-json | zjson | 1.50–1.53× vs serde_json on nine documents | Test path reuse. Prepared paths can win. |
| [Sorting · Full stable u32 key sort](COVERAGE.md) | voracious_radix_sort | voracious_radix_sort | 192 µs vs Zuse 434 and Rust 459 for 24,576 records | Include cloning, ties and scratch space. |
| [Sorting · Small stable page](../zsort/) | zuse | zsort | 5.84–5.90× vs sort_by_key on random keys | Test duplicate keys and deep offsets. |
| [Statistics · Three latency percentiles](COVERAGE.md) | zuse | Rust selection | 57.8 µs vs zstats 58.0 on one trace, effectively tied | Repeat on other sizes and distributions. |
| [Statistics · 128 narrow integer ranks](../zstats/) | zuse | zstats counting | 7.73–7.84× vs sort_unstable on a copy | Check span, requested ranks and memory. |
| [Text · Append u32 to String](COVERAGE.md) | itoa | itoa | 201 µs vs Zuse 378 µs | Check destination reuse. |
| [Text · Repeated string keys](samples/router/#string-keys) | hashbrown, str-aggregate | hashbrown entry_ref | Preliminary 1.196–1.246× vs zmap on 128 or 4,096 distinct keys | Check map type and count unique keys. |
| [Text · Count registry keys](COVERAGE.md) | hashbrown, str-aggregate | Rust borrowed probe | 428 µs vs zmap 447 µs | Measure unique keys and use the same hasher. |
| [Text · Identifier case](../ztext/) | heck | ztext | 3.22× vs heck on Python identifiers | Check Unicode and acronym splits. |
| [Parsing · Valid JSON or TOML grammars](../zpeg/) | pest | zpeg | 1.44–1.45× JSON and 1.27–1.28× TOML vs pest | Check diagnostics on invalid inputs. |
| [Paths · Match existing paths](../zglob/) | glob | zglob | 4.34× vs glob on mixed patterns | Excludes directory traversal. Test terminal stars. |
| [Inference · MiniLM on CPU](../zembed/) | tokenizers | zembed | 1.35× short prose and 1.49× paragraphs vs TEI | Check varied lengths and numerical agreement. |
| [Web · Ordered pages and ranks](../zweb/) | axum | zweb | 2.04× vs full sorting across three handler changes | Check filter selectivity and pagination depth. |
| [Async · CPU work on a Tokio loop](../zasync/) | tokio | bounded worker | p99 fell from 15.37 to 1.04 ms vs inline work on eight streams | Monitor throughput and cancellation. |
| [Text · Normalize Unicode](../zunicode/) | unicode-normalization | zunicode | 2.25× NFC and 2.31× NFKC vs unicode-normalization | Match normalization form and Unicode version. |
| [Text · Warm WordPiece IDs](../ztoken/) | tokenizers | ztoken experiment | 3.62–3.63× vs tokenizers 1.0.0 on BERT | Check model and language. Keep upstream for offsets. |
| [Memory · 24 queued responses](CHOICES.md#memory-allocation) | mimalloc | mimalloc | 10.06 ms vs System 35.43 ms on a warm Linux test | Check peak RSS and get approval for global allocator changes. |
| [Compression · Canonical Huffman](../zhuff/) | bitstream-io | zhuff | 8.04–9.93× vs bitstream-io on six slices | Require identical framing. Keep Zstandard HUF for Zstandard. |

## Search locally

From a Zuse checkout with Python 3.11 or later, run any of these commands. The script reads local files only. A lockfile includes optional and transitive packages and misses opportunities in standard library code. Search by workload too.

```sh
python3 scripts/router.py --lock /path/to/Cargo.lock
python3 scripts/router.py --query json --json
python3 scripts/router.py --html > crate-map.html
```

## How agents extend the map

1. Profile the application. Scout alternatives in the [registry](https://crates.io/) and check current upstream implementations. Prioritize costly operations and compatible alternatives that could change the decision.
2. Compare the deployed code, idiomatic Rust, optimized released crates and relevant Zuse variants. Match output, ownership, validation, resource limits, CPU features and setup costs. Reject mismatches before timing.
3. Rotate run order and repeat on reserved data in a separate build. Record raw timings, versions, memory, failures and counterexamples. Split a workload when the winner changes. Keep the current code for ties or uncertainty.
4. Have another agent reproduce the result before adoption. Link evidence for each measured comparison and retain untested competitors separately. Follow the [release criteria](../OPTIMIZE.md#release-criteria).

### Next comparisons

These are research candidates. No performance ranking is implied.

- [hashbrown entry_ref](https://docs.rs/hashbrown/latest/hashbrown/struct.HashMap.html#method.entry_ref) on real books against an optimized borrowed probe.
- [linereader](https://docs.rs/linereader/latest/linereader/) on long lines. Reassemble split lines before comparing.
- [sonic-rs](https://docs.rs/sonic-rs/latest/sonic_rs/fn.from_slice.html) for typed records and integer arrays.
- [globset](https://docs.rs/globset/latest/globset/) for precompiled patterns with identical path semantics.
- [itertools](https://docs.rs/itertools/latest/itertools/trait.Itertools.html#method.k_smallest_relaxed) for stable pages using the original index to break ties.
- [icu_normalizer](https://docs.rs/icu_normalizer/latest/icu_normalizer/) for matching Unicode versions and output ownership.
