![Crates](../art/crates.svg)

# zminiz · DEFLATE buffers

**Zuse patch**

**38.5% less memory** · miniz_oxide 7600725, level 1 after reset

**When to use it**

Use for many level 1 streams. Switching compression levels can increase active memory.

On miniz_oxide source 7600725, 01-slim.patch bounds one-shot storage. The optional 02-stream.patch postpones allocating full links for fast and stored streams.

Apply in numeric order. Level 1 resident memory after reset fell from 312.0 to 191.9 KiB per stream. Verify exact output, reset, level changes and wraparound. The separate inflate.patch targets short matches. These patches are independent experiments. Do not submit them upstream.

```text
░░▒▒▓▓██    ZMINIZ
```

[Benchmark details](../docs/samples/selected-six-7229113/#component-measurements)
