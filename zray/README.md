![Systems](../art/systems.svg)

# zray · Ray queries

**Research archive** · Standalone Zuse crate

**0.978× default, 1.025× native** · Rust shifts and masks in spread10

**Recommendation**

Keep shifts and masks by default. Test the table with deployment flags and include index construction in the timing.

For a single query, scanning the input can be cheaper than building an index.

The spatial query kernel uses a 4 KiB Morton spreading table to reduce repeated bit manipulation. The source already includes table.patch.

The default build was 2.2% slower across 28 cases. The native build gained 2.5%. Every case matched the reference answers. Compare the complete build and query workload on the deployment CPU.

```text
░░▒▒▓▓██    ZRAY
```

[Benchmark details](../docs/samples/selected-six-7229113/#component-measurements)
