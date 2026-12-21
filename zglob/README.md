![Crates](../art/crates.svg)

# zglob · Glob matching

**Zuse patch** · Zuse supplies a patch to upstream code. The original project retains its own authorship. [Attribution](../NOTICE.md)

[Latest review](../docs/samples/selected-six-7229113/#component-measurements) · **4.55–4.60×**

**Patch**　 /　 [Index](../docs/INDEX.md)　 /　 [Verification](../docs/VERIFY.md)

**4.34×** · Original study baseline — glob 0.3.4, mixed patterns on real paths.

**When to use it**

Match many existing paths against glob patterns. The measured gain excludes directory traversal.

The glob 0.3.4 changes skip unnecessary recursive candidate matches and stop early when a terminal star can consume the remainder.

Apply 01-match.patch then 02-terminal.patch. The matcher passed 83,951,733 comparisons. Verify Windows separators, leading dots and traversal before adoption.

```text
░░▒▒▓▓██    ZGLOB
```
