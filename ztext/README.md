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

The comparison picked the lowest median time for each input and run. The winners on the two large reports were itoap 1.0.1 or lexical-write-integer 1.0.6. The four-digit table uses 40,000 static bytes. The output buffer reserves 22 bytes per row. Small batches and some inputs grouped by digit width should keep the existing implementation.

The test covered empty input, 1,296 boundary pairs and over two million generated rows. [Concurrent checks](check_report.rs) also compared 811,200 rows with ordinary writeln! output. Run `python3 scripts/format_reports.py` from the repository root for paired ratios and wins. Trials C and D use 48 rounds each. E and F check batch size and number width.

```text
░░▒▒▓▓██    ZTEXT
```
