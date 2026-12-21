![Algorithms](../art/algorithms.svg)

# zmap · String aggregation

**Zuse** · Standalone crate

**1.174×** · Rust HashMap::entry with owned strings, ten books

**When to use it**

Use borrowed lookups when the same string keys recur often and copying each key would waste memory.

Adapt between probing borrowed keys and the owned entry API. The crate supports owned strings, boxed strings and borrowed strings that cannot outlive the source.

Borrowed aggregation was close to direct borrowed entry. Test key cardinality, first-insertion cost and memory retention. Run the integration tests from this crate with cargo test --release --locked.

[Benchmark details](../docs/samples/selected-six-7229113/#component-measurements)
