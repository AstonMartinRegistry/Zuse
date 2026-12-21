![Algorithms](../art/algorithms.svg)

# zsort · Partial selection

**Zuse** · Zuse supplies this implementation. Compare it against the named baseline on your inputs. [Attribution](../NOTICE.md)

[Latest review](../docs/samples/selected-six-7229113/#component-measurements) · **6.22–6.23×**

**Library**　 /　 [Index](../docs/INDEX.md)　 /　 [Verification](../docs/VERIFY.md)

**5.84–5.90×** · Original study baseline — Rust sort_by_key on random keys.

**When to use it**

Select a small, ordered page from a large collection when ties must keep their input order. Heavy duplication can erase the gain.

Get a stable page without fully sorting all rows. Call `zuse::sort::page_by(rows, offset, limit, compare)`. It returns original indices and preserves ties by input position.

See [the library](../src/sort.rs) and [the benchmark](../scripts/pages.rs). A scan detects ordered input. Otherwise the algorithm partitions near the requested boundaries and sorts only the selected range. Duplicate-heavy inputs can lose speed. The separate nearly_sorted.rs file targets the Rust standard library and is excluded from the crate.

[Full sorts, nearly sorted logs and deep pages](../docs/COVERAGE.md#where-the-choice-changes) require different strategies. Stable radix sorting won on the full latency records.

### Numeric pages on a read-only catalog

[Experimental selector](numpage.rs) · [Stable order checks](check_numeric.rs) · [HTTP application](../docs/COMBINED.md#hybrid-scans-and-numeric-pages)

For a 50-row middle page of 50,000 product prices, this method was 1.81–2.06× as fast as selecting from packed price and ID pairs. It counts groups of prices, skips blocks outside the page and orders just the retained rows. It preserves ties by original position. A sampled price run used 9,592 bytes of working heap against 400,400 bytes for packed selection. Both figures exclude the input column.

A few extreme prices can crowd the remaining prices into a single bucket. On the outlier test, throughput fell to **0.47–0.49×** packed selection. Keep this example outside the default API. Prefer ordinary selection until both the input distribution and end-to-end cost of building the numeric column have been measured.

To run a standalone check from the repository root, compile `rustc --edition 2021 -O -C overflow-checks=yes zsort/check_numeric.rs -o /tmp/zuse-check-numeric` and run `/tmp/zuse-check-numeric 906704`. Each seed compares 12,000 pages with stable sorting.

```text
░░▒▒▓▓██    ZSORT
```
