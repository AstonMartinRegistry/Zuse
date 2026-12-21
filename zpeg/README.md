![Crates](../art/crates.svg)

# zpeg · Parsing expression grammars

**Zuse patch** · Zuse supplies a patch to upstream code. The original project retains its own authorship. [Attribution](../NOTICE.md)

[Latest review](../docs/samples/selected-six-7229113/#component-measurements) · **1.38–1.42× JSON, 1.266–1.269× TOML**

**Patch**　 /　 [Index](../docs/INDEX.md)　 /　 [Verification](../docs/VERIFY.md)

**1.44–1.45× JSON, 1.27–1.28× TOML** · Original study baseline — pest 2.9.7, default diagnostics.

**When to use it**

Try it when most inputs are valid but the parser spends time preparing diagnostics it rarely returns.

The zpeg patches target the pest 2.9.7 parsing expression grammar (PEG) library. They move diagnostic allocation out of hot paths and defer token descriptions until an error actually retains them.

Apply 01-outline.patch followed by 02-lazy.patch at the pest workspace root. Both patches were measured together. Compare parse trees, errors and positions. The suite passed 218 tests with 13 ignored.

```text
░░▒▒▓▓██    ZPEG
```
