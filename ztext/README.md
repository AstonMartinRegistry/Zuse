![Algorithms](../art/algorithms.svg)

# ztext · Search and formatting

**Library**　 /　 [Index](../docs/INDEX.md)　 /　 [Verification](../docs/VERIFY.md)

**3.22×** · Baseline — heck 0.5.0, Python identifiers.

**Real-world example**

An API client generator converts thousands of field names from camelCase to snake_case.

Try the case conversion patch when renaming many identifiers.

When scanning logs, reuse the same finder for each occurrence of a timeout marker. A CSV exporter can reuse one buffer to format every numeric ID. The measured speedup above applies only to the identifier conversion patch.

Build `zuse::find::Finder` once for repeated substring searches. Reuse `zuse::itoa::Buffer` for repeated formatting. These utilities validate text boundaries and formatted UTF-8.

[Search](../src/find.rs) · [Formatting](../src/itoa.rs). The two separate patches target heck 0.5.0 and nu-ansi-term 0.50.3. Keep CRLF source endings for the ANSI patch. Check Unicode case boundaries, customized styles and short or failing writers.

### Two integer columns

A telemetry service exports one request ID and one latency per row. The experimental [report writer](report.rs) accepts pairs of unsigned 32-bit integers. It emits decimal digits, a comma and a newline, with no header or quoting. The benchmark includes conversion to an owned UTF-8 String. The writer is separate from the default library.

| Output | Speedup over fastest tested released writer |
|:--|--:|
| 12,288 request IDs and latencies | **1.29–1.35×** |
| 32,543 line offsets and lengths | **1.58–1.59×** |
| One row | **0.75–0.76×** |

The comparison picked the lowest median time for each input and run. The winners on the two large reports were itoap 1.0.1 or lexical-write-integer 1.0.6. The two 12,288-row inputs won all 48 pairs in each run. A separate batch sweep measured 0.86–0.88× at eight rows, 1.24–1.26× at 128 and 1.50–1.51× at 1,024. At 16 rows one input improved and another lost, so there is no universal cutoff.

The four-digit table uses 40,000 static bytes. The output buffer reserves 22 bytes per row. Small batches and some inputs grouped by digit width should keep the existing implementation.

**Allocation limit.** The experimental writer reserves 22 bytes per row in one allocation. On 32-bit systems, 97,612,894 rows already exceed the maximum vector size. A large allocation can panic or exhaust memory. Keep input sizes bounded and use a fallible allocation strategy before handling untrusted report sizes.

The test covered empty input, 1,296 boundary pairs and over two million generated rows. [Concurrent checks](check_report.rs) also compared 811,200 rows with ordinary writeln! output. Run `python3 scripts/format_reports.py` from the repository root for paired ratios and wins. Trials C and D use 48 rounds each. E and F check batch size and number width.

### Reusing a text buffer

A second experiment compared both allocation strategies on the **same two held-out traces** of 12,288 rows. Each writer produced checked UTF-8 text. The fastest external writer in both modes was lexical-write-integer 1.0.6.

| Input | Fresh buffer per export | Reused buffer per export |
|:--|--:|--:|
| `hold-stock` | 1.096× | 1.075× |
| `hold-merged` | 1.034× | 1.005× |

On `hold-merged`, reusing memory brought the two writers close to a tie. Zuse took 61.48 µs per export and lexical-write-integer took 61.80 µs. The original 1.29–1.35× study used different inputs, timing methods and output ownership. Allocation alone cannot explain the difference between studies.

The fresh Zuse writer allocated a new vector each time. The reusable prototype kept 22 initialized bytes per row of peak capacity and returned the written prefix. Both exposed a borrowed view after UTF-8 validation. The following table includes the smaller and larger reuse tests.

| Checked text on separate traces | Relative to fastest tested reused writer |
|:--|--:|
| One request | 0.56–0.59× |
| 12,288 request IDs and latencies | 1.005–1.075× |
| 24,576 request IDs and latencies | 1.085–1.168× |
| 32,543 registry line offsets and lengths | 1.254× |
| 41,548 editor manual line offsets and lengths | 0.999× |
| 44,925 XML line offsets and lengths | 0.756× |

The fastest control was itoap 1.0.1 for one row and lexical-write-integer 1.0.6 for the larger reports. The test also included itoa 1.0.19. Row count alone cannot predict the winner. The checked-in report function still returns a fresh vector.

[Selected raw samples](../docs/samples/format/reuse.csv) contain run, input, rows, text check, rotation, method, ns per report and output length. The analysis script pools 18 rotations in each of two orders and divides the fastest control median by the Zuse median for each allocation strategy. In this file, `stock` is the checked-in Zuse writer, `reuse` is the Zuse prototype and `lex_new` and `lex` are the fresh and reusable lexical-write-integer controls.

```text
░░▒▒▓▓██    ZTEXT
```
