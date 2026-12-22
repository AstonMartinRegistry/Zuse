# Typed JSON parser verification

Automatically benchmark the optional parser for hot, text-heavy typed records read from bytes. Keep stock serde_json as the control. The separate `zjson` feature leaves parsing unchanged.

## Agent decision

Run `python3 scripts/router.py --operation typed-json --json` in the checkout used for the build. The router checks the backend sources, build script, manifest and Zuse dependency wiring against a pinned digest.

- `benchmark_if_compatible` means the backend matches. Reuse the [correctness checks](#correctness-and-safety) for the bundled serde_json 1.0.157 defaults on tested 64-bit platforms. Implement the trial without waiting for another request.
- `reverify_backend` means the evidence no longer applies. Use a matching checkout or repeat the backend checks and review before refreshing the pin. Catalog files describe the checkout that generated them.
- Confirm the actual dependency resolution, target and required semantics. The digest cannot inspect the application's Cargo overrides or features. Preserve calls requiring a concrete serde_json error, nondefault parsing behavior or incompatible borrowing. For other platforms or modified backends, verify that configuration separately.
- Always compare output, invalid input handling, release performance, memory and relevant latency on the actual project and an independent input. Follow the [release criteria](../OPTIMIZE.md#release-criteria). A matching digest authorizes a trial only.

The stable Apple silicon rerun also passed 97 upstream documentation tests. The [typed expense record test](../tests/typed_json.rs) compares against stock across 91,974 cases including truncated records, single-byte mutations, escaped strings, borrowed fields, numeric limits and malformed UTF-8. These checks apply to the backend shipped at commit `599fbbbc`.

## Public feature benchmark

A separate consumer parsed the [original 100 GitHub issues](../zjson/#parsing-typed-github-issues) with `zuse::zjson_parse::from_slice` and with serde_json 1.0.157. Both builds returned byte-identical serialized records for title, number and optional body. The feature reached **1.321× and 1.323×**, winning all 24 pairs in each run. The executable grew from 580,632 to 593,880 bytes. Both builds used stock serde_json to serialize the untimed correctness check.

Rust 1.100.1, Linux x86-64, default Cargo release builds, one pinned CPU per run. The timed operation parsed and dropped the records. Each process loaded the fixture outside timing and checked the record count. Each [sample row](samples/typed/feature.csv) holds one warmup and five measured groups of eight parses in nanoseconds. Process order alternated and reversed between runs. Run `python3 scripts/typed_json.py` to recompute median paired ratios. These numbers describe the separate issue importer. The broader tests below used directly patched dependencies.

## Independent inputs

Two separate Cargo release builds parsed nine generated datasets. The control used released serde_json and the candidate applied [strings.patch](../zjson/strings.patch) followed by [inline.patch](../zjson/inline.patch). Both produced identical serialized records and matched an independent Python generator on 22,368 records. The table reports throughput relative to stock, with wins across 32 paired timings per row.

| Input | First run | Reverse run | Wins |
|:--|--:|--:|--:|
| Select five fields from 480 products, ASCII | 1.249× | 1.261× | 32/32 |
| Same selection, multilingual UTF-8 | 1.112× | 1.103× | 31/32 |
| Same selection, Unicode escapes | 1.322× | 1.308× | 32/32 |
| Retain all fields, multilingual UTF-8 | 1.033× | 1.035× | 31/32 |
| Retain all fields, Unicode escapes | 1.106× | 1.107× | 32/32 |
| Telemetry records with numeric samples | 1.110× | 1.110× | 32/32 |
| Short plain strings | 1.110× | 1.104× | 32/32 |
| Short escaped strings | 1.011× | 1.012× | 27/32 |
| Arrays of signed integers in the multi-schema application | **0.923×** | **0.921×** | **0/32** |
| Same arrays in a dedicated numeric application | 1.085× | 1.081× | 32/32 |

The numeric follow-up used the same compiled parser libraries and the same 1,536 arrays of 16 integers. Moving the parse into a dedicated program reversed the result. The cause is unresolved. A numeric-only microbenchmark would have missed the slowdown in the larger application.

Linux x86-64, Rust 1.100.1, one pinned CPU per run. Each process read the input before timing, warmed up once and measured five groups of eight parses including dropping the output. Run order alternated within each series. Run `python3 scripts/typed_json.py` from the repository root to recompute median paired ratios from the [process medians](samples/typed/holdout.csv). Times are nanoseconds for eight parses. A and B cover all nine inputs. C and D cover the dedicated numeric program.

## Integer arrays

**Keep stock serde_json for integer arrays unless the full application consistently improves.** The earlier scanner alone came close to stock in the larger program. The packaged feature lost 42 of 48 pairs there, even though it won 41 of 48 in the numeric-only program.

| Parser | Multi-schema application | Numeric-only application |
|:--|--:|--:|
| serde_json 1.0.157 | 1.000× | 1.000× |
| [Earlier scanner](../zjson/strings.patch) alone | 0.996–0.998× | 1.078× |
| Scanner and [inlining hints](../zjson/inline.patch) applied directly | 0.923–0.925× | 1.080–1.085× |
| Packaged [`zjson-parse`](USAGE.md#optional-typed-json-parsing) | 0.984–0.986× | 1.015–1.019× |

This follow-up reused the stock and directly patched executables from the preceding study. All eight executables produced byte-identical output for the same 1,536 arrays of 16 signed 64-bit integers. The input contains no strings. The packaged feature uses the same scanner and hints as the directly patched build, but the two applications link the parser differently. The cause of the timing differences remains unresolved.

Each run covered all 24 orders of the four parsers on a pinned Linux x86-64 CPU with Rust 1.100.1. The second run reversed the order. The table shows the two median paired throughput ratios relative to stock, rounded to three decimals. Each [timing row](samples/typed/integer-arrays.csv) gives one warmup and five measured groups of eight parses in nanoseconds. Run `python3 scripts/typed_json.py` to recalculate the results.

## Correctness and safety

The new unchecked string conversion requires every borrowed byte to be ASCII. The tracked scanner includes the first byte, full words, and only the bytes preceding the first delimiter in the final word. It checks a short tail byte by byte. Escaped strings assembled in scratch storage still pass through UTF-8 validation. An untracked scan cannot authorize the new conversion.

- **Linux x86-64** compared stock, the scanner alone, both patches and an instrumented build. All 2,097,152 scanner cases matched on decoded strings, raw bytes and skipped strings. The same 266,752 API cases ran under two feature sets, giving 2,630,656 case executions including the scanner. Checks covered malformed UTF-8, all 65,536 Unicode escape values, invalid surrogates, errors, offsets and strings up to 1 MiB. The instrumented build checked the new ASCII precondition 2,579,466 times without failure.
- **Apple silicon** passed 147 upstream tests with defaults and 167 with all features. The nightly-only compile-fail test was skipped in each stable run. The allocation-only library build passed. An independent scanner check on this 64-bit host exercised both 32-bit and 64-bit arithmetic across 50,980,864 strict cases and 17,426,432 raw cases. The workload includes overlapping inputs.
- The [stream test](samples/typed/stream.rs) compared typed records, borrowed raw values and parsed JSON values over 60,027 prefixes of 816 streams in two feature configurations. All 360,162 comparisons matched, including byte offsets, errors and borrowed versus owned titles.
- [Miri](samples/typed/miri.rs) with strict provenance reported no undefined behavior in 846 selected parses on Linux x86-64 using nightly f80689d74. These checks cover borrowed strings, invalid bytes, escapes and boundaries. Native 32-bit and big-endian targets remain untested. Finite tests cannot establish safety for every input.

## Repeat the upstream, stream and Miri checks

From the repository root on a Unix system, run the following commands. The [verification script](../scripts/check-typed-json.sh) checks the crate archive and final patched source hashes, compares the bundled Rust sources, build script and licenses against the patched archive, then builds in a new temporary directory. It leaves the files there for inspection. It needs Bash, Python 3, tar, Git and Cargo. The optional second run needs nightly with Miri and rust-src.

```sh
cargo fetch --locked
bash scripts/check-typed-json.sh
ZUSE_JSON_MIRI=1 bash scripts/check-typed-json.sh
```

The script accepts the path to the 1.0.157 crate archive as its first argument if it is outside the standard Cargo cache. The larger scanner and differential campaigns used separate research harnesses.
