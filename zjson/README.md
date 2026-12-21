![Crates](../art/crates.svg)

# zjson · String scanning

**Patch**　 /　 [Index](../docs/INDEX.md)　 /　 [Verification](../docs/VERIFY.md)

**1.176×** · Baseline — serde_json 1.0.157, typed GitHub issues.

**Real-world example**

An issue tracker imports JSON containing long titles, comments and labels. Numeric feeds can be slower.

Use for string-heavy JSON. Numeric inputs can slow down.

The serde_json 1.0.157 patch shares a mask across quote, backslash and control-character searches. ASCII-only spans can skip redundant UTF-8 validation.

Apply strings.patch on the matching stock source. Check borrowed and owned strings, escape boundaries, arbitrary invalid bytes and exact offsets. Typed GitHub issues reached 1.176× stock in a fresh process. Numeric data was flat to slower.

```text
░░▒▒▓▓██    ZJSON
```

### Reading or changing many fields at once

An analytics service reads hundreds of nested values from each API response. For dynamic JSON Pointer paths, [pointer.rs](pointer.rs) borrows ordinary keys and decodes escaped keys only when necessary. It works with stock serde_json 1.0.157 and adds no dependency. Copy it as an isolated module and compare `pointer::resolve(&value, path)` or `pointer::resolve_mut(&mut value, path)` to the matching stock method. It follows that library’s handling of invalid tilde escapes. Use a separate validator if strict syntax is required.

| Parse plus 521–4,096 field operations | Reads | Edits |
|:--|--:|--:|
| Helper only | 1.580–1.583× | 1.583× |
| String parser patch only | 1.105× | 1.112–1.114× |
| Both changes | **1.834–1.840×** | **1.833–1.836×** |

Each value compares with released serde_json parsing a byte slice into Value and using pointer or pointer_mut. The ratios are geometric means over nine documents, including API responses, GitHub events, a ticket catalog and build metadata. Queries came from actual leaf locations. They were generated in advance. Each measurement includes parsing, visiting the requested fields, setting the fields to null for edits and dropping the result. This measures a batch of operations. The numbers do not describe parsing speed alone.

**Choose based on ownership.** In an independent read comparison across the same nine documents, simd-json 0.15.1 with a borrowed document and reusable work buffers reached 2.68–2.69× the stock baseline, even including a fresh input copy. Prefer that option when the data can borrow the input. When both parsers produced an owned serde_json::Value, the Zuse combination was 5.6–7.0% faster than the tested simd-json setup with reused buffers. Check the target data types and parser semantics before switching.

One field per document gave the helper alone 1.006–1.016× on reads. Escaped keys showed little benefit in a separate test. For a known schema or repeated paths, also time direct field access or preparing the paths once. The string patch can slow down numeric workloads.

Two passes reversed the parser order. Each binary alternated the helper and standard methods with eight measured pairs. Run `python3 scripts/pointers.py` at the repository root to recompute these results. Input contents stay private. Each row in the sample files under `docs/samples/pointers` records the document, operation, path count, round, repetitions and elapsed nanoseconds without and with the helper.

The serialized results matched before and after 45,114 edits on 13 path sets, including overlapping sets. Another 200,000 generated documents matched after 1.2 million read and edit attempts spanning escapes, Unicode and different key lengths. The lab used Linux x86-64 with the default map implementation. Keep both changes experimental until checked with the target application’s features, inputs and error handling.

### When paths repeat

With the stock serde_json 1.0.157 parser, the helper alone reached **1.60–1.64×** the standard pointer method for 512 reads on one document. For a single lookup the two were effectively tied. If the same paths recur, split and unescape each path once and reuse those segments.

| Paths per document | Parses per batch | Helper vs stock | Helper vs preparing paths once per batch |
|---:|---:|---:|---:|
| 1 | 1 | 0.99–1.01× | 0.99–1.01× |
| 128 | 1 | 1.22–1.24× | 1.11–1.12× |
| 512 | 1 | 1.60–1.64× | 1.07–1.21× |
| 512 | 4 | 1.59–1.61× | 1.00–1.02× |
| 512 | 16 | 1.63–1.64× | 0.94–0.95× |

These are [forward](../docs/samples/pointers/plan-forward.txt) and [reverse](../docs/samples/pointers/plan-reverse.txt) runs of the compact prepared-path control. Each batch parsed and dropped the same input anew for every pass. The control stored path segments together, borrowed unescaped keys and parsed array indexes during traversal. If paths were already prepared before timing, the helper reached only 0.91–0.94× their speed at 512 lookups on one document.

For each of three documents covering maps, GitHub events and Apache builds, we took the median paired ratio over eight rotations, then the geometric mean across documents. The log columns give input, paths, batch size, round, method and nanoseconds. Methods 0–3 are stock, helper, prepare once and already prepared. The script above prints all three comparisons. File reads and query generation are excluded.

[An additional test](check_pointer.rs) matched the stock reader and editor on 3,780 cases with each of the default and preserve_order maps. It checks object keys, array indices, Unicode, escapes, missing values, reference identity and serialized mutations. To rerun, place check_pointer.rs and pointer.rs together under tests in a scratch crate with serde_json pinned to 1.0.157. Run `cargo test --test check_pointer` and repeat with `--features serde_json/preserve_order`.
