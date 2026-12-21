![Systems](../art/systems.svg)

# zweb · HTTP handlers

**Zuse integration** · Zuse applies standard Rust selection APIs in example HTTP handlers. [Attribution](../NOTICE.md)

**Application diff**　 /　 [Index](../docs/INDEX.md)　 /　 [Verification](../docs/VERIFY.md)

**1.525× combined, 1.462× page only** · Baseline — Rust sort_unstable_by and sort_unstable in HTTP handlers.

[Timing records and earlier results](../docs/samples/selected-six-7229113/#component-measurements)

**When to use it**

Use partial selection when an HTTP handler sorts every match to return one page, the top few results or a few percentiles.

The latest run used saved binaries to measure HTTP throughput on the same workload. The experiment held compiler settings and the allocator constant. It used Rust’s standard library directly in the handlers, with no new crate dependency.

| Change against the same full-sort server | Throughput |
| --- | ---: |
| Select and sort only the requested page | 1.462× |
| Select the top report rows before sorting them | 1.045× |
| Select the median and 90th percentile directly | 1.012× |
| Apply all three changes together | 1.525× |

The report and percentile changes individually lost some rounds.

The diff illustrates the experiment against the Zuse benchmark app at dd940a5.

The saved server binaries reached 1.462× for page selection and 1.525× for the three changes together. All 100,000 measured requests matched the reference digest. The [page API](../zsort/) implements the same approach.

```text
░░▒▒▓▓██    ZWEB
```
