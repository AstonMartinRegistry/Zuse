"""Implementation notes keyed by the exact measured workload in docs/ROUTER.md."""

RECIPES = {}


def add(area, method, key, signals, change, verify, *workloads):
    for workload in workloads:
        if workload in RECIPES:
            raise ValueError(workload)
        RECIPES[workload] = dict(area=area, method=method, operation=key,
                                 signals=signals.split(), change=change, verify=verify)


add("build", "cargo", "release-profile", "Cargo.toml profile.release lto codegen-units",
    'Compare the existing release profile with cargo --config \'profile.release.lto="thin"\' build --release in a separate target directory. Preserve package, target and features.',
    "Compare identical outputs, runtime, rebuild time and executable size on the deployment CPU.",
    "Build · Release profile for parsing")
add("systems", "zuse-feature", "record-reuse", "format!( .to_uppercase( .entry( .to_owned() .to_string()",
    "Use zsystem::RecordBuffers for space-separated records, itoa::push for numbers and zsystem::increment for recurring string keys. Compare against the existing implementation.",
    "Compare record bytes, Unicode, empty fields, duplicate counts, overflow behavior, peak memory and high-cardinality inputs.",
    "Memory · Repeated numbered records")
add("systems", "std", "buffer-reuse", "Vec::with_capacity vec![ Vec::new resize clear",
    "Move storage outside the request loop. Clear and refill only after the last consumer releases the buffer. Bound retained capacity.",
    "Compare response bytes, zero-length requests, peak RSS and retained memory after a burst.",
    "Memory · Reuse response buffers")
add("crates", "patch", "deflate-memory", "miniz_oxide CompressionLevel DeflateEncoder",
    "In an isolated checkout of miniz_oxide 7600725 test the zminiz slim patch, then the stream patch for level 1.",
    "Check output, wraparound, level transitions, reset and per-stream resident memory.",
    "Memory · Level 1 DEFLATE streams")
add("systems", "standalone", "morton-encoding", "spread10 morton Morton",
    "Keep Rust shifts and masks unless the zray table wins with deployment flags including index construction.",
    "Compare encoded keys and full query results with a direct scan, including index construction.",
    "Spatial · Morton encoding")
add("algorithms", "standalone", "line-reading", "read_until read_line .lines( BufReader",
    "Try zuse-byte-lines ByteLines::new(reader, limit) and process borrowed records with visit. Keep the same reader across WouldBlock.",
    "Compare line terminators, invalid bytes, oversized records, split CRLF, EOF and retry behavior.",
    "I/O · Warm lines, 64 KiB buffer", "I/O · Registry lines, 128-byte buffer")
add("algorithms", "dependency", "line-reading", "read_until read_line .lines( BufReader",
    "For tiny buffers compare bstr::io::BufReadExt::for_byte_line with the existing reader when its line semantics fit.",
    "Check CRLF, EOF, size bounds and blocking behavior on the actual reader.",
    "I/O · Registry lines, 7-byte buffer")
add("systems", "existing-api", "fragmented-reads", "BytesMut::new BytesMut::with_capacity split_to",
    "Try BytesMut::with_capacity(4096) on the first nonempty read. Split complete frames and reuse the remainder.",
    "Check incomplete frames, maximum length, empty reads and memory across idle connections.",
    "I/O · Fragmented messages")
add("crates", "zuse-feature", "typed-json", "serde_json::from_slice",
    "For benchmark_if_compatible, automatically trial zjson-parse on hot typed text records using zuse::zjson_parse::from_slice. For reverify_backend, keep stock pending backend verification.",
    "Reuse matching backend checks. Verify resolved features, borrowing, errors and offsets, malformed and multilingual inputs, numeric controls and repeatable gains on independent application data.",
    "JSON · Typed text records")
add("crates", "keep", "typed-json", "serde_json::from_slice serde_json::from_str",
    "Keep the installed serde_json for numeric arrays unless a full-application test confirms a gain.",
    "Check numeric boundaries, precision and malformed arrays in the actual release binary.",
    "JSON · Integer arrays")
add("crates", "dependency", "json-paths", "serde_json::Value .pointer( .pointer_mut(",
    "When input may be mutated and borrowed, try simd_json::to_borrowed_value. Include copying and buffer setup.",
    "Check escaped keys, object ownership, duplicate keys and numeric representations.",
    "JSON · Borrowed dynamic reads")
