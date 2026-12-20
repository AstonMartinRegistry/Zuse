![Systems](../art/systems.svg)

# zweb · HTTP handlers

**Application diff**　 /　 [Index](../docs/INDEX.md)　 /　 [Verification](../docs/VERIFY.md)

**2.04× all three handler changes, 1.80× page only** · Baseline — Rust sort_unstable_by and sort_unstable in HTTP handlers.

**Real-world example**

A sales dashboard displays the top ten orders and median sale value. Return just those results without sorting every order.

Use when listings, reports or percentiles trigger full sorts.

These are HTTP throughput ratios. The experiment held compiler settings and the allocator constant. It used Rust’s standard library directly in the handlers, with no new crate dependency.

| Change against the same full-sort server | Paired throughput |
| --- | ---: |
| Select and sort only the requested page | 1.797× |
| Select the top report rows before sorting them | 1.047× |
| Select the median and 90th percentile directly | 1.025× |
| Apply all three changes together | 2.044× |

The report and percentile changes individually lost some rounds. Page selection accounted for about 88% of the combined CPU time saved per request on this workload.

The diff illustrates the experiment against the Zuse benchmark app at dd940a5.

Page selection alone delivered 1.797× throughput, combined changes 2.044×. All 100,000 requests matched the reference digest. Median peak RSS was 22,612 versus 22,646 KiB. The portable [page API](../zsort/) implements the same approach. No frozen benchmark was changed.

```text
░░▒▒▓▓██    ZWEB
```
