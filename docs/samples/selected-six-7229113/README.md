# Zuse 0.1.0-alpha.3 performance review

[Candidate 7229113](https://github.com/bleuclid/zuse/commit/7229113188643837840090f6d60ebf3d2fd2e7cc) · Apple Silicon and Linux EC2 c7i.4xlarge · [Previous run](../selected-six-2715a6f/)

## Six original applications

Automatic selection delivered **1.49550×** stock Rust, equivalent to **33.1% less elapsed time** on a geometric-mean basis. The previous score was 1.49386×. The new 95% paired bootstrap interval of 1.49283–1.49937× covers the earlier point estimate. There is no evidence here of a meaningful overall change or a sustained 1.50× result. The manually combined build reached 1.49727×. Automatic versus manual was 0.99881× with interval 0.99675–1.00150×. The automatic cycle ratio was 1.63387×, a separate metric.

| Workload | Prior automatic | Fresh automatic | Fresh manual | Automatic choice |
|---|---:|---:|---:|---|
| Allocation | 1.491 | 1.483 | 1.486 | Record reuse |
| Ray queries | 1.168 | 1.164 | 1.161 | Existing implementation |
| Classic Rust | 1.456 | 1.468 | 1.468 | Existing implementation |
| Generics | 1.147 | 1.143 | 1.143 | Existing implementation |
| Huffman | 1.097 | 1.111 | 1.113 | Direct |
| HTTP | 3.484 | 3.481 | 3.496 | Existing implementation |

The ratios use the archived stock program as baseline. The private suite at dd940a5 used the candidate selector and packaged zsystem. All four optimized builds passed 106 tests apiece. Six configurations × six programs × 12 balanced rounds produced 432 measurements. The [validator](report.py) checked output checksums, stock and selected executable hashes, order balance, paired-v2 decisions and request counts. The suite uses the geometric mean of six ratios of medians, with 5,000 within-program bootstrap resamples. Intervals exclude machine and build variation. [Full results](results.txt) · [Prior protocol](../selected-six-2715a6f/METHODS.md)

The automatic build gained 2.51% against static Zuse and 1.34% against forced routing. HTTP was 0.77% slower than forced routing. Standalone kernel and HTTP experiments below have different baselines. Their gains cannot be added to this result.

## Component measurements

This table preserves the results for candidate 7229113. For subsequent measurements see [BERT and MiniLM with 1.0.0 punctuation](../../../ztoken/#comparison-with-tokenizers-100) and [hashbrown and zio on Apple Silicon](../router/matched-f5a22f8/). Those component tests are separate from the six-application score.

**RC** means fresh measurements using the checked-out candidate code or its patch. **Replay** means fresh timing of an existing external or research binary, without proof it was rebuilt from this commit. **Archive** means recomputation of historical data only. These distinctions apply to the individual rows, even where timings agree. No universal thresholds were assumed.

| Optimization and comparison | Previous | Sweep | Evidence and limits |
|---|---|---|---|
| zbuild ThinLTO vs Cargo defaults | 1.225× | 1.220× | Replay · nom_parse, 12 pairs, checksum checked |
| zsort vs stable sort_by_key | 5.84–5.90× | 6.22–6.23× | RC Mac · random keys, nine cases per seed |
| Numeric page selection in HTTP | 13.6% fewer cycles | 13.6% historical | Archive · 1.15729× hybrid at fixed layout. RC passed a separate 12,000-page correctness test. No fresh isolated cycle measurement |
| Routed byte sort vs voracious_radix_sort | 3.905–3.974× | 3.909–3.954× | RC Mac · 83-byte runs, 72/72 wins |
| zstats vs median-first Rust selection | 1.09–1.13× | 1.119–1.144× | RC Linux · p50/95/99, two 16,384-value traces, 47/48 wins |
| zstats vs full unstable sort | 7.73–7.84× | 13.45–13.77× | RC Mac · 128 ranks among 300,001 values spanning 4,096 possibilities. Treat as platform-specific |
| Dashboard vs tuned Rust | 1.117–1.118× | 1.121–1.137× | RC Mac · 24,576 rows and 64 keys. Wide values lost at 0.981–0.982× |
| ztext snake case vs heck | 3.22× | 3.227× | Replay · 160,909 Python identifiers. Smaller corpus reached 3.00× |
| Routed UTF-8 vs smoothutf8 | 1.221–1.234× | 1.324–1.383× | RC Mac · short ASCII fields |
| Routed search vs daachorse | 1.165–1.171× | 1.144–1.157× | RC Mac · 16 patterns, 68/72 wins |
| Routed decimal vs itoap | 0.983–1.043× | 1.049–1.056× | RC Mac · small integers, 65/72 wins. Retain fallback |
| zmap vs owned String entry | 1.15× | 1.174× | RC Linux · ten books converted to one token per line with awk. Adapted input preparation |
| zio vs read_until | 2.00× | 1.952× | RC Linux · five warm files, 64 KiB buffers, bounded API |
| zpeg vs pest | 1.44–1.45× JSON, 1.27–1.28× TOML | 1.38–1.42× JSON, 1.266–1.269× TOML | Replay · two corpus splits, default diagnostics |
| Typed zjson vs serde_json | 1.321–1.323× | 1.333–1.339× | RC Linux · 100 issue records matched, 48/48 pairs |
| Dynamic zjson vs serde_json | 1.50–1.53× | 1.511–1.514× reads, 1.500–1.507× edits | RC Linux · nine documents, both features compiled. Stock parser plus dynamic helper. No stacked parser speedup inferred |
| zglob vs glob | 4.34× | 4.55–4.60× | Replay · mixed patterns, two splits |
| zimage vs image | 1.174–1.182× | 1.163–1.166× | RC Mac · grayscale JPEG, 257×193 |
| zunicode vs unicode-normalization | 2.25× NFC, 2.31× NFKC | 2.478× NFC, 2.546× NFKC | RC Linux · stock and patch rebuilt together, 31 inputs, eight rounds, matching output hashes. Initial mismatched cached control yielded lower ratios and is excluded |
| ztoken vs tokenizers 1.0.0 | 3.62–3.63× BERT, 2.89–2.90× MiniLM | 3.609× and 2.892× | Replay · one order study per model, six alternating pairs per file across 36 inputs, warm IDs. Full development stack including upstream work and legacy punctuation rules |
| zminiz vs miniz_oxide | 38.5% less memory | 38.5% less touched memory | Replay · 312.1 to 191.9 KiB per stream at level 1 after reset. Active memory can rise when switching levels |
| zembed vs TEI | 1.35× and 1.49× | 1.371× and 1.483× | Replay · short prose and paragraphs, 72 byte-identical vectors each |
| zhuff vs bitstream-io | 8.04–9.93× | 8.23–10.03× | RC Linux · six raw file slices, same frames, two orders. No claim against Zstandard HUF |
| zsystem vs stock allocation | 1.317× full, 3.27–3.35× example | 1.329× full, 3.354–3.371× example | RC Mac · 11/12 full wins on suite 9d0b048, all checksums matched. Example won 20/20 |
| mimalloc vs System | 3.52× | 3.74× | Replay · warm 24-response fixture, 30.02 to 8.03 ms. Peak memory rose from 11,196 to 18,806 KiB |
| bytes preallocation vs empty | 2.91–3.15× | 2.91–3.14× | Replay · fragmented input, four files, eight paired rounds |
| zray lookup vs shifts and masks | 1.023–1.030× | **0.978× default, 1.025× native** | RC Linux · patch reversed for control, 28 cases each, all reported 2,048/2,048 matching answers. Default worst case 0.772×. Avoid a blanket gain |
| zweb vs full sorting | 2.04× combined, 1.80× page | **1.525× and 1.462×** | Replay · 10 paired rounds across five arms, 100,000 requests and matching digests. Rebuild and retest in isolation before using prior figures |
| zasync vs inline CPU work | 15.37 to 1.04 ms p99 | **14.07 to 1.26 ms p99** | Replay · eight streams, pooled nearest-rank p99, 600 probes per arm. Throughput fell 1.63% |

## How to verify the numbers

From the repository root run

```sh
python3 docs/samples/selected-six-7229113/report.py
python3 docs/samples/selected-six-7229113/systems.py
```

The first command recomputes the [six-program results](results.txt) from the [432 timings](ec2/) and the four recorded selection decisions. It checks the hashes of the selected binaries against the measured alternatives. The second checks the ray, HTTP and async comparisons. Both commands analyze saved data. A full application rebuild requires the private suite and its fixtures.

Supplemental jobs ran after the six-program comparison on separate pinned CPUs sharing the same host. The web and async results use existing test binaries. The throughput difference from the earlier HTTP run cannot be attributed to a change in Zuse source. For ray queries the control reverses the table patch in the candidate. Each profile covers 28 cases using two runs per arm in opposite order.

The remaining component entries summarize the review. The repository retains the original studies under each component. Some input corpora and external harnesses are held separately. These measurements do not certify all Crate Map entries or guarantee a speedup on a different workload.
