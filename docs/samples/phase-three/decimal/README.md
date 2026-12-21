# Unsigned integers with a newline

[append_u32_lines](../../../../src/decimal_candidate.rs) appends base-ten digits and a single LF per u32 to a caller's String. It uses a 4,000-byte generated table of digit triples with LF. A final copy handles small values and the delimiter together. No signing, padding, quoting or file output. See the [source study](../numeric-review.md).

Each trace concatenates the 12 forward or reverse [timing files](../../coverage/api/). Column three holds small round numbers, column four holds timings. Synthetic cases include eight single digits and batches of 16,384 values of different widths. Capacity is available before timing. After one warmup, 24 rounds vary the order of the five writers. Each writer clears and refills the same String and must match Rust writeln output. The lexical control includes safe conversion of the decimal bytes to str. The direct itoap control wins among these four alternatives on both traces.

Run from this directory with a release toolchain.

```sh
cargo test --release --locked
cargo run --release --locked -- 8832 > /tmp/8832.csv
cargo run --release --locked -- 1859 > /tmp/1859.csv
```

Use itoap for comparison on every new input. The measured advantage on round numbers disappears for broad u32 values. The unit test covers decimal boundaries, the first 100,000 values, 100,000 dispersed values, empty input, repeated calls and an existing Unicode prefix.
