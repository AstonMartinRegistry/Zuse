![Crates](../art/crates.svg)

# zhuff · Huffman decoder

[Latest review](../docs/samples/selected-six-7229113/#component-measurements) · **8.23–10.03× · six file slices**

**Standalone crate**　 /　 [Index](../docs/INDEX.md)　 /　 [Verification](../docs/VERIFY.md)

**8.04–9.93× on six file slices** · Original study baseline — bitstream-io 2.6.0 with a cached tree and identical compressed streams.

[Compare established options and Zuse results](../docs/CHOICES.md#huffman-decoding)

**When to use it**

Decode compatible canonical Huffman streams with variable code lengths. Keep Zstandard HUF for Zstandard frames.

For complete eight-bit codebooks, simple Rust bit reversal was faster.

A specialized path decodes complete eight-bit canonical codebooks. Joined lookup changes improve general decoding. The checked-in source already includes decoder.patch.

Run `cargo test --manifest-path zhuff/Cargo.toml --release --lib` from the root. Test malformed frames and compare equivalent formats.

A [stream-count sweep](../docs/samples/lane.txt) tested six real slices, eight settings and two controls in 12 rounds. Columns give input, setting, compressed bytes, round and decode ns. Default zhuff reached 0.794–0.896× Zstandard 1.5.7 HUF with separate formats. The experimental four-stream loop still lost to HUF and regressed on two-stream XML. Keep the compatible decoder for existing frames.

```text
░░▒▒▓▓██    ZHUFF
```

## Same-frame comparison

A [benchmark adapter](same_frame.rs) reconstructs the canonical tree from the frame header and gives the original compressed bytes of each stream to bitstream-io 2.6.0. The external library reads the Huffman symbols. The adapter handles the Zuse header and boundaries. It assumes valid, locally generated frames and is only for measurement.

Across six file slices in two orders, **zhuff decoded 8.04–9.93× as fast as this general-purpose Rust reader**. The control reused the tree after warmup. Both sides checked output bytes against the source. Each ratio divides the median external time by the median zhuff time over 16 measured rounds. [Forward](../docs/samples/huffman/A.txt) · [Reverse](../docs/samples/huffman/B.txt). Run `python3 scripts/huffman.py` to recalculate.

For a complete eight-bit codebook, the strongest simple control is to reverse each input byte’s bits in Rust. It achieved the same output, and zhuff reached only 0.76–0.99× its speed on 256–131,072 bytes. There is no size reduction in the eight-bit payload. For existing Zstandard data, keep the compatible HUF decoder. For a new format, include framing overhead, compression ratio and encoding time. The same-frame measurement does not establish a general compression advantage.
