# Crate Map

Browse all 51 workload comparisons. Expand a group and select a workload to see its evidence. The baseline names the alternative that was timed. The “Crates to match” column gives search hints.

**Find matches in your project** with Python 3.11+ from the Zuse checkout.

```sh
python3 scripts/router.py --project ../my-rust-project --summary
```

The scan reads local files. Confirm each hint with a profiler. Some results use previously compiled binaries. See the [benchmark guide](BASELINES.md) for origins, hardware and limits.

<details>
<summary>Build settings, memory, spatial queries and I/O · 9</summary>

| Workload | Crates to match | Try first | Origin | Baseline | Evidence | Check before switching |
|:--|:--|:--|:--|:--|:--|:--|
| [Build · Release profile for parsing](../zbuild/) | — | ThinLTO trial | Cargo | Cargo release defaults | 1.220× on nom_parse | Measure clean build time and binary size. Keep portable CPU settings. |
| [Memory · Repeated numbered records](samples/record-reuse/) | — | zsystem RecordBuffers and increment | Zuse | Rust format!, fresh strings and owned map entries | 3.354–3.371× vs fresh strings, format! and owned key lookups on Apple Silicon | Check separators, Unicode expansion, count overflow, mostly unique keys and retained capacity. |
| [Memory · Reuse response buffers](CHOICES.md#memory-allocation) | — | Reuse existing buffers | Rust | Fresh allocations with Rust System | 3.12× with Rust System vs fresh allocation in the response buffer study | Bound retained capacity and check peak memory during bursts. |
| [Memory · Level 1 DEFLATE streams](../zminiz/) | miniz_oxide | zminiz experimental patch | Zuse patch | miniz_oxide 7600725 (upstream commit) | 38.5% less resident memory per stream after reset vs miniz_oxide 7600725 | Memory metric only. Check level changes and reset behavior. |
| [Spatial · Morton encoding](../zray/) | — | Rust shifts and masks | Rust | Standard spread10 with shifts and masks | The archived Zuse table reached 0.978× default and 1.025× native relative to this baseline. | Include index construction and query time when testing on the deployment CPU. |
| [I/O · Warm lines, 64 KiB buffer](samples/router/matched-f5a22f8/#byte-lines) | bstr, linereader, zuse-byte-lines | zio | Zuse | bstr 1.14.0 and Rust BufRead::read_until | 1.98–2.03× vs read_until, 1.06× vs bstr on Apple Silicon | All lines fit. Excludes disk and network. |
| [I/O · Registry lines, 128-byte buffer](COVERAGE.md) | bstr, zuse-byte-lines | zio | Zuse | bstr 1.14.0 | 1.12 ms vs bstr 1.51 ms | Test long lines and interrupted reads. |
| [I/O · Registry lines, 7-byte buffer](COVERAGE.md) | bstr, zuse-byte-lines | bstr | Third-party | Rust BufRead with a seven-byte buffer | 6.59 ms vs 6.83 ms with a seven-byte buffer | Verify line limits and recovery after a stall. |
| [I/O · Fragmented messages](CHOICES.md#fragmented-network-reads) | bytes | BytesMut with 4 KiB | Third-party | Empty BytesMut in bytes 1.12.2 | 2.91–3.14× vs empty on 1–57 byte fragments | Keep existing 8 KiB buffers if memory permits. |

</details>

<details>
<summary>JSON parsing and field lookups · 4</summary>

| Workload | Crates to match | Try first | Origin | Baseline | Evidence | Check before switching |
|:--|:--|:--|:--|:--|:--|:--|
| [JSON · Typed text records](TYPED-JSON.md) | serde_json, simd-json | zjson-parse | Zuse patch | serde_json 1.0.157 | 1.333–1.339× vs serde_json on 100 issues | Check parser_action, resolved features, errors and application timings. |
| [JSON · Integer arrays](TYPED-JSON.md#integer-arrays) | serde_json | Keep serde_json | Third-party | serde_json 1.0.157 | Stock wins. The patched parser reached 0.984–0.986× stock in the larger program | Repeat in the full binary. |
| [JSON · Borrowed dynamic reads](../zjson/) | serde_json, simd-json | simd-json | Third-party | serde_json::Value and pointer | 2.68–2.69× on nine documents with borrowed data | Requires mutable input and borrowed lifetimes. Include copy costs. |
| [JSON · Owned dynamic paths](../zjson/) | serde_json, simd-json | zjson | Zuse | serde_json 1.0.157 pointer and pointer_mut | 1.500–1.514× vs serde_json on nine documents | Test path reuse. Prepared paths can win. |

</details>

<details>
<summary>Sorting, pagination and percentiles · 6</summary>

| Workload | Crates to match | Try first | Origin | Baseline | Evidence | Check before switching |
|:--|:--|:--|:--|:--|:--|:--|
| [Sorting · Full stable u32 key sort](COVERAGE.md) | voracious_radix_sort | voracious_radix_sort | Third-party | Rust sort_by_key | 192 µs vs 459 µs for 24,576 records | Include cloning, ties and scratch space. |
| [Sorting · First 50 of 50,000 u64 keys](samples/router/pages/) | itertools, zuse | itertools k_smallest_relaxed | Third-party | Rust select_nth_unstable and prefix sort | 1.78–2.02× across two seeds and two key distributions | Break ties with the original index. Test deeper offsets. |
| [Sorting · Offset 45,000 of 50,000](samples/router/pages/) | itertools, zuse | Rust two-boundary selection or zsort | Zuse + Rust | itertools 0.14.0 reverse-tail selection | zsort reached 2.42–2.52× for 50 keys. Rust two-boundary selection remained competitive. | Rust selection remained competitive. Test both. |
| [Sorting · Small stable page](../zsort/) | zuse | zsort | Zuse | Rust sort_by_key | 6.22–6.23× on Apple Silicon with random keys | Test duplicate keys and deep offsets. |
| [Statistics · Three latency percentiles](COVERAGE.md) | zuse | Compare Rust selection and zstats | Zuse + Rust | Rust select_nth_unstable, median first | zstats reached 1.119–1.144× on two 16,384-sample traces. A separate trace was effectively tied. | Repeat on other sizes and distributions. |
| [Statistics · 128 narrow integer ranks](../zstats/) | zuse | zstats counting | Zuse | Rust sort_unstable on a copy | 13.45–13.77× on Apple Silicon vs sort_unstable on a copy | Check span, requested ranks and memory. |

</details>

<details>
<summary>Search, UTF-8, formatting and string keys · 11</summary>

| Workload | Crates to match | Try first | Origin | Baseline | Evidence | Check before switching |
|:--|:--|:--|:--|:--|:--|:--|
| [Text · Any of four fixed literals](samples/router/multi/) | memchr, aho-corasick | Reuse a list of Finders | Third-party | aho-corasick 1.1.5 default search | 2.53–2.62× vs default Aho-Corasick on 7,162 lines | Boolean match only. Put likely hits first. |
| [Text · Any of 16 fixed literals](samples/router/multi/) | memchr, aho-corasick | Compare Aho-Corasick with Finders | Third-party | memchr 2.8.4 Finder list | Reused Aho-Corasick reached 1.08–1.34× vs a Finder list | With setup included, original order reached only 0.95–0.97×. |
| [Text · One literal across 2,048 lines](samples/router/search/) | memchr | memmem::Finder per batch | Third-party | Rust str::find | 4.38–8.23× vs str::find on warm lines from four files | Count setup. Some lines repeat. Per-row memmem::find lost on two files. |
| [Text · Boolean UTF-8 checks on short path fields](samples/router/valid/) | smoothutf8, simdutf8 | smoothutf8 verify | Third-party | simdutf8 0.1.5 compat | 2.50–3.41× vs simdutf8 compat on path and filename bytes | Only 0.49–0.51× on 64-byte multilingual text. Skip validation for existing Rust strings. |
| [Text · UTF-8 validation on warm files](samples/router/utf8/) | simdutf8 | simdutf8 compat | Third-party | Rust str::from_utf8 | 3.21–4.62× vs str::from_utf8 on three files of 6–60 KB | Check error types and actual invalid input frequency. |
| [Text · 32-byte UTF-8 validation](samples/router/utf8/) | simdutf8 | Keep Rust str::from_utf8 | Rust | Rust str::from_utf8 | simdutf8 compat reached 0.857–0.971× the Rust baseline | Rust also won when the first byte of a 64 KiB buffer was invalid. |
| [Text · Decimal samples into a reused String](samples/router/numbers/) | itoa, lexical-write-integer | itoa | Third-party | Rust write! and lexical-write-integer | 2.48–2.70× vs write! and 1.57–1.63× vs lexical-write-integer on 14,194 elapsed times | Includes checked UTF-8 for lexical. Check a byte sink separately. |
| [Text · Append u32 to String](COVERAGE.md) | itoa | itoa | Third-party | Rust write! | 201 µs vs 526 µs for u32 output | Check destination reuse. |
| [Text · Repeated string keys](samples/router/matched-f5a22f8/#repeated-keys) | hashbrown, str-aggregate | hashbrown entry_ref | Third-party | Rust HashMap::entry with owned keys | 2.42–3.10× on 128 or 4,096 distinct keys, 1.14–1.18× on unique keys | Compare borrowed get_mut first. It was competitive on repeated keys. |
| [Text · Count registry keys](COVERAGE.md) | hashbrown, str-aggregate | Rust borrowed probe | Rust | Rust HashMap::entry with owned keys | 428 µs vs 842 µs for the registry field | Measure unique keys and use the same hasher. |
| [Text · Identifier case](../ztext/) | heck | ztext | Zuse patch | heck 0.5.0 | 3.227× vs heck on Python identifiers | Check Unicode and acronym splits. |

</details>

<details>
<summary>Grammars and path matching · 5</summary>

| Workload | Crates to match | Try first | Origin | Baseline | Evidence | Check before switching |
|:--|:--|:--|:--|:--|:--|:--|
| [Parsing · Valid JSON or TOML grammars](../zpeg/) | pest | zpeg | Zuse patch | pest 2.9.7 | 1.38–1.42× JSON and 1.266–1.269× TOML vs pest | Check diagnostics on invalid inputs. |
| [Paths · All matching IDs for 32 patterns](samples/router/globs/) | glob, globset | globset | Third-party | glob 0.3.4 | 24.35–30.91× for 32 precompiled patterns | Only precompiled compatible patterns. Check Unicode wildcards and braces. |
| [Paths · One .rs suffix rule](samples/router/literals/) | glob, globset, fast-glob | Rust ends_with | Rust | globset 0.4.22 | 14.67–15.56× for a fixed suffix | Fixed case-sensitive suffix only. Wildcards must span separators. |
| [Paths · Single fixed substring](samples/router/literals/) | glob, globset, fast-glob | Rust contains | Rust | globset 0.4.22 | 9.48–11.66× for the literal src/ anywhere in a path | Only when both stars can cross separators. No general glob syntax. |
| [Paths · Match existing paths](../zglob/) | glob | zglob | Zuse patch | glob 0.3.4 | 4.55–4.60× vs glob on mixed patterns | Excludes directory traversal. Test terminal stars. |

</details>

<details>
<summary>Inference, web handlers, Unicode and allocation · 6</summary>

| Workload | Crates to match | Try first | Origin | Baseline | Evidence | Check before switching |
|:--|:--|:--|:--|:--|:--|:--|
| [Inference · MiniLM on CPU](../zembed/) | tokenizers | zembed | Zuse patch | Hugging Face TEI 1.10.1 | 1.371× short prose and 1.483× paragraphs vs TEI | Check varied lengths and numerical agreement. |
| [Web · Ordered pages and ranks](../zweb/) | axum | zweb handler changes | Zuse integration | Rust sort_unstable_by and sort_unstable | 1.525× vs full sorting across three handler changes | Check filter selectivity and pagination depth. |
| [Async · CPU work on a Tokio loop](../zasync/) | tokio | Bounded Rayon worker with Tokio | Zuse integration | Inline CPU work on Tokio | p99 fell from 14.07 to 1.26 ms on eight streams. Throughput fell 1.63% | Monitor throughput and cancellation. |
| [Text · Normalize Unicode](../zunicode/) | unicode-normalization | zunicode | Zuse patch | unicode-normalization 0.1.26 | 2.478× NFC and 2.546× NFKC vs unicode-normalization | Match normalization form and Unicode version. |
| [Text · Warm WordPiece IDs](../ztoken/) | tokenizers | ztoken with upstream WordPiece work | Zuse + upstream | Hugging Face tokenizers 1.0.0 | Full stack · 3.396–3.402× BERT, 2.773–2.776× MiniLM vs tokenizers 1.0.0 | Keep legacy punctuation off for 1.0.0 behavior. Check model and language. Keep upstream for offsets. |
| [Memory · 24 queued responses](CHOICES.md#memory-allocation) | mimalloc | mimalloc | Third-party | Rust System | 8.03 ms vs System 30.02 ms on a warm Linux test | Check peak RSS and get approval for global allocator changes. |

</details>

<details>
<summary>Base64, JPEG and compression · 5</summary>

| Workload | Crates to match | Try first | Origin | Baseline | Evidence | Check before switching |
|:--|:--|:--|:--|:--|:--|:--|
| [Encoding · Padded Base64](samples/router/base64/) | base64, base64-simd | base64-simd | Third-party | base64 0.23.1 | 2.92–2.99× vs base64 0.23.1 on 1, 4 and 64 KiB inputs | Standard alphabet and reused output slices. Check actual sizes. |
| [Decoding · Padded Base64](samples/router/base64/) | base64, base64-simd | base64-simd | Third-party | base64 0.23.1 | 2.27–2.31× vs base64 0.23.1 for 1, 4 and 64 KiB outputs | Verify errors, capacity and padding rules. Streaming was untested. |
| [Image · JPEG to owned RGBA8](samples/router/jpeg/) | image, zune-jpeg | zune-jpeg 0.5.17 with direct RGBA output | Third-party | image 0.25.10 | 1.21–1.24× vs image 0.25.10 on synthetic 256–257 × 193 tiles | Both use the same decoder. Grain reached 1.02–1.03×. Test real photos and color conversion. |
| [Compression · Warm raw LZ4 blocks](samples/router/lz4-paired/) | lz4, lz4_flex | lz4 1.28.1 if native code is allowed | Third-party | lz4_flex 0.11.7 | 1.13–1.30× for 128-byte and 4 KiB raw blocks with reusable output | The Zuse zlz4 feature re-exports lz4_flex only. Test invalid input and size limits. |
| [Compression · Zstandard frames](../zstd/) | zstd, ruzstd | zstd | Third-party | ruzstd 0.9.1 | 3.46–3.50× vs ruzstd 0.9.1 on five small frames on Apple Silicon | Check native dependency constraints, dictionaries and complete frame output. |

</details>

<details>
<summary>Adaptive batches and dashboard queries · 5</summary>

| Workload | Crates to match | Try first | Origin | Baseline | Evidence | Check before switching |
|:--|:--|:--|:--|:--|:--|:--|
| [Sorting · Clustered byte rows](samples/phase-three/sort/) | voracious_radix_sort, blazing-radix | Compare append_sorted_bytes on repeated runs | Zuse | voracious_radix_sort 2.1.12 | 3.30–3.48× vs voracious_radix_sort for 83 bytes in runs of 11 | Keep a control for tiny, random and broken runs. |
| [Text · Short ASCII validation](samples/phase-three/utf8/) | smoothutf8, simdutf8 | Compare verify_field for boolean checks | Zuse | smoothutf8 0.2.3 | 1.89–2.01× vs smoothutf8 on variable 8–32 byte ASCII | Multilingual fields lost. Preserve error offsets if needed. |
| [Text · Decimal lines with LF](samples/phase-three/decimal/) | itoap, itoa, lexical-write-integer | Compare append_u32_lines with itoap | Zuse | itoap 1.0.1 | 1.249–1.258× on small round IDs vs itoap | Full-width values lost. Require unsigned decimal with LF. |
| [Text · Reusable boolean dictionary](samples/phase-three/search/) | aho-corasick, daachorse, memchr | Compare AdaptiveSet on repeated queries | Zuse | daachorse 5.1.0 | 1.18–1.20× vs daachorse on 16-pattern traces | Prebuilt sets only. Keep packed search for small sets. |
| [Statistics · Percentiles and top rows together](samples/phase-two/#dashboard) | zuse | Compare percentiles_with_top with tuned selection | Zuse | Rust HashMap::get_mut and select_nth_unstable | 1.121–1.137× for 24,576 rows and 64 recurring keys. Wide values lost at 0.981–0.982×. | The full dashboard includes parsing and aggregation. Keep tuned Rust for wide values. |

</details>

## Search locally

Use the operation ID from the summary to compare alternatives. Add `--json` for structured output. The same data is available in [optimizations.json](../optimizations.json).

```sh
python3 scripts/router.py --project ../my-rust-project --operation record-reuse
python3 scripts/router.py --query json --json
python3 scripts/router.py --html > crate-map.html
```

<details>
<summary>Scanner limits and advanced filters</summary>

The scan skips symlinks, hidden paths, target, vendor and node_modules. A lockfile includes optional and transitive packages. Literal matches can include comments and miss aliases or generated code. A dash in the table means there is no dependency name filter.

Use `--lock PATH` for a single lockfile or `--area algorithms --query pagination` to narrow the catalog. Four operations have 92 measured profiles. Use `--profiles` to list them and `--route decimal/full --json` to check one. Only 32 passed all six original trials. Test the controls first for the others.

</details>

## How agents extend the map

<details>
<summary>Measurement rules, research history and future comparisons</summary>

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

</details>
