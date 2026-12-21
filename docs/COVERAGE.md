# Additional benchmark results

[Source index](INDEX.md) · [Original baselines](BASELINES.md) · [Raw measurements](samples/coverage/) · [Recalculate](../scripts/coverage.py)

The audit covered all 19 catalog entries at [523f335](https://github.com/AstonMartinRegistry/Zuse/tree/523f335). We filled gaps in the published measurements and checked several faster alternatives. Results below apply to individual workloads on a shared Linux x86-64 machine. They do not certify safety, portability or a gain across an application.

## Where the choice changes

| Task | Measurement | Practical choice |
|:--|:--|:--|
| Sort an ordered log after a small unordered append | The separate [nearly sorted hook](../zsort/nearly_sorted.rs) reached **5.45–5.61×** Rust nightly `sort_unstable` for 65,536 integers with the final 5% randomized. The same size with random data reached 0.99–1.00×. | Measure the fraction out of order. The hook is a standard-library experiment outside the installed crate. |
| Sort all 24,576 latency records by a 32-bit key, preserving ties | `voracious_radix_sort` 1.2.2 took **192 µs**, Zuse `copy_by_u64` 434 µs and Rust `sort_by_key` 459 µs. | Try stable radix sorting on this input. Timings include cloning the records. |
| Select the first 50 records from the same trace | The experimental numeric selector took **23.7 µs** against 40.6 µs for packed Rust selection. A page halfway through took 66.6 µs against 59.6 µs. | Page depth matters. Include [outliers and column setup](../zsort/#numeric-pages-on-a-read-only-catalog) in a deployment test. |
| Compute p50, p95 and p99 on that trace | Zuse took **58.0 µs** and direct Rust selection 57.8 µs. Full sorting took 312.3 µs. | Direct selection is competitive. Do not extrapolate from clustered ranks. |
| Read registry lines from an in-memory buffer | With a 128-byte buffer, zio took **1.12 ms** and bstr 1.14.0 took 1.51 ms. With seven bytes, zio took 8.36 ms and bstr 6.59 ms. | Test the real buffer size and whether reads can stall. |
| Count registry values | zmap took 447 µs and probing a Rust map before allocating a key took **428 µs**. | Measure a borrowed lookup first on repeated keys. |
| Append unsigned 32-bit integers to a string | Zuse's buffer took 378 µs against **201 µs** for itoa 1.0.19. | Prefer the released formatter for this loop. Measure whole CSV reports separately. |

The nearly sorted test used rustc 1.103.0-nightly (f80689d74), the checked-in hook inside a local copy of Rust's sort, a matching copy without that hook, and the nightly standard library. Ratios above use the standard library. [Seven patterns and seven lengths](samples/coverage/near.rs) ran on each of two seeds, including 127 and 128 elements. Inputs were copied outside timing and every output was compared with stable sorting. Other variants of the hook need separate validation.

## Crate patches

| Operation | Control | Observation |
|:--|:--|:--|
| Convert identifier case | heck 0.5.0 | Eight conversions reached 1.62–2.10× on ASCII and 1.17–1.29× on Unicode samples. |
| Color log lines in four repeating styles | nu-ansi-term 0.50.3 | The patch reached **2.11–2.18×** ordinary formatting. Caching four style prefixes and suffixes in the same call was faster still. The patch reached just 0.23–0.27× the cached version. |
| Reorder text for display | unicode-bidi 0.3.18 | Full layout reached 3.18–3.20× on synthetic ASCII and 1.24× on mixed scripts. On source, path, JSON and TOML lines it reached **2.10–2.55×**. A printable-ASCII shortcut in the control reduced the patch's relative speed to 0.11–0.16×. Only skip layout if the caller needs rendered text alone with default direction. |
| Normalize text | unicode-normalization 0.1.26 | The patch and shared table reached 1.21–5.05× across NFC, NFD, NFKC and NFKD on four synthetic inputs. See [the corpus study](../zunicode/) for a separate estimate. |
| Walk a directory tree | glob 0.3.4 | Both patches together reached **1.15–1.16×** for Rust files on a warm tree of 48 directories and 1,152 files. Missing-file searches were near even. On pattern matching alone the first patch slowed a terminal star to 0.77–0.78×. |
| Compress and inflate data | miniz_oxide 7600725 | The slim patch compressed repeated bytes at 0.83× at level 6. The separate inflate patch reached 1.07× on generated level-6 JSON but **0.76–0.77×** on real JSON lines. Memory savings and throughput are separate outcomes. |
| Edit a generated model and rebuild | syn 2.0.119 and proc-macro2 1.0.107 together | **1.0015×** over 12 incremental builds with six wins. Keep the stock dependencies. |

The [generated cases](samples/coverage/compare.rs) compare stock and patched copies with matching flags in the same executable. Both outputs were checked before timing. The bidi class lookup also matched across all Unicode scalar values. [Two text splits](samples/coverage/extra.rs) used up to 2,048 nonempty lines without NUL per file type. The compression runs used valid frames. Malformed data, unsupported options and other platforms need separate checks.

For incremental builds, each edit changed a serde alias on an OCI-spec 0.10.0 descriptor field. Two matched workspaces ran `cargo build --lib --locked --offline -j2` with separate warm targets. The clock excludes downstream checks. After each edit, four serialized fixtures matched byte for byte. A fifth matched after sorting five capability sets and checking for duplicates.

## Systems and standalone APIs

- **zhuff** — On 131,071 registry bytes, cached automatic decoding took 228 µs for one stream and 133 µs for two. A single-table reader took 307 and 170 µs respectively. Rebuilding the automatic table on a 129-byte single stream cost 2.50 µs against 1.68 µs for the simpler reader. These are internal choices. The [external same-frame measurement](../zhuff/#same-frame-comparison) uses bitstream-io 2.6.0.
- **zray** — With 4,096 spheres and 1,294 rays on seed 3975513, the adaptive tree took 1,865 µs and direct solve took 1,090 µs. The runs also cover scene layouts, culling and the serial wrapper. Rendering workloads need their own distribution of rays.
- **zalloc** — With 80 live allocations, a stats read cost about 25 ns and a census about 116–118 ns. [Diagnostics](samples/coverage/support.rs) also exercised class lookup, block size, thread state and usable size on both variants. These costs include the loop overhead. Use the [separate mimalloc comparison](../zalloc/) for allocation throughput.

For the remaining entries this audit used existing evidence for [zbuild](../zbuild/), [zpeg](../zpeg/), [zjson](../zjson/), [ztoken](../ztoken/), [zembed](../zembed/), [zweb](../zweb/) and [zasync](../zasync/). It did not repeat their full studies. Coverage describes the workloads sampled here. It excludes exhaustive combinations of options, platforms, invalid inputs and private helpers.

## Reading the data

Run `python3 scripts/coverage.py` from the repository root. This verifies sample counts and recomputes the figures. It does not compile the benchmarks. Raw input corpora and the local standard-library checkout are excluded.

- The [API samples](samples/coverage/api/) contain 28,532 timed observations across 248 driver and workload combinations in 12 programs. Each row gives workload, method, round and nanoseconds. Methods rotated and reversed across two processes after checking the results. Times above are pooled medians per method. Use `radix8` for full numeric sorting because the earlier `order8` key callback adds indirect calls.
- A and B contain 80 generated cases each. The two extra files contain 24 cases per text split. Columns give workload, round, repetitions, control ns and patch ns. Each ratio is the median of 12 paired control times divided by their corresponding patch times. Order alternated within runs. Values above one favor the patch.
- The near files add length after workload and give three times in order of standard library, local copy and hook. The allocation files give operation, round, calls and elapsed ns. Their two suffixes identify repeated runs. The incremental file gives edit, first workspace, stock ns and patched ns. Negative edit numbers are warmups.
