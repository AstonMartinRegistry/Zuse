# Warm pathname classification

Mac aarch64, rustc 1.100.1, Cargo release defaults. Standalone reproduction in this directory

```sh
cargo build --locked --release -j 1
target/release/router-globs > new.csv 2> new.log
target/release/router-globs > confirmation.csv 2> confirmation.log
python3 report.py new.csv confirmation.csv
```

Two runs of the same binary, matched.csv and repeat.csv. An initial smoke run is excluded. No changes to cases after inspecting held-out results. Inputs include 400 relative paths in paths.txt from git ls-tree -r --name-only of Zuse 8625107d02a58bf1d4f348d763c80fb5f7424ea0, then 91 held-out paths in held.txt from locally installed bstr 1.14.0, glob 0.3.4 and globset 0.4.22 source packages including package directory names and excluding .cargo-ok. No path content or filesystem walking timed.

Both implementations use precompiled defaults and reuse a Vec of ascending rule IDs. glob 0.3.4 checks every Pattern via matches. globset 0.4.22 uses GlobSet::matches_into for all IDs or GlobSet::is_match for the one-rule cases, pushing ID zero on success. Every path's full ID list is compared before timing. Each case warms up once and then alternates first implementation across 20 pairs. Each timing measures repeated passes over the listed paths with outputs sent to black_box. The CSV gives total elapsed nanoseconds per implementation, loops per timing, matching ID count and matched paths per pass. report.py prints median paired glob time divided by globset time and count of globset wins.

| Pattern | Release run 1 / 2 | Held run 1 / 2 |
|---|---|---|
| `*.rs` | 4.872× / 4.715× | 7.547× / 7.649× |
| `src/*` | 0.141× / 0.140× | 0.129× / 0.134× |
| `*src/*` | 2.708× / 2.682× | 2.603× / 2.593× |
| First 8 rules in src/main.rs | 10.346× / 10.432× | 12.575× / 12.503× |
| All 32 rules | 24.348× / 24.406× | 29.832× / 30.909× |

The anchored prefix matched only 6/400 and 0/91 paths. Short-circuit rejection by glob is valuable here. These small warm datasets do not measure compilation, traversal, first-match-only queries, or direct str methods. Do not project this onto total application speed. No CPU pinning. Times include normal OS noise. Patterns are case-sensitive and wildcards can span separators and leading dots. The separate probes.log captures incompatibilities outside timed cases. The pattern `?.rs` matches `é.rs` only with glob. The pattern `*.{rs,md}` matches `a.md` only with globset. Check syntax and exact match IDs on actual traffic before switching.

## Zuse patched glob comparison

First run the locked Cargo build above to cache the released crate. For the exact patches check out Zuse revision 8625107d02a58bf1d4f348d763c80fb5f7424ea0 at the path supplied below. Run from this benchmark directory.

```sh
ZUSE_ROOT="../../../.." sh zglob.sh confirmation-zglob
python3 report.py zglob1.csv zglob2.csv
```

The script checks the cached glob 0.3.4 archive checksum, extracts fresh source into a temporary directory, applies zglob/01-match.patch and 02-terminal.patch, and builds offline with a separate scratch manifest and Cargo --config patch.crates-io.glob.path. Original manifests remain unchanged. Temporary source stays outside this directory. The benchmark uses the same fixtures, harness and preflight checks. The CSV glob_ns column now measures patched glob and the ratio is patched glob time divided by globset time. Above one favors globset. The two zglob logs matched the semantics probes for unpatched glob.

| Pattern | Release run 1 / 2 | Held run 1 / 2 |
|---|---|---|
| `*.rs` | 0.185× / 0.179× | 0.239× / 0.233× |
| `src/*` | 0.178× / 0.177× | 0.187× / 0.185× |
| `*src/*` | 1.812× / 1.832× | 1.105× / 1.130× |
| First 8 rules | 2.702× / 2.722× | 2.643× / 2.597× |
| All 32 rules | 6.868× / 6.781× | 8.234× / 8.164× |

These are separate pairings against globset, so no ratio between patched and unpatched glob is inferred. Fast direct prefix and suffix operations remain untested.
