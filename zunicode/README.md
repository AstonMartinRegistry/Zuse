![Crates](../art/crates.svg)

# zunicode · Unicode normalization

**Zuse patch** · Zuse supplies a patch to upstream code. The original project retains its own authorship. [Attribution](../NOTICE.md)

[Latest review](../docs/samples/selected-six-7229113/#component-measurements) · **2.478× NFC, 2.546× NFKC**

**Patch**　 /　 [Index](../docs/INDEX.md)　 /　 [Verification](../docs/VERIFY.md)

**2.25× NFC, 2.31× NFKC** · Original study baseline — unicode-normalization 0.1.26, 31 text inputs.

**When to use it**

Normalize text before comparison when equivalent Unicode spellings should match. Use NFKC only if compatibility differences can be ignored.

For accented names, NFC can make a precomposed é match an e followed by a combining accent. Keep the original spelling for display.

Fast paths for composable starters, Hangul and cached combining classes target unicode-normalization 0.1.26. The shared bitmap is specific to the tested Unicode 18 data.

Check stock.sha256, apply vs-stock.patch, then copy shared.bin to src/. The generator is included for review. Run the conformance suite and check all four normalization forms. Keep ICU for Qwen. The separate unicode-bidi 0.3.18 patch adds an ASCII class table.

```text
░░▒▒▓▓██    ZUNICODE
```
