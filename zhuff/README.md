![Crates](../art/crates.svg)

# zhuff · Huffman decoder

**Standalone crate**　 /　 [Index](../docs/INDEX.md)　 /　 [Verification](../docs/VERIFY.md)

**No matched baseline** · Baseline — External decoder for the same bitstream required.

[Compare established options and Zuse results](../docs/CHOICES.md#huffman-decoding)

**Real-world example**

A telemetry reader decodes blocks with a complete eight-bit Huffman codebook. Check format compatibility first.

Investigate when complete eight-bit codebooks are common.

A specialized path decodes complete eight-bit canonical codebooks. Joined lookup changes improve general decoding. The checked-in source already includes decoder.patch.

Run `cargo test --manifest-path zhuff/Cargo.toml --release --lib` from the root. Test malformed frames and compare equivalent formats.

A [stream-count sweep](../docs/samples/lane.txt) tested six real slices, eight settings and two controls in 12 rounds. Columns give input, setting, compressed bytes, round and decode ns. Default zhuff reached 0.794–0.896× Zstandard 1.5.7 HUF with separate formats. The experimental four-stream loop still lost to HUF and regressed on two-stream XML. Keep the compatible decoder for existing frames.

```text
░░▒▒▓▓██    ZHUFF
```
