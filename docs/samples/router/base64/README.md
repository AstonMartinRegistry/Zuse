# Standard padded Base64, preallocated byte slices

ARM64 Mac, rustc 1.100.1, release defaults, no native CPU flags. Zuse input commit f65b0def8f9a4d0f4ec9440bd16c8118e246d07f. The 24 API trace CSVs are read in filename order and concatenated as bytes. Per seed and message size, xorshift64 selects windows with replacement at random byte offsets. Window contents can cross records. Each method sees the same precomputed sequence. Use a different seed to change offsets.

```sh
cargo build --locked --release
api="../../coverage/api"
for s in 4138 90371; do target/release/hunt-base64 "$api" "$s" > "$s.csv"; done
python3 -B report.py
```

One timing covers a batch of count messages, about 256 KiB of raw data. Bytes denotes raw message length even for decode. Use exact-sized, reused output slices and the standard padded alphabet for all three. No in-place or forgiving decoding. Each method must return the correct length. The entire output is compared to base64 0.23.1 encoding or original bytes after every timed call. Reads, fixture generation, allocation, output reset and final byte comparison are untimed. All six method orders rotate four times after six warmups. The report gives median paired baseline time divided by SIMD time, and SIMD wins out of 24.

Additional parity checks cover binary inputs of lengths 0–1024, one invalid byte per nonempty encoded input, and 15 malformed examples including bad trailing bits, whitespace and incorrect padding. No claim of identical error variants, failure buffer contents or behavior for buffers of insufficient capacity. Tests exercise safe public methods and do not audit internal unsafe code. Published dependencies reviewed for build scripts and procedural macros before compiling offline. None found. No conclusion for URL-safe, unpadded, streaming or allocating APIs or different CPU architectures.

## Separate build

[Third run](confirm.csv) uses seed 332541 in a fresh build on the same Mac. Run `target/release/hunt-base64 ../../coverage/api 332541` after building. For 1,024, 4,096 and 65,536 raw bytes, median paired ratios against 0.23.1 were 2.949×, 2.961× and 2.957× encoding and 2.296×, 2.292× and 2.272× decoding. These tests use different windows of the same source files. Confirm in the target application.
