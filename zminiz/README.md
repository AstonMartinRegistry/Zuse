![Crates](../art/crates.svg)

# zminiz · DEFLATE buffers

**Zuse patch** · Zuse supplies a patch to upstream code. The original project retains its own authorship. [Attribution](../NOTICE.md)

[Latest review](../docs/samples/selected-six-7229113/#component-measurements) · **38.5% less memory**

**Patch**　 /　 [Index](../docs/INDEX.md)　 /　 [Verification](../docs/VERIFY.md)

**38.5% less memory** · Original study baseline — miniz_oxide 7600725, level 1 after reset.

**When to use it**

Reduce memory use when many compression streams stay open at level 1 and rarely switch to higher levels.

On miniz_oxide source 7600725, 01-slim.patch bounds one-shot storage. The optional 02-stream.patch postpones allocating full links for fast and stored streams.

Apply in numeric order. Level 1 resident memory after reset fell from 312.0 to 191.9 KiB per stream. Verify level changes separately. Verify exact output, reset, level changes and wraparound. The separate inflate.patch targets short matches. These patches are independent experiments. Do not submit them upstream.

```text
░░▒▒▓▓██    ZMINIZ
```