add("crates", "zuse-feature", "json-paths", "serde_json::Value .pointer( .pointer_mut(",
    "For runtime paths enable zjson and try zuse::zjson::resolve or resolve_mut. Compare preparing reused paths once.",
    "Compare missing paths, escaping, array indices and the final mutated document.",
    "JSON · Owned dynamic paths")
add("algorithms", "dependency", "full-sort", "sort_by_key sort_by_cached_key sort_by(",
    "Compare voracious_radix_sort for full stable ordering on unsigned keys. Include scratch and key extraction.",
    "Compare complete order including ties, sorted inputs, duplicate keys and extrema.",
    "Sorting · Full stable u32 key sort")
add("algorithms", "dependency", "pagination", "sort_by_key sort_unstable sort_by( .take( top_k",
    "For a shallow top-k, rank (key, original_index) with itertools::Itertools::k_smallest_relaxed. Cap offset plus limit at input length and skip the offset.",
    "Compare every returned index with a stable sort on ties, empty pages and deep offsets.",
    "Sorting · First 50 of 50,000 u64 keys")
add("algorithms", "std", "pagination", "sort_by_key sort_unstable sort_by( .skip( select_nth_unstable",
    "Partition (key, original_index) at the two page boundaries with select_nth_unstable. Guard empty and end indices. Sort only the returned window.",
    "Compare exact indices with stable sorting at both ends, including overflowing page limits.",
    "Sorting · Offset 45,000 of 50,000")
add("algorithms", "zuse", "pagination", "sort_by_key sort_unstable sort_by( .take( top_k",
    "For read-only rows test zuse::sort::page_by(rows, offset, limit, compare) and consume its indices in order.",
    "Check comparator consistency, ties, outliers, invalid offsets and scratch memory.",
    "Sorting · Small stable page")
add("algorithms", "std", "percentiles", ".sort( sort_unstable select_nth_unstable percentile quantile",
    "Select the median first, then partition only the subranges containing the remaining exact ranks. Compare zuse::stats::nth_many_u32 on u32 samples. When the same batch also needs stable top indices, try zuse::zstats::percentiles_with_top only for nearest-rank percentiles.",
    "Guard empty samples and out-of-bounds ranks before calling Zuse. Preserve rank order, duplicates and rounding.",
    "Statistics · Three latency percentiles")
add("algorithms", "zuse", "percentiles", ".sort( sort_unstable select_nth_unstable percentile quantile",
    "For many exact u32 ranks on compact values test zuse::stats::nth_many_u32 on the original slice and zero-based ranks.",
    "Compare against sorted values. Include wide ranges, outliers, duplicate ranks and allocation cost.",
    "Statistics · 128 narrow integer ranks")
add("crates", "dependency", "literal-search", ".find( .contains( memmem::find",
    "Construct a memchr::memmem::Finder once per literal outside the row loop. Search byte slices and preserve first-match offsets.",
    "Check empty and overlapping matches, UTF-8 boundaries, near misses and batch setup costs.",
    "Text · One literal across 2,048 lines")
add("crates", "dependency", "multi-search", ".contains( .any( AhoCorasick",
    "For any-match tests reuse a short list of memchr Finders, likely hits first. For larger sets compare one prebuilt aho_corasick::AhoCorasick.",
    "Check boolean results, pattern order, overlaps, misses and construction cost. Returning all matches is a different workload.",
    "Text · Any of four fixed literals", "Text · Any of 16 fixed literals")
add("crates", "dependency", "utf8", "from_utf8 is_ascii",
    "For a boolean check on short fields, try smoothutf8::verify. Skip validation if the input is already a Rust string.",
    "Check invalid and truncated sequences, multilingual field lengths and an is_ascii shortcut. Preserve APIs requiring error positions.",
    "Text · Boolean UTF-8 checks on short path fields")
add("crates", "dependency", "utf8", "from_utf8 is_ascii",
    "Compare simdutf8::compat::from_utf8 on complete buffers when its error type fits the caller.",
    "Compare valid_up_to and error_len on invalid first and last bytes, truncation and mixed scripts.",
    "Text · UTF-8 validation on warm files")
