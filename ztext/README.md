![Algorithms](../art/algorithms.svg)

# ztext · Search and formatting

**Zuse patch** · Library · The timing is for the heck patch. The library also exposes upstream crates.

**3.227×** · heck 0.5.0, Python identifiers

**When to use it**

Convert large batches of identifiers between naming conventions when case conversion dominates processing time.

Apply [heck-ascii-runs.patch](heck-ascii-runs.patch) to heck 0.5.0 for the identifier benchmark. The Cargo feature exposes separate search and formatting APIs.

Build `zuse::find::Finder` once for repeated substring searches. Reuse `zuse::itoa::Buffer` for repeated formatting. These utilities validate text boundaries and formatted UTF-8.

[Search](../src/find.rs) · [Formatting](../src/itoa.rs). The two separate patches target heck 0.5.0 and nu-ansi-term 0.50.3. Keep CRLF source endings for the ANSI patch. Check Unicode case boundaries, customized styles and short or failing writers.

```text
░░▒▒▓▓██    ZTEXT
```

[Benchmark details](../docs/samples/selected-six-7229113/#component-measurements)
