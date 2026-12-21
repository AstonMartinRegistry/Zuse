# Any-literal search

A boolean byte query asks whether a row contains at least one exact substring from a reusable dictionary. Pattern order, overlapping occurrence counts, offsets, regular expressions and Unicode normalization are outside this contract.

## Source observations

- memchr 2.8.4 (Unlicense OR MIT), `src/arch/all/packedpair/mod.rs`, `Pair::with_ranker`, selects two discriminating byte positions. `src/memmem/searcher.rs` selects target-specific acceleration or a Two-Way fallback.
- aho-corasick 1.1.5 (Unlicense OR MIT), `src/util/prefilter.rs`, `Builder::build`, considers memmem, packed, start-byte and rare-byte filters. `src/packed/api.rs` combines Teddy with Rabin–Karp for short inputs.

Zuse's [PairSet](../../../../src/search_candidate.rs) independently selects one adjacent pair per pattern, preferring unused entries then lower estimated frequency. A 65,536-byte head table maps a pair to a chain of exact checks with pattern-specific back offsets. Four consecutive pair probes share one rejection branch. A common first byte enables one upstream memchr skip. Full byte verification handles collisions and binary data. All candidate logic uses safe Rust.

Compile once for 1–255 literals, 2–128 bytes each. Reject unsupported sets. Dense pair collisions can cost a scan of every pattern at each byte. A long record, frequent anchors, or tight memory budget can favor another matcher. Keep a single Finder for one literal. Index construction and heap allocation are excluded from these repeated-use trials.

## Reproduce

From this directory, run

```sh
cargo test --locked --release
cargo run --locked --release -- check ../../coverage/api
target/release/phase3-search 9923 ../../coverage/api > /tmp/search-9923.csv
```

The optional second argument uses the six original forward and reverse CSV traces from the [multi-literal study](../../router/multi/). The first 4 and 16 patterns match the original order. Changing seeds changes synthetic rows only. The tags set shares a leading delimiter. Mixed uses unrelated dictionary words. Dense repeats partial matches. Each synthetic corpus has 2,048 records with an insertion every fifth row. The natural hits are retained.

Every enabled method must agree per row with an independent byte-window scan before timing. Searchers are prebuilt. Controls include sequential Finders, default Aho-Corasick, the packed searcher when supported, brute force and an explicit memchr delimiter loop when applicable. Each method warms up, then executes in four complete rotations with alternating directions. Compare median within-round ratios of control time to PairSet time for the same case and dictionary size. Compare against each control, including the fastest, and report losing cases.

## Second generation

The new `adaptive` column value identifies AdaptiveSet. It routes 1–4 patterns to aho-corasick's packed searcher if supported and otherwise uses PairSet. This cutoff was selected using earlier timings. The reused trace splits now include 5 and 8 patterns to expose the crossover. An additional adversarial corpus repeats 16 consecutive a bytes and a delimiter, while all 16 queries require 17–32 a bytes. Every indexed pair collides, no query matches and all methods see the same bytes. Compare both `adaptive` and `pair_set` against the fastest independent control. Packed-path performance belongs to aho-corasick.

## Third generation

The experimental public entry point is `AdaptiveSet`. PairSet is internal. Generation three uses a packed aho-corasick searcher through eight patterns if supported. For any other set, the index builder checks whether any selected pair key is shared. On a collision it discards the pair table and builds the upstream Aho-Corasick automaton. This preserves the original boolean contract without long verification chains. Keep setup outside the repeated search loop.

Two additional independent controls now participate. Method `daachorse` uses daachorse 5.1.0 on every workload. Method `shift` is a safe word-parallel boolean scan when all pattern lengths fit within 64 bits in total. The 9- and 12-pattern trace splits probe the new cutoff. Exclude both `pair_set` and `adaptive` when identifying the fastest independent control. The raw pair-set trials intentionally retain the collision cost as a diagnostic. See [review](REVIEW.md).

## Fourth generation used in the packaged results

The nine-pattern pilot lost to packed search, while twelve patterns won on both trace orders. Through eleven patterns the implementation now requests packed search when available. The final workloads add ten and eleven patterns. Nine to eleven are close to parity on this machine. The independent daachorse control leads the other alternatives at sixteen patterns on the traces. Both trace orders reuse the same records across seeds. Only the synthetic data varies with seed.