add("crates", "keep", "utf8", "from_utf8 is_ascii",
    "Keep std::str::from_utf8 for tiny fields or frequent early errors. Verify against measured input lengths.",
    "Compare both error details and time to reject invalid data.",
    "Text · 32-byte UTF-8 validation")
add("crates", "dependency", "integer-format", "write!( writeln!( .to_string( format!(",
    "Create itoa::Buffer outside the loop and push_str the formatted decimal into the existing String. Preserve separators.",
    "Check exact output for zero, extrema, signs and newlines. Keep formatting flags when required.",
    "Text · Decimal samples into a reused String", "Text · Append u32 to String")
add("algorithms", "dependency", "key-counts", "HashMap .entry( .to_owned(",
    "Compare hashbrown::HashMap::entry_ref with a borrowed str, allocating an owned key only on first insertion. Match hasher and capacity.",
    "Compare counts and memory on repeated and all-unique keys. Check whether the public map type can change.",
    "Text · Repeated string keys")
add("algorithms", "std", "key-counts", "HashMap .entry( .to_owned(",
    "For HashMap<String, _> try get_mut with a borrowed str on hits and insert a newly owned string on misses.",
    "Compare the complete map and measure extra probes on predominantly unique keys.",
    "Text · Count registry keys")
add("crates", "patch", "identifier-case", "heck:: to_snake_case to_upper_camel_case",
    "Isolate the ztext case conversion change against the measured heck version and keep other text transformations unchanged.",
    "Compare boundaries, acronyms, digits and Unicode case expansion.",
    "Text · Identifier case")
add("crates", "patch", "peg", "pest:: pest_derive",
    "Test the two zpeg patches in order at the pest 2.9.7 workspace root to defer diagnostic work.",
    "Compare parse trees, exact errors and positions on valid and invalid inputs.",
    "Parsing · Valid JSON or TOML grammars")
add("crates", "dependency", "glob", "glob:: Pattern::new GlobSet",
    "Compile compatible rules once with globset::GlobSetBuilder and reuse the output vector with matches_into.",
    "Compare all rule IDs per path, including braces, non-ASCII wildcards, separators and hidden names.",
    "Paths · All matching IDs for 32 patterns")
add("algorithms", "std", "glob", "glob:: Pattern::new GlobSet",
    "If the pattern is exactly a fixed case-sensitive suffix with unrestricted leading wildcard, prefer str::ends_with. Compare zuse::zglob::Pattern for runtime rules.",
    "Check dots, empty paths, separators, case and non-UTF-8 paths before narrowing the input type.",
    "Paths · One .rs suffix rule")
add("algorithms", "std", "glob", "glob:: Pattern::new GlobSet",
    "For fixed text surrounded by unrestricted stars prefer str::contains. Compare a reused zuse::zglob::Pattern for runtime rules on the same string representation.",
    "Confirm both stars can cross separators and the literal has no other wildcard syntax.",
    "Paths · Single fixed substring")
add("crates", "patch", "glob", "glob:: Pattern::new",
    "Test both zglob patches in order on glob 0.3.4. Measure pattern matching and traversal separately.",
    "Compare separators, dots, terminal stars, Unicode and platform behavior.",
    "Paths · Match existing paths")
add("crates", "patch", "embedding", "mean_pool attention_mask",
    "On the documented TEI revision test the three zembed patches for short CPU BERT mean-pooled requests.",
    "Verify per-request masks, positions, raw outputs, mixed lengths and batch isolation.",
    "Inference · MiniLM on CPU")
add("systems", "std", "pagination", "sort_unstable_by sort_by_key .skip(",
    "Filter first, partition to the requested page or ranks, then order just the visible records. Keep the endpoint response contract.",
    "Compare serialized responses, ties, rare filters, deep pages and tail latency.",
    "Web · Ordered pages and ranks")
add("systems", "existing-api", "event-loop", "tokio::spawn spawn_blocking block_in_place",
    "Move profiled CPU work off the Tokio event loop. Bound workers and pending work and preserve backpressure.",
    "Measure p99 and throughput under saturation. Test cancellation, shutdown, errors and ordering.",
    "Async · CPU work on a Tokio loop")
add("crates", "patch", "normalization", ".nfc( .nfkc( unicode_normalization",
    "Test the zunicode patch and matching Unicode data on the pinned normalization version. Preserve the normalization form.",
    "Check conformance, combining marks, Hangul and unchanged input. Reject mismatched Unicode data.",
    "Text · Normalize Unicode")
