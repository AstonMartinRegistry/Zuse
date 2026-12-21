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
