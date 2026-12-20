![Z2](../art/z2.svg)

# zstats · Rank queries

**Library**　 /　 [Index](../docs/INDEX.md)　 /　 [Verification](../docs/VERIFY.md)

Use `nth_many_u32` for repeated ranks, `nth_many_bounded` when a trustworthy small bound is known, and `nth_many_clustered_u32` for tight ranges crossing high bits.

[Current implementation](../src/stats.rs) · [Control](reference.rs) · [Harness](../scripts/offset.rs). The clustered variant gained about 20× on deliberately constructed power-of-two boundary cases against the earlier Zuse implementation. Aligned controls were near parity. The histogram path uses four 8 KiB arrays. Avoid small thread stacks.

```text
░░▒▒▓▓██    Z2    /    ZSTATS
```
