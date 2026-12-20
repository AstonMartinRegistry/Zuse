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
