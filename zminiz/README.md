![Crates](../art/crates.svg)

# zminiz · DEFLATE buffers

**Patch**　 /　 [Index](../docs/INDEX.md)　 /　 [Verification](../docs/VERIFY.md)

**49.5% less memory** · Baseline — Slim patch, level 1 streams after reset.

Use for many concurrent streams that rarely switch to higher compression.

On miniz_oxide source 7600725, 01-slim.patch bounds one-shot storage. The optional 02-stream.patch postpones allocating full links for fast and stored streams.

Apply in numeric order. At level 1 touched memory dropped from 379.9 to 191.9 KiB per stream after reset against slim. Promotion to level 6 cost about 15% extra. Verify exact output, reset, level changes and wraparound. The separate inflate.patch targets short matches. Keep this research private.

```text
░░▒▒▓▓██    ZMINIZ
```
