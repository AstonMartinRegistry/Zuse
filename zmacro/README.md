![Crates](../art/crates.svg)

# zmacro · Derive expansion

**Patch**　 /　 [Index](../docs/INDEX.md)　 /　 [Verification](../docs/VERIFY.md)

**Hold · inconsistent build gains** · Baseline — syn 2.0.119 and proc-macro2 1.0.107.

**Real-world example**

A generated SDK derives serialization traits on hundreds of structs. Keep stock dependencies unless clean rebuilds improve consistently.

Test both patches when derives dominate clean builds.

The syn 2.0.119 patch copies unchanged literal runs. The proc-macro2 1.0.107 change avoids avoidable conversions while building token streams.

Apply syn.patch and pm2.patch to their respective crate roots. Compare downstream expansion, diagnostic spans, clean builds and true incremental edits. Neither patch is a recommendation for syn 3.

### Combined checks on Apple M1

51 distinct derive tests and 46 additional proc-macro2 tests passed on both sides. Six executable pairs were byte-identical. Diagnostics matched across 39 compiler fixtures including 218 top-level spans. Nine fixtures requiring anyhow were excluded.

Clean downstream rebuilds used prebuilt dependencies and reversed order on repeat. The [optimized zerocopy library](timings.txt) reached 1.065× then 0.936× against stock over six pairs each. The enum fixture reached 1.049× then 0.979× over eight pairs each. Keep stock versions. Cold dependency builds and incremental edits remain unmeasured on this Mac.

```text
░░▒▒▓▓██    ZMACRO
```

## Generated SDK stress test on Linux

The patches passed the targeted correctness checks. **Keep stock dependencies.** The generated SDK builds showed no consistent advantage across sizes.

We compared unmodified syn 2.0.119 and proc-macro2 1.0.107 with both patches together on Linux x86-64 using rustc 1.100.1. Each generated model derived serialization and deserialization via serde_derive 1.0.228. Every linked executable round-tripped all its models, rejected missing required fields and emitted matching JSON. The fixtures exercised Unicode, escaped names, raw identifiers, optional fields and lists.

| Models | Compilation | Median stock time / patched time | Patch wins |
|--:|:--|--:|--:|
| 64 | metadata | 0.9988× | 3/8 |
| 256 | metadata | 0.9967× | 3/8 |
| 512 | metadata | 1.0133× | 6/8 |
| 64 | linked | 0.9976× | 3/8 |
| 256 | linked | 1.0115× | 5/8 |
| 512 | linked | 1.0101× | 5/8 |

[Paired wall times](../docs/samples/zmacro-sdk.csv) exclude the first warmup pair and alternate build order. Each rustc invocation ran on one pinned logical CPU with its sibling reserved, opt-level 0, debug info off and no incremental compilation. Dependencies were prebuilt. Metadata checks skip code generation and linking. Linked builds include both. We ran the executables outside the timer.

An additional compiler-backed macro checked 16,384 generated combinations of token streams, identifier comparisons and string literal round trips. All outputs matched stock. The Linux diagnostic rerun covered all 48 fixtures, including the nine previously skipped cases with anyhow 1.0.105. There were 47 expected compilation failures and one expected success. In 43 cases diagnostic output matched byte for byte. Five differed only in generated filenames for long types. The files had identical contents and all five matched byte for byte when rustc printed expanded types.

These checks leave other compilers, feature combinations and the complete upstream suites unverified. The patches target syn 2 only.

## Clean builds on Linux

The [incremental build test](../docs/COVERAGE.md#crate-patches) also found no consistent benefit. Both patches together won six of 12 paired edits to OCI-spec 0.10.0.

A matched local-path check on OCI-spec 0.10.0 took 20.57 s unpatched and 18.55 s patched under the default dev profile. With a lean CI profile the same comparison reversed to 14.30 s and 16.47 s. These single pairs ran at different times on a shared worker. One patch also produced a dead-code warning. Keep the upstream crates.

For disposable CI workspaces, test [the clean-build profile](../zbuild/clean-ci.toml) instead. The first two clean build pairs per crate reduced mean dev build time by 12.0% for OCI-spec and 14.3% for lsp-types 0.97.0. Fixture checks included four OCI image roundtrips and 135 LSIF entries. These gains came from changing build settings across the dependency graph. The LSP project used syn 3 and did not take the syn 2 patch. No macro expansion speedup has been established.

### Repeating the CI profile comparison

The [12 additional build pairs](../docs/samples/clean-ci.csv) used unmodified registry dependencies and empty target directories on Linux. Each pair built the library offline with two Cargo jobs. Both build orders ran on each project. All 24 resulting builds passed the corresponding fixture checks.

| Clean development build | Shared worker, four pairs | Reserved physical core, two pairs |
|:--|--:|--:|
| OCI-spec 0.10.0 | 6.7% less time, 3/4 wins | 11.2% less time, 2/2 wins |
| lsp-types 0.97.0 | 10.4% less time, 4/4 wins | 9.6% less time, 2/2 wins |

Each percentage compares mean wall time with and without the profile. Other work shared CPU time in the first series, including one OCI build that took 4.7% longer with the profile. In the second series, only the two sibling threads of one physical core were reserved. The profile trades dependency debugging information and incremental compilation for shorter clean builds. Runtime performance was outside this test.
