![Algorithms](../art/algorithms.svg)

# zsort · Partial selection

**Library**　 /　 [Index](../docs/INDEX.md)　 /　 [Verification](../docs/VERIFY.md)

**5.84–5.90×** · Baseline — Rust sort_by_key on random keys.

**Real-world example**

A store shows the 50 cheapest matching products. Select that page and preserve the order of ties.

Select a 50-row page without sorting the full index. Duplicates can erase the gain.

Get a stable page without fully sorting all rows. Call `zuse::sort::page_by(rows, offset, limit, compare)`. It returns original indices and preserves ties by input position.

See [the library](../src/sort.rs) and [the benchmark](../scripts/pages.rs). A scan detects ordered input. Otherwise the algorithm partitions near the requested boundaries and sorts only the selected range. Duplicate-heavy inputs can lose speed. The separate nearly_sorted.rs file targets the Rust standard library and is excluded from the crate.

```text
░░▒▒▓▓██    ZSORT
```
