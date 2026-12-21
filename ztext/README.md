![Algorithms](../art/algorithms.svg)

# ztext · Search and formatting

**Zuse patch** · Zuse patches heck for this measurement. The optional bundle also exposes upstream text crates. [Attribution](../NOTICE.md)

[Latest review](../docs/samples/selected-six-7229113/#component-measurements) · **3.227×**

**Library**　 /　 [Index](../docs/INDEX.md)　 /　 [Verification](../docs/VERIFY.md)

**3.22×** · Original study baseline — heck 0.5.0, Python identifiers.

**When to use it**

Convert large batches of identifiers between naming conventions when case conversion dominates processing time.

When scanning logs, reuse the same finder for each occurrence of a timeout marker. The measured speedup above applies only to the identifier conversion patch.

Build `zuse::find::Finder` once for repeated substring searches. Reuse `zuse::itoa::Buffer` for repeated formatting. These utilities validate text boundaries and formatted UTF-8.

[Search](../src/find.rs) · [Formatting](../src/itoa.rs). The two separate patches target heck 0.5.0 and nu-ansi-term 0.50.3. Keep CRLF source endings for the ANSI patch. Check Unicode case boundaries, customized styles and short or failing writers.

```text
░░▒▒▓▓██    ZTEXT
```
