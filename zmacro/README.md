![Crates](../art/crates.svg)

# zmacro · Derive expansion

**Patch**　 /　 [Index](../docs/INDEX.md)　 /　 [Verification](../docs/VERIFY.md)

**Unverified together** · Baseline — syn 2.0.119 and proc-macro2 1.0.107.

Test both patches when derives dominate clean builds.

The syn 2.0.119 patch copies unchanged literal runs. The proc-macro2 1.0.107 change avoids avoidable conversions while building token streams.

Apply syn.patch and pm2.patch to their respective crate roots. Compare downstream expansion, diagnostic spans, clean builds and true incremental edits. Benchmark both changes together before making a combined claim.

```text
░░▒▒▓▓██    ZMACRO
```
