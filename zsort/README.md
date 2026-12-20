![Z2](../art/z2.svg)

# zsort · Partial selection

**Library**　 /　 [Index](../docs/INDEX.md)　 /　 [Verification](../docs/VERIFY.md)

Get a stable page without fully sorting all rows. Call `zuse::sort::page_by(rows, offset, limit, compare)`. It returns original indices and preserves ties by input position.

See [the library](../src/sort.rs) and [the benchmark](../scripts/pages.rs). A scan detects ordered input. Otherwise the algorithm partitions near the requested boundaries and sorts only the selected range. Duplicate-heavy inputs can lose speed. The separate nearly_sorted.rs file targets the Rust standard library and is excluded from the crate.

```text
░░▒▒▓▓██    Z2    /    ZSORT
```
