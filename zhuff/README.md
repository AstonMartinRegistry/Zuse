![Crates](../art/crates.svg)

# zhuff · Huffman decoder

**Standalone crate**　 /　 [Index](../docs/INDEX.md)　 /　 [Verification](../docs/VERIFY.md)

**9.5× uniform, 1.048× nonuniform** · Baseline — Prior m6b four-stream decoder.

The largest gain needs a complete eight-bit codebook.

A specialized path decodes complete eight-bit canonical codebooks. Joined lookup changes improve general decoding. The checked-in source already includes decoder.patch.

Run `cargo test --manifest-path zhuff/Cargo.toml --release --lib` from the root. Eight-bit uniform inputs gained about 9.5×. A fresh nonuniform run gained about 4.8% over the prior m6b implementation. Test malformed frames and compare equivalent formats.

```text
░░▒▒▓▓██    ZHUFF
```
