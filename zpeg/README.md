![Crates](../art/crates.svg)

# zpeg · Parsing expression grammars

**Patch**　 /　 [Index](../docs/INDEX.md)　 /　 [Verification](../docs/VERIFY.md)

**1.44–1.45× JSON, 1.27–1.28× TOML** · Baseline — pest 2.9.7, default diagnostics.

**Real-world example**

A configuration checker parses hundreds of valid TOML files. Build detailed error messages only when needed.

Delay error construction when most parses succeed.

The zpeg patches target the pest 2.9.7 parsing expression grammar (PEG) library. They move diagnostic allocation out of hot paths and defer token descriptions until an error actually retains them.

Apply 01-outline.patch followed by 02-lazy.patch at the pest workspace root. Both patches were measured together. Compare parse trees, errors and positions. The suite passed 218 tests with 13 ignored.

```text
░░▒▒▓▓██    ZPEG
```
