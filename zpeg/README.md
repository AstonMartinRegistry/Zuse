![Crates](../art/crates.svg)

# zpeg · Parsing expression grammars

**Patch**　 /　 [Index](../docs/INDEX.md)　 /　 [Verification](../docs/VERIFY.md)

**1.42× JSON, 1.23× TOML** · Baseline — pest with the outline patch and detailed errors enabled.

Delay building error descriptions when most parses succeed.

The Zuse PEG project targets pest 2.9.7. It moves diagnostic allocation out of hot paths and defers token descriptions until an error actually retains them.

Apply 01-outline.patch followed by 02-lazy.patch at the pest workspace root. With detailed errors enabled the second step gave about 1.42× on grammar JSON and 1.23× on TOML. Detail-off JSON lost 2–3%. Compare parse trees, errors and positions. The suite passed 218 tests with 13 ignored.

```text
░░▒▒▓▓██    ZPEG
```
