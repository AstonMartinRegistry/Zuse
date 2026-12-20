![Crates](../art/crates.svg)

# zglob · Glob matching

**Patch**　 /　 [Index](../docs/INDEX.md)　 /　 [Verification](../docs/VERIFY.md)

**4.34×** · Baseline — glob 0.3.4, mixed patterns on real paths.

**Real-world example**

A backup tool filters a manifest of file paths against exclusion patterns before uploading files.

Use for repeated path matching. Directory traversal was excluded.

The glob 0.3.4 changes skip unnecessary recursive candidate matches and stop early when a terminal star can consume the remainder.

Apply 01-match.patch then 02-terminal.patch. The matcher passed 83,951,733 comparisons. Verify Windows separators, leading dots and traversal before adoption.

```text
░░▒▒▓▓██    ZGLOB
```
