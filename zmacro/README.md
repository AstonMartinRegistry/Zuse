![Crates](../art/crates.svg)

# zmacro · Derive expansion

**Patch**　 /　 [Index](../docs/INDEX.md)　 /　 [Verification](../docs/VERIFY.md)

**Tested together · mixed timings** · Baseline — syn 2.0.119 and proc-macro2 1.0.107.

**Real-world example**

A generated SDK derives serialization traits on hundreds of structs. Keep stock dependencies unless clean rebuilds improve consistently.

Test both patches when derives dominate clean builds.

The syn 2.0.119 patch copies unchanged literal runs. The proc-macro2 1.0.107 change avoids avoidable conversions while building token streams.

Apply syn.patch and pm2.patch to their respective crate roots. Compare downstream expansion, diagnostic spans, clean builds and true incremental edits. Neither patch is a recommendation for syn 3.

### Combined checks on Apple M1

51 distinct derive tests and 46 additional proc-macro2 tests passed on both sides. Six executable pairs were byte-identical. Diagnostics matched across 39 compiler fixtures including 218 top-level spans. Nine fixtures requiring anyhow were excluded.

Clean downstream rebuilds used prebuilt dependencies and reversed order on repeat. The [optimized zerocopy library](timings.txt) reached 1.065× then 0.936× against stock over six pairs each. The enum fixture reached 1.049× then 0.979× over eight pairs each. Keep stock versions. Full cold dependency builds and incremental edits remain unmeasured.

```text
░░▒▒▓▓██    ZMACRO
```

## Clean builds on Linux

A matched local-path check on OCI-spec 0.10.0 took 20.57 s unpatched and 18.55 s patched under the default dev profile. With a lean CI profile the same comparison reversed to 14.30 s and 16.47 s. These single pairs ran at different times on a shared worker. One patch also produced a dead-code warning. Keep the upstream crates.

For disposable CI workspaces, test [the clean-build profile](../zbuild/clean-ci.toml) instead. The first two clean build pairs per crate reduced mean dev build time by 12.0% for OCI-spec and 14.3% for lsp-types 0.97.0. Fixture checks included four OCI image roundtrips and 135 LSIF entries. These gains came from changing build settings across the dependency graph. The LSP project used syn 3 and did not take the syn 2 patch. No macro expansion speedup has been established.
