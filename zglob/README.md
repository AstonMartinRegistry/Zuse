![Crates](../art/crates.svg)

# zglob · Glob matching

**Patch**　 /　 [Index](../docs/INDEX.md)　 /　 [Verification](../docs/VERIFY.md)

**1.66–1.67×** · Baseline — First Zuse patch, trailing-star patterns.

Use when many patterns end in a wildcard. Mixed paths gained 1.8%.

The glob 0.3.4 changes skip unnecessary recursive candidate matches and stop early when a terminal star can consume the remainder.

Apply 01-match.patch then 02-terminal.patch. Terminal-star stress improved 1.66–1.67× over the first patch. Mixed paths gained 1.8%. The matcher passed 83,951,733 comparisons. Verify Windows separators, leading dots and traversal before adoption.

```text
░░▒▒▓▓██    ZGLOB
```
