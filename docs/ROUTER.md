# Crate Map

[Latest performance review](samples/selected-six-7229113/) · Includes rebuilds, saved-binary replays and regressions. Replay denotes a fresh measurement of a saved binary. Each row describes a particular benchmark.

[Route by workload](ROUTING.md) · [Local routing trials](samples/routing/) · [Source inventory](samples/phase-three/sources.csv)

The catalog contains 51 comparisons. Four include 92 measured profiles. In 32 profiles the candidate passed all six runs. In the other 60 start with the controls. Always confirm the target project separately.

Start with the operation you measured. Each row suggests the first comparison to run on your data. Follow the workload link for the tested versions, controls and limitations. A crate name in a lockfile is only a clue. Check the active features, target and hot path.

| Workload | Crates to match | Try first | Evidence | Check before switching |
|:--|:--|:--|:--|:--|
| [Build · Release profile for parsing](../zbuild/) | — | ThinLTO trial | 1.225× vs Cargo release defaults on nom_parse | Measure clean build time and binary size. Keep portable CPU settings. |
| [Memory · Repeated numbered records](samples/record-reuse/) | — | zsystem RecordBuffers and increment | 3.354–3.371× vs fresh strings, format! and owned key lookups on Apple Silicon | Check separators, Unicode expansion, count overflow, mostly unique keys and retained capacity. |
| [Memory · Reuse response buffers](CHOICES.md#memory-allocation) | — | Reuse existing buffers | 3.12× with Rust System vs fresh allocation in the response buffer study | Bound retained capacity and check peak memory during bursts. |
| [Memory · Level 1 DEFLATE streams](../zminiz/) | miniz_oxide | zminiz experimental patch | 38.5% less resident memory per stream after reset vs miniz_oxide 7600725 | Memory metric only. Check level changes and reset behavior. |
| [Spatial · Morton encoding](../zray/) | — | zray lookup table | 0.978× default, 1.025× native vs shifts and masks | Keep shifts and masks unless the table wins with deployment flags. Include index construction. |
| [I/O · Warm lines, 64 KiB buffer](samples/router/#byte-lines) | bstr, linereader, zuse-byte-lines | zio | Preliminary 1.065× vs bstr, 1.421× vs linereader and 1.992× vs read_until | All lines fit. Excludes disk and network. |
| [I/O · Registry lines, 128-byte buffer](COVERAGE.md) | bstr, zuse-byte-lines | zio | 1.12 ms vs bstr 1.51 ms | Test long lines and interrupted reads. |
| [I/O · Registry lines, 7-byte buffer](COVERAGE.md) | bstr, zuse-byte-lines | bstr | 6.59 ms vs zio 8.36 ms | Verify line limits and recovery after a stall. |
| [I/O · Fragmented messages](CHOICES.md#fragmented-network-reads) | bytes | BytesMut with 4 KiB | Replay 2.91–3.14× vs empty on 1–57 byte fragments | Keep existing 8 KiB buffers if memory permits. |
| [JSON · Typed text records](TYPED-JSON.md) | serde_json, simd-json | zjson-parse | 1.333–1.339× vs serde_json on 100 issues | Check error types, options and text length. |
| [JSON · Integer arrays](TYPED-JSON.md#integer-arrays) | serde_json | serde_json | zjson-parse reached 0.984–0.986× stock in the larger program | Repeat in the full binary. |
| [JSON · Borrowed dynamic reads](../zjson/) | serde_json, simd-json | simd-json | 2.68–2.69× vs stock on nine documents | Requires mutable input and borrowed lifetimes. Include copy costs. |
| [JSON · Owned dynamic paths](../zjson/) | serde_json, simd-json | zjson | 1.500–1.514× vs serde_json on nine documents | Test path reuse. Prepared paths can win. |
| [Sorting · Full stable u32 key sort](COVERAGE.md) | voracious_radix_sort | voracious_radix_sort | 192 µs vs Zuse 434 and Rust 459 for 24,576 records | Include cloning, ties and scratch space. |
| [Sorting · First 50 of 50,000 u64 keys](samples/router/pages/) | itertools, zuse | itertools k_smallest_relaxed | 1.87–2.21× vs zsort across two seeds and two key distributions | Break ties with the original index. Test deeper offsets. |
| [Sorting · Offset 45,000 of 50,000](samples/router/pages/) | itertools, zuse | Rust two-boundary selection or zsort | zsort beat reverse-tail itertools by 2.42–2.52× for 50 keys | Rust selection remained competitive. Test both. |
| [Sorting · Small stable page](../zsort/) | zuse | zsort | 6.22–6.23× vs sort_by_key on Apple Silicon on random keys | Test duplicate keys and deep offsets. |
| [Statistics · Three latency percentiles](COVERAGE.md) | zuse | Rust selection | 57.8 µs vs zstats 58.0 on one trace. On two 16,384-sample traces zstats reached 1.119–1.144× vs median-first selection | Repeat on other sizes and distributions. |
| [Statistics · 128 narrow integer ranks](../zstats/) | zuse | zstats counting | 13.45–13.77× on Apple Silicon vs sort_unstable on a copy | Check span, requested ranks and memory. |
| [Text · Any of four fixed literals](samples/router/multi/) | memchr, aho-corasick | Reuse a list of Finders | 2.53–2.62× vs default Aho-Corasick on 7,162 lines | Boolean match only. Put likely hits first. |
| [Text · Any of 16 fixed literals](samples/router/multi/) | memchr, aho-corasick | Compare Aho-Corasick with Finders | Reused Aho-Corasick reached 1.08–1.34× vs a Finder list | With setup included, original order reached only 0.95–0.97×. |
| [Text · One literal across 2,048 lines](samples/router/search/) | memchr | memmem::Finder per batch | 4.38–8.23× vs str::find on warm lines from four files | Count setup. Some lines repeat. Per-row memmem::find lost on two files. |
| [Text · Boolean UTF-8 checks on short path fields](samples/router/valid/) | smoothutf8, simdutf8 | smoothutf8 verify | 2.50–3.41× vs simdutf8 compat on path and filename bytes | Only 0.49–0.51× on 64-byte multilingual text. Skip validation for existing Rust strings. |
| [Text · UTF-8 validation on warm files](samples/router/utf8/) | simdutf8 | simdutf8 compat | 3.21–4.62× vs str::from_utf8 on three files of 6–60 KB | Check error types and actual invalid input frequency. |
| [Text · 32-byte UTF-8 validation](samples/router/utf8/) | simdutf8 | Rust str::from_utf8 | compat reached 0.857–0.971× Rust | Rust also won when the first byte of a 64 KiB buffer was invalid. |
| [Text · Decimal samples into a reused String](samples/router/numbers/) | itoa, lexical-write-integer | itoa | 2.48–2.70× vs write! and 1.57–1.63× vs lexical-write-integer on 14,194 elapsed times | Includes checked UTF-8 for lexical. Check a byte sink separately. |
| [Text · Append u32 to String](COVERAGE.md) | itoa | itoa | 201 µs vs Zuse 378 µs | Check destination reuse. |
| [Text · Repeated string keys](samples/router/#string-keys) | hashbrown, str-aggregate | hashbrown entry_ref | Preliminary 1.196–1.246× vs zmap on 128 or 4,096 distinct keys | Check map type and count unique keys. |
| [Text · Count registry keys](COVERAGE.md) | hashbrown, str-aggregate | Rust borrowed probe | 428 µs vs zmap 447 µs | Measure unique keys and use the same hasher. |
| [Text · Identifier case](../ztext/) | heck | ztext | Replay 3.227× vs heck on Python identifiers | Check Unicode and acronym splits. |
| [Parsing · Valid JSON or TOML grammars](../zpeg/) | pest | zpeg | Replay 1.38–1.42× JSON and 1.266–1.269× TOML vs pest | Check diagnostics on invalid inputs. |
| [Paths · All matching IDs for 32 patterns](samples/router/globs/) | glob, globset | globset | 24.35–30.91× vs glob and 6.78–8.23× vs zglob in separate tests | Only precompiled compatible patterns. Check Unicode wildcards and braces. |
| [Paths · One .rs suffix rule](samples/router/literals/) | glob, globset, fast-glob | Rust ends_with | 2.40–2.90× vs zglob and 14.67–15.56× vs globset in separate runs | Fixed case-sensitive suffix only. Wildcards must span separators. |
| [Paths · Single fixed substring](samples/router/literals/) | glob, globset, fast-glob | Rust contains | 13.50–18.28× vs zglob for the literal src/ anywhere in a path | Only when both stars can cross separators. No general glob syntax. |
| [Paths · Match existing paths](../zglob/) | glob | zglob | Replay 4.55–4.60× vs glob on mixed patterns | Excludes directory traversal. Test terminal stars. |
| [Inference · MiniLM on CPU](../zembed/) | tokenizers | zembed | Replay 1.371× short prose and 1.483× paragraphs vs TEI | Check varied lengths and numerical agreement. |
| [Web · Ordered pages and ranks](../zweb/) | axum | zweb | 1.525× vs full sorting across three handler changes in a saved-binary replay | Check filter selectivity and pagination depth. |
| [Async · CPU work on a Tokio loop](../zasync/) | tokio | bounded worker | p99 fell from 14.07 to 1.26 ms on eight streams in a saved-binary replay. Throughput fell 1.63% | Monitor throughput and cancellation. |
| [Text · Normalize Unicode](../zunicode/) | unicode-normalization | zunicode | 2.478× NFC and 2.546× NFKC vs unicode-normalization | Match normalization form and Unicode version. |
| [Text · Warm WordPiece IDs](../ztoken/) | tokenizers | ztoken experiment | Full-stack replay 3.609× BERT, 2.892× MiniLM vs tokenizers 1.0.0 | Check model and language. Keep upstream for offsets. |
| [Memory · 24 queued responses](CHOICES.md#memory-allocation) | mimalloc | mimalloc | Replay 8.03 ms vs System 30.02 ms on a warm Linux test | Check peak RSS and get approval for global allocator changes. |
| [Encoding · Padded Base64](samples/router/base64/) | base64, base64-simd | base64-simd | 2.92–2.99× vs base64 0.23.1 on 1, 4 and 64 KiB inputs | Standard alphabet and reused output slices. Check actual sizes. |
| [Decoding · Padded Base64](samples/router/base64/) | base64, base64-simd | base64-simd | 2.27–2.31× vs base64 0.23.1 for 1, 4 and 64 KiB outputs | Verify errors, capacity and padding rules. Streaming was untested. |
| [Image · JPEG to owned RGBA8](samples/router/jpeg/) | image, zune-jpeg | zune-jpeg 0.5.17 with direct RGBA output | 1.21–1.24× vs image 0.25.10 on synthetic 256–257 × 193 tiles | Both use the same decoder. Grain reached 1.02–1.03×. Test real photos and color conversion. |
| [Compression · Warm raw LZ4 blocks](samples/router/lz4/) | lz4_flex | lz4_flex 0.11.7 block::decompress_into | 1.62–4.55× vs forward-copy Rust and 1.98–5.44× vs bulk-copy Rust on 128-byte and 4 KiB chunks | Valid blocks and reused output only. Both controls were local. Compare another released decoder. |
| [Compression · Canonical Huffman](../zhuff/) | bitstream-io | zhuff | 8.23–10.03× vs bitstream-io on six slices | Require identical framing. Keep Zstandard HUF for Zstandard. |
| [Sorting · Clustered byte rows](samples/phase-three/sort/) | voracious_radix_sort, blazing-radix | Compare append_sorted_bytes on repeated runs | 3.30–3.48× vs voracious_radix_sort for 83 bytes in runs of 11 | Keep a control for tiny, random and broken runs. |
| [Text · Short ASCII validation](samples/phase-three/utf8/) | smoothutf8, simdutf8 | Compare verify_field for boolean checks | 1.89–2.01× vs smoothutf8 on variable 8–32 byte ASCII | Multilingual fields lost. Preserve error offsets if needed. |
| [Text · Decimal lines with LF](samples/phase-three/decimal/) | itoap, itoa, lexical-write-integer | Compare append_u32_lines with itoap | 1.249–1.258× on small round IDs vs itoap | Full-width values lost. Require unsigned decimal with LF. |
| [Text · Reusable boolean dictionary](samples/phase-three/search/) | aho-corasick, daachorse, memchr | Compare AdaptiveSet on repeated queries | 1.18–1.20× vs daachorse on 16-pattern traces | Prebuilt sets only. Keep packed search for small sets. |
| [Statistics · Percentiles and top rows together](samples/phase-two/#dashboard) | zuse | Compare percentiles_with_top with tuned selection | 1.117–1.118× for a dashboard with 24,576 rows and 64 recurring keys vs tuned Rust | The full dashboard includes parsing and aggregation. Keep tuned Rust for wide values. |

The [Base64](samples/router/base64/), [short-field](samples/router/valid/), [decimal](samples/router/numbers/), [multi-literal](samples/router/multi/), [fixed path](samples/router/literals/), [search](samples/router/search/), [UTF-8](samples/router/utf8/), [page](samples/router/pages/) and [pattern](samples/router/globs/) comparisons are preliminary ARM64 Mac measurements. Ratios describe individual operations. Test on the deployment CPU before choosing.

The [phase two comparison](samples/phase-two/) includes the combined percentile and top-row API, fixed and runtime patterns, and JPEG decoding with explicit limits. Its controls include hand-tuned Rust and standard string methods.

## Search locally

Agents with GitHub access can read the [JSON catalog](../optimizations.json) without installing anything. It includes implementation steps and correctness checks for every row above. Group by `operation` to compare alternatives. A dash means the recipe has no dependency name filter.

From a Zuse checkout with Python 3.11 or later, run any of these commands. The script reads local files only. A lockfile includes optional and transitive packages and misses opportunities in standard library code. Search by workload too.

```sh
python3 scripts/router.py --project /path/to/project --json
python3 scripts/router.py --profiles
python3 scripts/router.py --route decimal/full --json
python3 scripts/router.py --area algorithms --query pagination --json
python3 scripts/router.py --lock /path/to/Cargo.lock
python3 scripts/router.py --query json --json
python3 scripts/router.py --html > crate-map.html
```

The project scan returns candidate locations and versions from the root lockfile when present. It reads Rust files locally and skips symlinks, hidden paths, target, vendor and node_modules. It looks for literal text. Strings and comments can cause false positives, and aliases, generated code and wrappers can hide relevant operations. It cannot determine which code runs or costs time. Confirm each hint with a profile.

## How agents extend the map

When changing a comparison, update this table and the matching entry in [recipes.py](../scripts/recipes.py). Regenerate the root catalog with `python3 scripts/router.py --catalog > optimizations.json` and run `python3 scripts/audit.py` from the checkout.

1. Profile the application. Scout alternatives in the [registry](https://crates.io/) and check current upstream implementations. Prioritize costly operations and compatible alternatives that could change the decision.
2. Compare the deployed code, idiomatic Rust, optimized released crates and relevant Zuse variants. Match output, ownership, validation, resource limits, CPU features and setup costs. Reject mismatches before timing.
3. Rotate run order and repeat on reserved data in a separate build. Record raw timings, versions, memory, failures and counterexamples. Split a workload when the winner changes. Keep the current code for ties or uncertainty.
4. Have another agent reproduce the result before adoption. Link evidence for each measured comparison and retain untested competitors separately. Follow the [release criteria](../OPTIMIZE.md#release-criteria).

### Finding contenders

The research team searches names, descriptions, categories and keywords from the [crates.io data export](https://crates.io/data-access). Its first full snapshot covered 418,128 crates. Search relevance, adoption and optimization terms help choose candidates for testing. The map includes only measured comparisons. The local router uses this table and needs no registry database.

Search crates.io by operation and API, then inspect the crate documentation and source. For example, this round used `cargo search --limit 8` with each of `glob matching`, `utf8 validation`, `substring search` and `top k smallest`. Results can change. Search position and authors’ performance claims are leads only. Check whether each candidate can match the required outputs before adding it to a benchmark.

### Next comparisons

These are research candidates. No performance ranking is implied.

- [hashbrown entry_ref](https://docs.rs/hashbrown/latest/hashbrown/struct.HashMap.html#method.entry_ref) on real books against an optimized borrowed probe.
- [linereader](https://docs.rs/linereader/latest/linereader/) on long lines. Reassemble split lines before comparing.
- [sonic-rs](https://docs.rs/sonic-rs/latest/sonic_rs/fn.from_slice.html) for typed records and integer arrays.
- More path sets with separator-sensitive patterns. [fast-glob differed on 445 of 491 paths](samples/router/literals/) under the original 32-rule defaults.
- [stringzilla](https://docs.rs/stringzilla/) against reused Finder on near misses and real records.
- [simdutf](https://docs.rs/simdutf/) on malformed and mixed-language text, with comparable error reporting.
- [tpt-simd-sort](https://docs.rs/tpt-simd-sort/) if stable original indices can be returned with all preparation costs included.
- [icu_normalizer](https://docs.rs/icu_normalizer/latest/icu_normalizer/) for matching Unicode versions and output ownership.
