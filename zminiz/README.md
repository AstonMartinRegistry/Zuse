![Crates](../art/crates.svg)

# zminiz · DEFLATE buffers

**Patch**　 /　 [Index](../docs/INDEX.md)　 /　 [Verification](../docs/VERIFY.md)

**38.5% less memory** · Baseline — miniz_oxide 7600725, level 1 after reset.

**Real-world example**

A WebSocket gateway keeps a compression stream per connection. Smaller buffers save memory across thousands of mostly idle clients.

Use for many concurrent streams that rarely switch to higher compression.

On miniz_oxide source 7600725, 01-slim.patch bounds one-shot storage. The optional 02-stream.patch postpones allocating full links for fast and stored streams.

Apply in numeric order. Level 1 resident memory after reset fell from 312.0 to 191.9 KiB per stream. Verify level changes separately. Verify exact output, reset, level changes and wraparound. The separate inflate.patch targets short matches. These patches are independent experiments. Do not submit them upstream.

```text
░░▒▒▓▓██    ZMINIZ
```
