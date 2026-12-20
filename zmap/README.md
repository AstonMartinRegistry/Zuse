![Algorithms](../art/algorithms.svg)

# zmap · String aggregation

**Standalone crate**　 /　 [Index](../docs/INDEX.md)　 /　 [Verification](../docs/VERIFY.md)

**1.15×** · Baseline — Rust HashMap::entry with owned strings, ten books.

**Real-world example**

A log analyzer counts requests by route. Look up each route before allocating another copy of its name.

Probe before allocating when the same keys recur often.

Adapt between probing borrowed keys and the owned entry API. The crate supports owned strings, boxed strings and borrowed strings that cannot outlive the source.

Borrowed aggregation was close to direct borrowed entry. Test key cardinality, first-insertion cost and memory retention. Run the integration tests from this crate with cargo test --release --locked.

