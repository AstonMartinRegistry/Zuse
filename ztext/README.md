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

```text
░░▒▒▓▓██    ZTEXT
```
