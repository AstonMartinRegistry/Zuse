![Crates](../art/crates.svg)

# zstd · Zstandard compression

**Third-party crate**　 /　 [Rust bindings](https://crates.io/crates/zstd)　 /　 [Zstandard](https://github.com/facebook/zstd)

**When to use it**

Use the zstd crate for Zstandard frames. Keep the matching decoder for other formats.

For compressed logs, backups or network payloads, benchmark full frames with representative data. Compare compressed size, CPU time and peak memory. Zuse does not add a compression dependency to your project.

## What we measured

Zstandard 1.5.7’s internal HUF decoder reached **1.12–1.26×** the decoding throughput of [zhuff](../zhuff/) across six file slices. Both encoders started with the same source bytes and produced different compressed formats. The Rust zstd crate exposes Zstandard decoding at the frame level. The measured ratio applies only to the internal Huffman stage and excludes file I/O and the LZ stage.

[Raw timings](../docs/samples/lane.txt) · [Format compatibility](../docs/CHOICES.md#huffman-decoding)

Run `python3 scripts/huffman.py` from the repository root. The final six results divide the median experimental decoder time by the median HUF time over 12 rounds per input.
