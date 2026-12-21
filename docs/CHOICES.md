# Existing options and Zuse experiments

Start with the operation that costs time in your application. Compare your current implementation with the established option, then test the Zuse candidate against both. If you already use the established option, the first gain may already be in your application.

## Memory allocation

**Try [mimalloc](https://github.com/purpleprotocol/mimalloc_rust) when a service repeatedly allocates and frees large response buffers.** In a Linux file-serving simulation with 24 queued responses, median warm time on one reserved input fell from 35.43 ms with Rust System to 10.06 ms with mimalloc. On a different four-buffer workload the medians were 2.19 and 2.16 ms. These are repeated local reads with CRC checks and a warm file cache. They do not predict general server throughput.

Memory can change the decision. In a broader comparison of the same allocator versions, mimalloc won 399 of 412 warm timing pairs. Its median paired peak RSS exceeded 1.25× System in 36 of 54 test configurations. The test configurations include repeat studies of similar traffic patterns.

For an isolated application build, use the tested dependency configuration below. Check platform support and the existing allocator first. Changing the global allocator affects the whole process and needs explicit approval. Leave library consumers in control.

```toml
[dependencies]
mimalloc = { version = "=0.1.52", default-features = false }
```

```rust
#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;
```

Rebuild the original and candidate with the same profile. Measure steady traffic, sudden changes in buffer size, tail latency, peak RSS and memory retained after the burst. Keep the original if the change fails the project's safety or resource checks.

**Zuse status** — [zalloc](../zalloc/) remains experimental. An earlier version won a nine-workload comparison but could hang during a fork. A guarded patch resolved the reproduced hangs but lost on several workloads. Reusing existing response buffers improved System by 3.12× and the guarded candidate by 2.12× against fresh allocation. With [equal reuse](samples/reuse.txt) the candidate delivered 0.934× mimalloc across eight file workloads. Keep testing against the faster verified option for each workload.

## BERT tokenization

**Start with [tokenizers 1.0.0](https://docs.rs/crate/tokenizers/1.0.0)** for new ID-only benchmarks. Compare the [three-patch development stack](../ztoken/#comparison-with-tokenizers-100) only when the model and output requirements match.

**For applications pinned to [tokenizers 0.23.2](https://docs.rs/tokenizers/0.23.2/tokenizers/tokenizer/struct.TokenizerImpl.html#method.encode_fast).** Load the tokenizer once when the process handles multiple requests. Test `encode_fast` for ID-only callers. Keep `encode` if callers use offsets for highlighting. Verify IDs, special tokens and punctuation on the exact model. Time model loading and repeated calls separately.

**Zuse status** — [ztoken](../ztoken/) now has an opt-in compatibility table that passed the tested punctuation cases. The development API still lacks native offsets. A separate experimental WordPiece loader reduced median load time from 24.75 to 11.02 ms on a reserved sample against 0.23.2, but repeated single-row calls lost up to about 10% of throughput. The loader is a research result, separate from the packaged patch. Neither qualifies as a general replacement.

## Fragmented network reads

**Try [BytesMut::with_capacity](https://docs.rs/bytes/latest/bytes/struct.BytesMut.html#method.with_capacity) on the first nonempty read.** With bytes 1.12.2, constructing a 4 KiB buffer at that point and using `split_to` and `freeze` produced 2.91–3.15× the throughput of starting with an empty buffer. Four local framed-file workloads used 1–57 byte fragments and a 32-message queue. An existing eager 8 KiB buffer was slightly faster, so keep it for busy connections. Try copying when a small retained message keeps a large allocation alive.

**Zuse status** — The [tested blocking example](../zio/fragmented.rs) uses bytes 1.12.2 directly. It rejects lengths over 1 MiB, keeps at most 32 recent messages and treats WouldBlock as terminal. The preallocation timings above refer to the earlier workload. The example requires a separate bytes dependency.

## Huffman decoding

**For a custom format, compare optimized table decoders.** The [Zstandard 1.5.7 Huffman implementation](https://github.com/facebook/zstd/blob/v1.5.7/lib/common/huf.h) beat zhuff on all five initial real files and the independent real-file checks. HUF is an internal component. It cannot read zhuff frames. If the format is fixed, keep a compatible decoder. If the format can change, measure the complete codec, encoded size and migration cost.

**Zuse status** — [zhuff](../zhuff/) beat a bit-at-a-time reader on matching frames. On the first five files, zhuff achieved 77–92% of HUF's decoding throughput using each codec's own format. This comparison excluded file I/O and Zstandard's LZ stage.

## How to read the results

All figures are workload-specific Linux x86-64 experiments. The allocator comparison used eight alternating pairs with fresh processes. The buffer tests used eight pairs per input. The tokenizer study used two BERT models with a warm filesystem cache. The Huffman comparison used 12 alternating pairs per file and repeated with reversed file order. Reproduce results on your own hardware before adopting a change. See the [agent instruction](../OPTIMIZE.md) for acceptance criteria.
