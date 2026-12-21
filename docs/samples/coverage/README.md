# Supplemental measurements

[Workloads, controls and column definitions](../../COVERAGE.md) · [API data](api/) · [Analysis script](../../../scripts/coverage.py)

| Samples | What was measured |
|:--|:--|
| [A](A.csv) and [B](B.csv) | [80 generated patch cases](compare.rs), opposite order |
| [Extra A](extra-A.csv) and [extra B](extra-B.csv) | [24 text cases](extra.rs) per input split |
| [17723](near-17723.csv) and [83129](near-83129.csv) | [49 nearly sorted hook cases](near.rs) per seed |
| [Original 1](zalloc-17723.csv) and [original 2](zalloc-83129.csv) | [Allocator diagnostics](support.rs) |
| [Guarded 1](guarded-17723.csv) and [guarded 2](guarded-83129.csv) | The same diagnostics with guarded.patch |
| [Incremental builds](incremental.csv) | Two warmups followed by 12 matched serde alias edits |

The Rust files show the measured operations. They depend on separately built libraries and fixtures and are excluded from the default crate.
