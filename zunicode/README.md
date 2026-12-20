![Crates](../art/crates.svg)

# zunicode · Unicode normalization

**Patch**　 /　 [Index](../docs/INDEX.md)　 /　 [Verification](../docs/VERIFY.md)

**1.73× NFC, 1.78× NFKC** · Baseline — Earlier Zuse normalization, 31 release-mode inputs.

Use when composing Unicode text. Decomposition stayed near parity.

Fast paths for composable starters, Hangul and cached combining classes target unicode-normalization 0.1.26. The shared bitmap is specific to the tested Unicode 18 data.

Check stock.sha256, apply vs-stock.patch, then copy shared.bin to src/. The generator is included for review. Run the conformance suite and check all four normalization forms. Keep ICU for Qwen. The separate unicode-bidi 0.3.18 patch adds an ASCII class table.

```text
░░▒▒▓▓██    ZUNICODE
```