add("crates", "patch", "tokenization", "tokenizers:: encode_fast WordPiece",
    "Check model and installed tokenizer version against ztoken. Benchmark the upstream upgrade separately from the IDs-only changes.",
    "Compare complete IDs, special tokens, punctuation, truncation and multilingual inputs. Keep offset-producing paths unchanged.",
    "Text · Warm WordPiece IDs")
add("systems", "dependency", "allocator", "global_allocator Vec::with_capacity vec![",
    "Test buffer reuse first. With explicit approval compare mimalloc in an isolated executable while retaining the same reuse policy.",
    "Measure peak RSS, retained memory, cold start, tail latency and concurrent allocation behavior.",
    "Memory · 24 queued responses")
add("crates", "dependency", "base64-encode", "base64:: encode_slice",
    "Compare base64_simd::STANDARD.encode with the same padded alphabet and a reused output slice via Out::from_slice.",
    "Check exact bytes, padding, empty and short inputs, and destination capacity.",
    "Encoding · Padded Base64")
add("crates", "dependency", "base64-decode", "base64:: decode_slice",
    "Compare base64_simd::STANDARD.decode into reused storage and consume only the returned bytes.",
    "Compare errors, padding, invalid trailing bits and undersized buffers. Preserve failure behavior.",
    "Decoding · Padded Base64")
add("crates", "dependency", "jpeg", "into_rgba8 to_rgba8 JpegDecoder",
    "Compare zuse::zimage::jpeg_rgba with explicit limits or request RGBA directly from zune-jpeg. Preserve decoder settings, error handling and input limits.",
    "Compare every pixel, dimensions, alpha, grayscale, subsampling and malformed inputs.",
    "Image · JPEG to owned RGBA8")
add("crates", "dependency", "lz4", "lz4:: lz4_flex:: decompress_into",
    "Compare lz4::block::decompress_to_buffer and lz4_flex::block::decompress_into on identical blocks with known output limits. Only lz4_flex ships through zlz4.",
    "Verify capacity limits and malformed blocks. Keep frame and dictionary handling separate.",
    "Compression · Warm raw LZ4 blocks")
add("crates", "dependency", "huffman", "zstd:: ruzstd:: Zstandard",
    "Compare zstd with ruzstd on identical Zstandard frames if native dependencies are acceptable. Preserve the existing wire format.",
    "Check round trips, dictionaries, truncated input, size limits, memory and full-frame throughput.",
    "Compression · Zstandard frames")

add("algorithms", "zuse-feature", "byte-sort", "sort_unstable .sort( radix_sort voracious_sort",
    "Compare append_sorted_bytes against a copied sorted row and the fastest compatible radix sorter. Reuse the destination.",
    "Check empty, random, reversed, interrupted runs, destination prefixes and row lengths around cutoffs.",
    "Sorting · Clustered byte rows")
add("crates", "zuse-feature", "utf8", "from_utf8 is_ascii smoothutf8::verify",
    "Compare verify_field for complete boolean checks on mostly ASCII data. Keep diagnostics on their existing path.",
    "Match standard validation including overlong, truncated and multilingual fields. Skip already valid strings.",
    "Text · Short ASCII validation")
add("crates", "zuse-feature", "integer-format", "write!( writeln!( .to_string( itoap:: itoa::",
    "Compare append_u32_lines with itoap when each u32 ends in LF.",
    "Compare output bytes for zeros, decimal boundaries, u32::MAX, mixed values and nonempty buffers.",
    "Text · Decimal lines with LF")
add("crates", "zuse-feature", "multi-search", ".contains( .any( AhoCorasick daachorse::",
    "Build AdaptiveSet once. Preserve the existing matcher on unsupported dictionaries.",
    "Check exact byte hits, misses, duplicates, collisions and construction cost. Exclude offsets and counts.",
    "Text · Reusable boolean dictionary")
add("algorithms", "zuse-feature", "percentiles", "select_nth_unstable percentile quantile sort_unstable",
    "Combine nearest-rank percentiles and stable top indices from one u32 batch with percentiles_with_top.",
    "Check ties, empty inputs, outliers and wide ranges against tuned selection.",
    "Statistics · Percentiles and top rows together")
