![Z4](../art/z4.svg)

# zweb · HTTP handlers

**Application diff**　 /　 [Index](../docs/INDEX.md)　 /　 [Verification](../docs/VERIFY.md)

The detached server selects page boundaries, truncates reports and computes only requested quantiles. The diff illustrates the experiment against the Zuse benchmark app at dd940a5.

Page selection alone delivered 1.797× throughput, combined changes 2.044×. All 100,000 requests matched the reference digest. Median peak RSS was 22,612 versus 22,646 KiB. The portable [page API](../zsort/) implements the same approach. No frozen benchmark was changed.

```text
░░▒▒▓▓██    Z4    /    ZWEB
```
