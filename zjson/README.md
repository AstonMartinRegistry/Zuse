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
